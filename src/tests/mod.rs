//! The shared test harness. The suites themselves live in the submodules.

use std::collections::HashSet;
use std::env;

use crate::namespace::coerce_env_value;
use crate::{Config, ConfigError, Environment};

mod basics;
mod namespaces;
mod expansion;
mod typed_env;
mod export_and_ssl;

/// Parse TOML and run the full load pipeline (collect_env_overrides,
/// inject_env_vars, apply_env_overrides) with isolation.
///
/// Takes a **pre-set** snapshot of env vars so any OS-level or leaked
/// env vars are blacklisted. Only the env vars passed in `env_vars`
/// (which are set AFTER the snapshot) pass through.
///
/// Callers must NOT hold the env guard: this helper acquires it for the
/// whole parse-and-restore sequence, since `std::sync::Mutex` is
/// non-reentrant and a second lock from the same thread deadlocks.
fn config_from_toml_with_env(
    toml_str: &str,
    env_vars: &[(&str, &str)],
) -> Result<Config, ConfigError> {
    let _guard = EnvGuard::acquire();

    // Start from a known environment: a developer machine or CI runner may
    // well have PORT or DATABASE_URL set, and those now reach the typed
    // sections. The guard puts them back.
    for name in TYPED_ENV_NAMES {
        env::remove_var(name);
    }
    for &(k, _) in env_vars {
        env::remove_var(k);
    }
    // Snapshot, captures any leaked env vars from previous tests
    let pre_set_keys: HashSet<String> = env::vars().map(|(k, _)| k).collect();

    for &(k, v) in env_vars {
        env::set_var(k, v);
    }

    let mut config: Config = toml::from_str(toml_str).unwrap();
    // pre_set_keys blacklists anything that existed before we set our test vars
    config.collect_env_overrides(&pre_set_keys)?;
    config.apply_typed_env_overrides()?;
    config.inject_env_vars();
    config.apply_env_overrides()?;
    config.capture_env();
    Ok(config)
}

use std::sync::{Mutex, MutexGuard};
static SERIAL_TEST: Mutex<()> = Mutex::new(());

/// Serializes the env-touching tests and puts the environment back exactly
/// as it was.
///
/// `inject_env_vars` writes the loaded config into the process environment
/// by design, so any test that runs the load pipeline leaves `SERVER_PORT`
/// and friends behind. Restoring only the variables a test set itself let
/// those escape into the next test, which stayed invisible for as long as
/// nothing read them back.
/// Every name `apply_typed_env_overrides` reads.
const TYPED_ENV_NAMES: &[&str] = &[
    "APP_NAME",
    "APP_VERSION",
    "APP_DEBUG",
    "SERVER_HOST",
    "PORT",
    "SERVER_PORT",
    "WEB_CONCURRENCY",
    "SERVER_WORKERS",
    "DATABASE_URL",
    "DATABASE_POOL_SIZE",
    "DATABASE_SSL",
    "CACHE_DRIVER",
    "REDIS_URL",
    "CACHE_REDIS_URL",
    "CACHE_DEFAULT_TTL",
    "QUEUE_DRIVER",
    "QUEUE_REDIS_URL",
    "QUEUE_WORKERS",
    "JWT_SECRET",
    "SECURITY_JWT_SECRET",
    "SECURITY_JWT_EXPIRY",
    "SECURITY_RATE_LIMIT",
    "CORS_ORIGINS",
    "SECURITY_CORS_ORIGINS",
    "SECURITY_CORS_METHODS",
    "SECURITY_CORS_HEADERS",
];

pub(crate) struct EnvGuard {
    _lock: MutexGuard<'static, ()>,
    restore_to: Vec<(String, String)>,
}

impl EnvGuard {
    pub(crate) fn acquire() -> Self {
        // A test that panicked poisons the mutex; the environment is
        // restored on unwind either way, so take the lock regardless.
        let lock = SERIAL_TEST.lock().unwrap_or_else(|e| e.into_inner());
        Self {
            _lock: lock,
            restore_to: env::vars().collect(),
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        let keep: HashSet<&str> = self.restore_to.iter().map(|(k, _)| k.as_str()).collect();
        let stray: Vec<String> = env::vars()
            .map(|(k, _)| k)
            .filter(|k| !keep.contains(k.as_str()))
            .collect();
        for k in stray {
            env::remove_var(k);
        }
        for (k, v) in &self.restore_to {
            env::set_var(k, v);
        }
    }
}
