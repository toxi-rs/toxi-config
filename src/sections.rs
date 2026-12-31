use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Root configuration struct representing an `toxi.toml` file
///
/// Contains typed sections (`app`, `server`, `database`, `cache`, `queue`, `security`),
/// a flat `[env]` table, and any unknown root-level tables captured via `#[serde(flatten)]`
/// for namespaced environment variable injection.
///
/// ```rust
/// use toxi_config::Config;
///
/// let config = Config::default();
/// assert_eq!(config.server.port, 3000);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub app: AppConfig,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub cache: CacheConfig,
    #[serde(default)]
    pub queue: QueueConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    /// Custom environment variables defined in `[env]` of `toxi.toml`.
    /// Injected into the process environment at load time.
    #[serde(default)]
    pub env: HashMap<String, String>,
    /// Any unknown root-level TOML tables are captured here via `#[serde(flatten)]`.
    ///
    /// Enables namespaced environment variables: table `[google]` with `client_id = "abc"`
    /// becomes `GOOGLE_CLIENT_ID=abc`. Nested tables (`[google.oauth]`) flatten recursively.
    #[serde(flatten, default)]
    pub custom: HashMap<String, toml::Value>,
    /// The process environment as it stood when this config was loaded.
    ///
    /// Not part of the file format - it is skipped on the way in and out - and
    /// it is what [`var`](Config::var) reads, so a `Config` answers the same
    /// way wherever it is passed and whatever happens to the environment
    /// afterwards.
    #[serde(skip)]
    pub(crate) captured: HashMap<String, String>,
    /// `[database] ssl` when it was written as an sslmode.
    #[serde(skip)]
    pub(crate) ssl_mode: Option<crate::SslMode>,
}

/// Application metadata configuration
///
/// ```rust
/// use toxi_config::AppConfig;
///
/// let app = AppConfig::default();
/// assert_eq!(app.name, "toxi-app");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_app_name")]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub environment: String,
    #[serde(default)]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub debug: bool,
}

/// HTTP server configuration (host, port, worker count)
///
/// ```rust
/// use toxi_config::ServerConfig;
///
/// let srv = ServerConfig::default();
/// assert_eq!(srv.host, "127.0.0.1");
/// assert_eq!(srv.port, 3000);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub port: u16,
    #[serde(default)]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub workers: usize,
}

/// Database connection configuration
///
/// ```rust
/// use toxi_config::DatabaseConfig;
///
/// let db = DatabaseConfig::default();
/// assert_eq!(db.pool_size, 10);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_pool_size")]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub pool_size: u32,
    /// Whether the connection must use TLS. The file may also write an
    /// sslmode here (`"verify-full"`); see [`Config::database_ssl_mode`].
    #[serde(default)]
    #[serde(deserialize_with = "crate::ssl::flag")]
    pub ssl: bool,
}

/// Cache driver configuration (memory or Redis)
///
/// ```rust
/// use toxi_config::CacheConfig;
///
/// let cache = CacheConfig::default();
/// assert_eq!(cache.driver, "memory");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    #[serde(default)]
    pub driver: String,
    #[serde(default)]
    pub redis_url: String,
    #[serde(default = "default_ttl")]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub default_ttl: u64,
}

/// Background job queue configuration
///
/// ```rust
/// use toxi_config::QueueConfig;
///
/// let queue = QueueConfig::default();
/// assert_eq!(queue.driver, "memory");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueConfig {
    #[serde(default)]
    pub driver: String,
    #[serde(default)]
    pub redis_url: String,
    #[serde(default = "default_workers")]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub workers: usize,
}

/// Security configuration (JWT, CORS, rate limiting)
///
/// ```rust
/// use toxi_config::SecurityConfig;
///
/// let sec = SecurityConfig::default();
/// assert_eq!(sec.jwt_expiry, 900);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    #[serde(default)]
    pub jwt_secret: String,
    #[serde(default = "default_jwt_expiry")]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub jwt_expiry: u64,
    #[serde(default)]
    pub cors_origins: Vec<String>,
    #[serde(default)]
    pub cors_methods: Vec<String>,
    #[serde(default)]
    pub cors_headers: Vec<String>,
    #[serde(default)]
    #[serde(deserialize_with = "crate::scalar::flexible")]
    pub rate_limit: u32,
}

// Default functions
fn default_app_name() -> String {
    "toxi-app".to_string()
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    3000
}

fn default_pool_size() -> u32 {
    10
}

fn default_ttl() -> u64 {
    3600
}

fn default_workers() -> usize {
    4
}

fn default_jwt_expiry() -> u64 {
    900
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: default_app_name(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            environment: String::new(),
            debug: false,
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            workers: num_cpus::get(),
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: String::new(),
            pool_size: default_pool_size(),
            ssl: false,
        }
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            driver: "memory".to_string(),
            redis_url: String::new(),
            default_ttl: default_ttl(),
        }
    }
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            driver: "memory".to_string(),
            redis_url: String::new(),
            workers: default_workers(),
        }
    }
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            jwt_secret: String::new(),
            jwt_expiry: default_jwt_expiry(),
            cors_origins: vec![],
            cors_methods: vec![],
            cors_headers: vec![],
            rate_limit: 0,
        }
    }
}
