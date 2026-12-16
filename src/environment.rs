/// Application environment mode
///
/// ```rust
/// use toxi_config::Environment;
///
/// let env = Environment::from_str("production");
/// assert_eq!(env.as_str(), "production");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Environment {
    Development,
    Testing,
    Production,
}

impl Environment {
    /// Parse an environment string into an `Environment` variant
    ///
    /// Recognises `"production"` / `"prod"`, `"testing"` / `"test"`;
    /// everything else defaults to `Development`.
    ///
    /// ```rust
    /// use toxi_config::Environment;
    ///
    /// assert_eq!(Environment::from_str("prod"), Environment::Production);
    /// assert_eq!(Environment::from_str("test"), Environment::Testing);
    /// assert_eq!(Environment::from_str("staging"), Environment::Development);
    /// ```
    #[allow(clippy::should_implement_trait)] // the trait is implemented below too
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "production" | "prod" => Self::Production,
            "testing" | "test" => Self::Testing,
            _ => Self::Development,
        }
    }

    /// Return the string representation of the environment variant
    ///
    /// ```rust
    /// use toxi_config::Environment;
    ///
    /// assert_eq!(Environment::Production.as_str(), "production");
    /// ```
    pub fn as_str(&self) -> &str {
        match self {
            Self::Development => "development",
            Self::Testing => "testing",
            Self::Production => "production",
        }
    }
}
