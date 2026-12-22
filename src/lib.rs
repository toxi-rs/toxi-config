//! # Toxi Config
//!
//! Configuration and environment variable management for Toxi applications.
//! Loads `toxi.toml` with support for typed config sections, flat `[env]` tables,
//! namespaced tables, nested overrides, and `.env` file loading.
//!
//! ## Environment Variable Naming, Fully Flexible
//!
//! **No env var names are forced.** The framework adapts to whatever you configure.
//! You choose the names; Toxi reads them.
//!
//! ### Framework Defaults (override in `toxi.toml`)
//!
//! | Env Var             | Purpose                    | Default      |
//! |---------------------|----------------------------|--------------|
//! | `TOXI_ENV`          | App environment            | `production` |
//! | `TOXI_SKIP_DOTENV`  | Skip `.env` loading        | (unset)      |
//!
//! ### User-Configurable (set in `toxi.toml` or `.env`)
//!
//! These have sensible defaults, **none are required**:
//!
//! | Env Var         | Config Key           | Default  |
//! |-----------------|----------------------|----------|
//! | `DATABASE_URL`  | `[database] url`     | `""`     |
//! | `REDIS_URL`     | `[cache] redis_url`  | `""`     |
//! | `JWT_SECRET`    | `[security] jwt_secret` | `""`  |
//! | `SERVER_HOST`   | `[server] host`      | `127.0.0.1` |
//! | `SERVER_PORT`   | `[server] port`      | `3000`   |
//!
//! ### Custom Names via `[env]` Table
//!
//! Define your own env var names in `toxi.toml`:
//!
//! ```toml
//! [env]
//! MY_DB_URL = "postgres://localhost/myapp"
//! MY_API_KEY = "secret-123"
//! ```
//!
//! Or use **namespaced tables** for auto-derived names:
//!
//! ```toml
//! [database]
//! url = "postgres://localhost/myapp"   # becomes DATABASE_URL
//!
//! [my_service]
//! api_key = "secret"                   # becomes MY_SERVICE_API_KEY
//! ```
//!
//! ### Resolution Order (highest to lowest priority)
//!
//! 1. Real OS environment variables
//! 2. `.env` file entries
//! 3. `[env]` flat table entries
//! 4. Known sections (`[server]`, `[database]`, etc.)
//! 5. Custom namespaced tables
//!
//! ## Quick Start
//!
//! ```rust
//! use toxi_config::Config;
//!
//! let config = Config::load()
//!     .map_err(|e| eprintln!("config error: {e}")).unwrap();
//!
//! let host: String = config.get("server.host")
//!     .unwrap_or_else(|| "127.0.0.1".to_string());
//! println!("Server: {host}");
//! ```


mod access;
mod environment;
mod error;
mod expand;
mod inject;
mod load;
mod namespace;
mod overrides;
mod sections;
mod vars;

#[cfg(test)]
mod tests;

pub use environment::Environment;
pub use error::ConfigError;
pub use sections::{
    AppConfig, CacheConfig, Config, DatabaseConfig, QueueConfig, SecurityConfig, ServerConfig,
};
