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
    /// Loads `.env` file first (unless `TOXI_SKIP_DOTENV` is set), then
    /// layers the environment over the file, then exports every setting
    /// into the process environment as `SECTION_KEY`, without overwriting
    /// a variable that is already set.
    ///
    /// To keep settings out of the process environment, use
    /// [`load_without_export`](Config::load_without_export) or set
    /// `TOXI_EXPORT_ENV=0`. Not exporting becomes the default in 5.0.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::load()
    ///     .map_err(|e| eprintln!("config error: {e}")).unwrap_or_default();
    /// println!("App: {}", config.app.name);
    /// ```
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_impl(Path::new("toxi.toml"), export_by_default())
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
        Self::load_impl(path.as_ref(), export_by_default())
    }

    /// Like [`load`](Config::load), but only the `[env]` table is set in the
    /// process environment. Every other setting stays in the `Config`,
    /// where [`var`](Config::var) and [`get`](Config::get) find it by the
    /// same names. This is what `load` will do in 5.0.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::load_without_export().unwrap_or_default();
    /// # let _ = config;
    /// ```
    pub fn load_without_export() -> Result<Self, ConfigError> {
        Self::load_impl(Path::new("toxi.toml"), false)
    }

    /// [`load_from`](Config::load_from) without exporting, as
    /// [`load_without_export`](Config::load_without_export).
    pub fn load_from_without_export(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        Self::load_impl(path.as_ref(), false)
    }

    fn load_impl(path: &Path, export: bool) -> Result<Self, ConfigError> {
        // Snapshot OS env vars BEFORE loading .env (so we can distinguish
        // host-level vars like PATH, HOME from user-override vars in .env)
        let pre_dotenv_keys: HashSet<String> = env::vars().map(|(k, _)| k).collect();

        if env::var("TOXI_SKIP_DOTENV").is_err() {
            let _ = dotenv::dotenv();
        }

        let env_name = env::var("TOXI_ENV").or_else(|_| env::var("ENVIRONMENT")).ok();

        let mut config = if path.exists() {
            let content = fs::read_to_string(path)?;
            parse_expanded(&content)?
        } else {
            Config::default()
        };

        config.collect_env_overrides(&pre_dotenv_keys)?;
        config.apply_typed_env_overrides()?;
        config.apply_env_overrides()?;
        config.resolve_environment(env_name);
        config.finish_env(export);
        Ok(config)
    }
}

/// `load` exports unless `TOXI_EXPORT_ENV` says not to.
fn export_by_default() -> bool {
    !env::var("TOXI_EXPORT_ENV")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "false" | "no" | "off"))
        .unwrap_or(false)
}

/// Parse a document, resolving any `$VAR` in it first. dotenv has already
/// run by this point, so `.env` counts as set.
pub(crate) fn parse_expanded(content: &str) -> Result<Config, ConfigError> {
    let mut document: toml::Value = toml::from_str(content)?;
    crate::expand::expand(&mut document, "")?;
    let mut config: Config = document.clone().try_into().map_err(ConfigError::TomlDe)?;
    config.note_ssl_mode(&document);
    Ok(config)
}
