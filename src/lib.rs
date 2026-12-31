//! # toxi-config
//!
//! Typed configuration for Toxi apps. Reads `toxi.toml`, `.env` and the
//! environment into one [`Config`].
//!
//! ```rust
//! use toxi_config::Config;
//!
//! let config = Config::load().unwrap_or_default();
//!
//! // By path, typed.
//! let port: u16 = config.get("server.port").unwrap_or(3000);
//!
//! // By environment variable name.
//! let level = config.var_or("LOG_LEVEL", "info");
//!
//! if config.is_production() {
//!     // ...
//! }
//! # let _ = (port, level);
//! ```
//!
//! A value in `toxi.toml` can name a variable instead of holding one:
//!
//! ```toml
//! [database]
//! url = "$DATABASE_URL"
//!
//! [server]
//! port = "${PORT:-3000}"
//! ```
//!
//! Priority, highest first: exported variables, `.env`, the `[env]` table,
//! the built-in sections, your own tables. With nothing set, the app runs
//! as production; set `TOXI_ENV=development` for a dev run.
//!
//! See the README and the `docs/` pages for the full guide.

mod access;
mod environment;
mod error;
mod expand;
mod scalar;
mod inject;
mod load;
mod namespace;
mod overrides;
mod sections;
mod ssl;
mod vars;

#[cfg(test)]
mod tests;

// README and docs/ examples run as doctests.
#[cfg(doctest)]
mod prose {
    #[doc = include_str!("../README.md")]
    pub struct Readme;

    #[doc = include_str!("../docs/resolution.md")]
    pub struct Resolution;

    #[doc = include_str!("../docs/expansion.md")]
    pub struct Expansion;

    #[doc = include_str!("../docs/reference.md")]
    pub struct Reference;
}

pub use environment::Environment;
pub use error::ConfigError;
pub use ssl::SslMode;
pub use sections::{
    AppConfig, CacheConfig, Config, DatabaseConfig, QueueConfig, SecurityConfig, ServerConfig,
};
