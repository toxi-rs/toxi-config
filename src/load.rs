//! Reading `toxi.toml` and `.env`, then resolving the two against the
//! process environment.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::Path;

use crate::{Config, ConfigError};

impl Config {
    /// Settle which environment this is: the variable if one is set, the
    /// file's own `[app] environment` if it says anything, and production
    /// otherwise. The quiet case is the one that gives least away, which is
    /// the same answer `toxi-core` gives when `TOXI_ENV` is unset.
    fn resolve_environment(&mut self, from_env: Option<String>) {
        if let Some(name) = from_env {
            self.app.environment = name;
        } else if self.app.environment.trim().is_empty() {
            self.app.environment = crate::Environment::Production.as_str().to_string();
        }
    }

    /// Load configuration from `toxi.toml` in the current directory
    ///
    /// Falls back to `Config::default()` if the file does not exist.
    /// Loads `.env` file first (unless `TOXI_SKIP_DOTENV` is set),
    /// then injects config env vars, then applies known env overrides.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::load()
    ///     .map_err(|e| eprintln!("config error: {e}")).unwrap_or_default();
    /// println!("App: {}", config.app.name);
    /// ```
    pub fn load() -> Result<Self, ConfigError> {
        // Snapshot OS env vars BEFORE loading .env (so we can distinguish
        // host-level vars like PATH, HOME from user-override vars in .env)
        let pre_dotenv_keys: HashSet<String> = env::vars()
            .map(|(k, _)| k)
            .collect();

        if env::var("TOXI_SKIP_DOTENV").is_err() {
            let _ = dotenv::dotenv();
        }

        let env_val = env::var("TOXI_ENV")
            .or_else(|_| env::var("ENVIRONMENT"))
            .ok();

        let mut config = if Path::new("toxi.toml").exists() {
            let content = fs::read_to_string("toxi.toml")?;
            parse_expanded(&content)?
        } else {
            Config::default()
        };

        // NEW: Pull env overrides into custom namespaces
        config.collect_env_overrides(&pre_dotenv_keys)?;
        config.apply_typed_env_overrides()?;

        config.inject_env_vars();
        config.apply_env_overrides()?;
        config.resolve_environment(env_val);
        config.capture_env();
        Ok(config)
    }


    /// Load configuration from a custom file path
    ///
    /// Same as `load()` but reads from an explicit path instead of `toxi.toml`.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::load_from("/etc/myapp/config.toml")
    ///     .map_err(|e| eprintln!("config error: {e}")).unwrap_or_default();
    /// ```
    pub fn load_from(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let pre_dotenv_keys: HashSet<String> = env::vars()
            .map(|(k, _)| k)
            .collect();

        if env::var("TOXI_SKIP_DOTENV").is_err() {
            let _ = dotenv::dotenv();
        }

        let env_name = env::var("TOXI_ENV")
            .or_else(|_| env::var("ENVIRONMENT"))
            .ok();

        let mut config = if path.as_ref().exists() {
            let content = fs::read_to_string(path)?;
            parse_expanded(&content)?
        } else {
            Config::default()
        };

        config.collect_env_overrides(&pre_dotenv_keys)?;
        config.apply_typed_env_overrides()?;
        config.inject_env_vars();
        config.resolve_environment(env_name);
        config.apply_env_overrides()?;
        config.capture_env();
        Ok(config)
    }
}

/// Parse a document, resolving any `$VAR` in it first. dotenv has already
/// run by this point, so `.env` counts as set.
pub(crate) fn parse_expanded(content: &str) -> Result<Config, ConfigError> {
    let mut document: toml::Value = toml::from_str(content)?;
    let mut whole = Vec::new();
    crate::expand::expand_tracking(&mut document, "", &mut whole)?;

    let strict = document.clone().try_into::<Config>();
    if strict.is_ok() || whole.is_empty() {
        return strict.map_err(ConfigError::TomlDe);
    }

    // A variable arrives as text, and `[server] port` is a u16. Retype the
    // values that were a reference and nothing else, and only once the
    // strict read has already failed, so a string that merely looks like a
    // number is left as the string it is.
    crate::expand::coerce(&mut document, "", &whole);
    match document.try_into::<Config>() {
        Ok(config) => Ok(config),
        // The original error describes the document the author wrote.
        Err(_) => strict.map_err(ConfigError::TomlDe),
    }
}
