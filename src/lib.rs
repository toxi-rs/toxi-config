//! # Toxi Config
//!
//! `toxi.toml`, `.env` and the process environment, read into one typed
//! [`Config`]. Nothing else in Toxi reads configuration; everything goes
//! through this.
//!
//! ```rust
//! use toxi_config::Config;
//!
//! let config = Config::load().unwrap_or_default();
//!
//! // By path through the structure, typed.
//! let port: u16 = config.get("server.port").unwrap_or(3000);
//!
//! // By name. A plain name is an environment variable, wherever it came
//! // from: the host, `.env`, or the `[env]` table.
//! let level = config.var_or("LOG_LEVEL", "info");
//!
//! // Nothing said is production.
//! if config.is_production() {
//!     // ...
//! }
//! # let _ = (port, level);
//! ```
//!
//! ## No variable name is forced on you
//!
//! The two this crate reads for itself are `TOXI_ENV`, which picks the
//! environment and means production when it is unset, and
//! `TOXI_SKIP_DOTENV`, which stops `.env` being loaded. Everything else is
//! a name you chose, in `toxi.toml`, in `.env` or exported by the host.
//!
//! A table derives names for what is under it, so `url` under `[database]`
//! is `DATABASE_URL` and `api_key` under `[my_service]` is
//! `MY_SERVICE_API_KEY`. Or write the names out in a flat `[env]` table.
//! Both end up in the process environment and both answer to
//! [`Config::var`].
//!
//! ## A value can name a variable
//!
//! ```toml
//! [database]
//! url = "$DATABASE_URL"
//!
//! [github]
//! callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"
//! ```
//!
//! The file carries the shape of the configuration and the host carries
//! the values, which is how a deployment on a platform that offers only a
//! dashboard keeps its secrets out of the repository. An unset name with
//! no default stops the load, naming both the variable and the key that
//! wanted it.
//!
//! ## Priority
//!
//! Highest first: real environment variables, `.env` entries, the flat
//! `[env]` table, the known sections, custom namespaced tables.
//!
//! The README has the rest, and `docs/` has the whole of it:
//! `resolution.md` for what `load` does step by step, `expansion.md` for
//! `$VAR`, `reference.md` for every accessor and every error.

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
mod vars;

#[cfg(test)]
mod tests;

/// The README and the pages under `docs/` are compiled by
/// `cargo test --doc`, so an example that stops compiling fails the build
/// rather than the reader.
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
pub use sections::{
    AppConfig, CacheConfig, Config, DatabaseConfig, QueueConfig, SecurityConfig, ServerConfig,
};
