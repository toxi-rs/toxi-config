//! Environment over file, for the typed sections.

use std::env;

use crate::{Config, ConfigError};

impl Config {

    /// Layer real environment variables over the typed sections.
    ///
    /// `toxi.toml` populates `server`, `database`, `cache`, `queue` and
    /// `security` by deserializing the file, which means a plain
    /// `DATABASE_URL=...` or `PORT=...` never reached those fields: the file
    /// always won. Every container platform configures a deploy through the
    /// environment and expects it to win, so a production container would
    /// quietly bind the port from the file and connect to the file's database.
    ///
    /// This restores the documented order - environment over file over
    /// defaults - for the typed sections. It runs before the file's own values
    /// are injected back into the process environment, so what it reads is the
    /// real environment (plus `.env`), not anything this crate has just put
    /// there.
    ///
    /// Each field reads its namespaced name (`SERVER_PORT`, `DATABASE_URL`).
    /// A few also accept the bare name the hosting platforms set: `PORT`,
    /// `REDIS_URL`, `JWT_SECRET`. The namespaced name wins when both are set.
    /// Bare `HOST` is deliberately not read - on many systems it already holds
    /// the machine's hostname, and binding to that would break the server.
    pub(crate) fn apply_typed_env_overrides(&mut self) -> Result<(), ConfigError> {
        fn text(names: &[&str]) -> Option<(String, String)> {
            // Later names win, so callers list the platform alias first and the
            // explicit name last.
            let mut found = None;
            for name in names {
                if let Ok(value) = env::var(name) {
                    if !value.is_empty() {
                        found = Some(((*name).to_string(), value));
                    }
                }
            }
            found
        }

        fn parsed<T: std::str::FromStr>(names: &[&str]) -> Result<Option<T>, ConfigError> {
            match text(names) {
                Some((name, value)) => value.parse::<T>().map(Some).map_err(|_| {
                    ConfigError::InvalidEnvValue { name, value }
                }),
                None => Ok(None),
            }
        }

        fn flag(names: &[&str]) -> Result<Option<bool>, ConfigError> {
            match text(names) {
                Some((name, value)) => match value.to_ascii_lowercase().as_str() {
                    "1" | "true" | "yes" | "on" => Ok(Some(true)),
                    "0" | "false" | "no" | "off" => Ok(Some(false)),
                    _ => Err(ConfigError::InvalidEnvValue { name, value }),
                },
                None => Ok(None),
            }
        }

        fn list(names: &[&str]) -> Option<Vec<String>> {
            text(names).map(|(_, value)| {
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
        }

        if let Some((_, v)) = text(&["APP_NAME"]) {
            self.app.name = v;
        }
        if let Some((_, v)) = text(&["APP_VERSION"]) {
            self.app.version = v;
        }
        if let Some(v) = flag(&["APP_DEBUG"])? {
            self.app.debug = v;
        }

        if let Some((_, v)) = text(&["SERVER_HOST"]) {
            self.server.host = v;
        }
        if let Some(v) = parsed::<u16>(&["PORT", "SERVER_PORT"])? {
            self.server.port = v;
        }
        if let Some(v) = parsed::<usize>(&["WEB_CONCURRENCY", "SERVER_WORKERS"])? {
            self.server.workers = v;
        }

        if let Some((_, v)) = text(&["DATABASE_URL"]) {
            self.database.url = v;
        }
        if let Some(v) = parsed::<u32>(&["DATABASE_POOL_SIZE"])? {
            self.database.pool_size = v;
        }
        if let Some((name, value)) = text(&["DATABASE_SSL"]) {
            let (on, mode) = crate::ssl::parse_setting(&value)
                .map_err(|_| ConfigError::InvalidEnvValue { name, value })?;
            self.database.ssl = on;
            self.ssl_mode = mode;
        }

        if let Some((_, v)) = text(&["CACHE_DRIVER"]) {
            self.cache.driver = v;
        }
        if let Some((_, v)) = text(&["REDIS_URL", "CACHE_REDIS_URL"]) {
            self.cache.redis_url = v;
        }
        if let Some(v) = parsed::<u64>(&["CACHE_DEFAULT_TTL"])? {
            self.cache.default_ttl = v;
        }

        if let Some((_, v)) = text(&["QUEUE_DRIVER"]) {
            self.queue.driver = v;
        }
        if let Some((_, v)) = text(&["QUEUE_REDIS_URL"]) {
            self.queue.redis_url = v;
        }
        if let Some(v) = parsed::<usize>(&["QUEUE_WORKERS"])? {
            self.queue.workers = v;
        }

        if let Some((_, v)) = text(&["JWT_SECRET", "SECURITY_JWT_SECRET"]) {
            self.security.jwt_secret = v;
        }
        if let Some(v) = parsed::<u64>(&["SECURITY_JWT_EXPIRY"])? {
            self.security.jwt_expiry = v;
        }
        if let Some(v) = parsed::<u32>(&["SECURITY_RATE_LIMIT"])? {
            self.security.rate_limit = v;
        }
        if let Some(v) = list(&["CORS_ORIGINS", "SECURITY_CORS_ORIGINS"]) {
            self.security.cors_origins = v;
        }
        if let Some(v) = list(&["SECURITY_CORS_METHODS"]) {
            self.security.cors_methods = v;
        }
        if let Some(v) = list(&["SECURITY_CORS_HEADERS"]) {
            self.security.cors_headers = v;
        }

        Ok(())
    }


    /// No hardcoded env var overrides.
    ///
    /// All user-configurable env vars are defined by the user in `toxi.toml`
    /// via the `[env]` table or namespaced tables. The framework reads them
    /// through `config.get("key")`: not through hardcoded var names.
    ///
    /// Framework-only env vars (`TOXI_ENV`, `TOXI_SKIP_DOTENV`) are handled
    /// in `Config::load()` and `Config::load_from()`.
    pub(crate) fn apply_env_overrides(&mut self) -> Result<(), ConfigError> {
        Ok(())
    }
}
