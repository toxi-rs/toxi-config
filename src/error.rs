use thiserror::Error;

/// Errors that can occur during configuration loading and parsing
///
/// ```rust
/// use toxi_config::ConfigError;
///
/// let err = ConfigError::MissingKey("server.port".to_string());
/// assert_eq!(format!("{}", err), "missing configuration key: server.port");
/// ```
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("TOML parse error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("YAML parse error: {0}")]
    YamlDe(#[from] serde_yaml::Error),
    #[error("invalid value for environment variable `{name}`: `{value}`")]
    InvalidEnvValue { name: String, value: String },
    #[error("missing configuration key: {0}")]
    MissingKey(String),
    #[error("`{at}` wants ${var}, and nothing sets it. Export it, put it in .env, or give it a default with ${{{var}:-value}}.")]
    UnsetVariable { var: String, at: String },
    #[error("invalid type for configuration key: {0}")]
    InvalidType(String),
    #[error("Ambiguous namespace prefix '{prefix}' matches multiple config paths: {candidates:?}. Rename one of the conflicting tables or properties in toxi.toml.")]
    AmbiguousNamespace {
        prefix: String,
        candidates: Vec<String>,
    },
    #[error("Environment variable '{var_name}' matches namespace '{namespace}' but has an empty property key. Table-level overrides are not supported.")]
    EmptyPropertyKey {
        var_name: String,
        namespace: String,
    },
}
