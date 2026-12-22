//! Single values by name, so an application never has to reach for `std::env`.
//!
//! `toxi.toml`, `.env` and the real environment are one source as far as your
//! code is concerned. Ask for a name and the answer comes from whichever of
//! them has it, in that order of authority:
//!
//! ```rust
//! use toxi_config::Config;
//!
//! let config = Config::load().unwrap_or_default();
//!
//! let token = config.var("GITHUB_CLIENT_ID");             // Option<String>
//! let level = config.var_or("LOG_LEVEL", "info");         // String
//! let port: u16 = config.var_as("PORT").unwrap_or(3000);  // parsed
//!
//! if config.is_set("SENTRY_DSN") {
//!     // ...
//! }
//! # let _ = (token, level, port);
//! ```

use std::str::FromStr;

use crate::{Config, Environment};

impl Config {
    /// One value by name, or `None` if nothing defines it.
    ///
    /// Looks at the environment this config was loaded against - which `.env`
    /// and `toxi.toml` have already been folded into - then at the `[env]`
    /// table, then at a dotted path such as `"server.host"`. An empty value
    /// counts as unset, because a host that exports `FOO=` means "no value",
    /// not "the empty string".
    pub fn var(&self, name: &str) -> Option<String> {
        if let Some(value) = self.captured.get(name) {
            if !value.is_empty() {
                return Some(value.clone());
            }
        }

        if let Some(value) = self.env.get(name) {
            if !value.is_empty() {
                return Some(value.clone());
            }
        }

        // `server.port`, or `SERVER_PORT` written the other way round.
        if name.contains('.') {
            return self.get::<String>(name);
        }

        None
    }

    /// One value by name, with something to fall back on.
    pub fn var_or(&self, name: &str, fallback: impl Into<String>) -> String {
        self.var(name).unwrap_or_else(|| fallback.into())
    }

    /// One value by name, parsed into whatever type you need.
    ///
    /// `None` covers both "nothing set it" and "what was set does not parse",
    /// which is usually what a caller with a default in hand wants. Use
    /// [`var`](Self::var) and parse it yourself to tell the two apart.
    pub fn var_as<T: FromStr>(&self, name: &str) -> Option<T> {
        self.var(name)?.parse().ok()
    }

    /// Whether anything defines this name.
    pub fn is_set(&self, name: &str) -> bool {
        self.var(name).is_some()
    }

    /// Which environment this is running in.
    ///
    /// A config that says nothing is production, which is what `toxi-core`
    /// answers for an unset `TOXI_ENV`. Development is something you ask
    /// for, through the variable or `[app] environment` in `toxi.toml`.
    pub fn environment(&self) -> Environment {
        if self.app.environment.trim().is_empty() {
            return Environment::Production;
        }
        Environment::from_str(&self.app.environment)
    }

    /// Whether this is production.
    pub fn is_production(&self) -> bool {
        self.environment() == Environment::Production
    }

    /// Whether this is development, which `TOXI_ENV` or `toxi.toml` has to say.
    pub fn is_development(&self) -> bool {
        self.environment() == Environment::Development
    }

    /// Whether this is a test run.
    pub fn is_testing(&self) -> bool {
        self.environment() == Environment::Testing
    }
}
