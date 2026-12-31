//! `[database] ssl`, as a bool or as a libpq sslmode.

use std::fmt;
use std::str::FromStr;

use serde::de::{self, Deserializer, Visitor};

use crate::Config;

/// How the database connection uses TLS, named the way libpq and sqlx name
/// it (`sslmode=verify-full`).
///
/// `[database] ssl` takes one of these strings, or `true` (same as
/// `require`) or `false` (same as `disable`).
///
/// ```rust
/// use toxi_config::SslMode;
///
/// let mode: SslMode = "verify-full".parse().unwrap();
/// assert_eq!(mode.as_str(), "verify-full");
/// assert!(mode.requires_tls());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SslMode {
    /// Plain connection.
    Disable,
    /// TLS when the server offers it, plain otherwise.
    Prefer,
    /// TLS, without checking the certificate.
    Require,
    /// TLS, and the certificate must chain to a trusted CA.
    VerifyCa,
    /// TLS, a trusted certificate, and the host name must match it.
    VerifyFull,
}

impl SslMode {
    /// The sslmode string, ready for a connection URL.
    pub fn as_str(&self) -> &'static str {
        match self {
            SslMode::Disable => "disable",
            SslMode::Prefer => "prefer",
            SslMode::Require => "require",
            SslMode::VerifyCa => "verify-ca",
            SslMode::VerifyFull => "verify-full",
        }
    }

    /// Whether the connection must be TLS. This is what `database.ssl`
    /// holds as a bool.
    pub fn requires_tls(&self) -> bool {
        matches!(self, SslMode::Require | SslMode::VerifyCa | SslMode::VerifyFull)
    }
}

impl fmt::Display for SslMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SslMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "disable" => Ok(SslMode::Disable),
            "prefer" => Ok(SslMode::Prefer),
            "require" => Ok(SslMode::Require),
            "verify-ca" => Ok(SslMode::VerifyCa),
            "verify-full" => Ok(SslMode::VerifyFull),
            other => Err(format!(
                "unknown ssl mode `{other}`, expected true, false, disable, prefer, require, verify-ca or verify-full"
            )),
        }
    }
}

/// Read a setting as `(ssl, mode)`. Booleans give no mode.
pub(crate) fn parse_setting(raw: &str) -> Result<(bool, Option<SslMode>), String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "false" | "no" | "off" => Ok((false, None)),
        "1" | "true" | "yes" | "on" => Ok((true, None)),
        other => other.parse::<SslMode>().map(|m| (m.requires_tls(), Some(m))),
    }
}

/// The `ssl` field: a bool, or a string holding a bool or an sslmode.
pub(crate) fn flag<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    struct V;
    impl<'de> Visitor<'de> for V {
        type Value = bool;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a bool or an sslmode string")
        }
        fn visit_bool<E: de::Error>(self, v: bool) -> Result<bool, E> {
            Ok(v)
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<bool, E> {
            parse_setting(v).map(|(on, _)| on).map_err(E::custom)
        }
    }
    deserializer.deserialize_any(V)
}

impl Config {
    /// The sslmode for the database connection.
    ///
    /// Comes from `[database] ssl` (or `DATABASE_SSL`) when it was written as
    /// a mode, and otherwise from the bool: `true` is `require`, `false` is
    /// `disable`.
    ///
    /// ```rust
    /// use toxi_config::{Config, SslMode};
    ///
    /// let config = Config::default();
    /// assert_eq!(config.database_ssl_mode(), SslMode::Disable);
    /// ```
    pub fn database_ssl_mode(&self) -> SslMode {
        match self.ssl_mode {
            Some(mode) if mode.requires_tls() == self.database.ssl => mode,
            _ if self.database.ssl => SslMode::Require,
            _ => SslMode::Disable,
        }
    }

    /// Note the mode when the file wrote `ssl` as a string.
    pub(crate) fn note_ssl_mode(&mut self, document: &toml::Value) {
        let raw = document
            .get("database")
            .and_then(|d| d.get("ssl"))
            .and_then(|v| v.as_str());
        if let Some(Ok((_, mode))) = raw.map(parse_setting) {
            self.ssl_mode = mode;
        }
    }
}
