//! Reading values back out of a loaded configuration.

use serde::Deserialize;

use crate::{Config, ConfigError};

impl Config {

    /// Check if a given dotted key exists in the configuration
    ///
    /// Checks custom namespaced tables first, then falls back to known config fields.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::default();
    /// assert!(config.has_key("server.port"));
    /// assert!(!config.has_key("nonexistent.key"));
    /// ```
    pub fn has_key(&self, key: &str) -> bool {
        {
            let mut parts = key.split('.');
            if let Some(first) = parts.next() {
                if let Some(val) = self.custom.get(first) {
                    let mut cur = val;
                    let mut found = true;
                    for part in parts {
                        if let Some(next) = cur.get(part) {
                            cur = next;
                        } else {
                            found = false;
                            break;
                        }
                    }
                    if found {
                        return true;
                    }
                }
            }
        }

        let root = toml::Value::try_from(self).ok();
        if let Some(root) = root {
            let mut cursor = &root;
            for part in key.split('.') {
                if let Some(next) = cursor.get(part) {
                    cursor = next;
                } else {
                    return false;
                }
            }
            return true;
        }
        false
    }


    /// Get a typed configuration value by dotted key path
    ///
    /// Checks custom namespaced tables first, then known config fields.
    /// Returns `None` if the key is missing or the type cannot be deserialized.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::default();
    /// let port: Option<u16> = config.get("server.port");
    /// assert_eq!(port, Some(3000));
    /// ```
    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        {
            let mut parts = key.split('.');
            if let Some(first) = parts.next() {
                if let Some(val) = self.custom.get(first) {
                    let mut cursor = val;
                    let mut found = true;
                    for part in parts {
                        if let Some(next) = cursor.get(part) {
                            cursor = next;
                        } else {
                            found = false;
                            break;
                        }
                    }
                    if found {
                        if let Ok(parsed) = T::deserialize(cursor.clone()) {
                            return Some(parsed);
                        }
                    }
                }
            }
        }

        let root = toml::Value::try_from(self).ok()?;
        let mut cursor = &root;
        for part in key.split('.') {
            cursor = cursor.get(part)?;
        }

        T::deserialize(cursor.clone()).ok()
    }


    /// Get a required typed configuration value, returning a `ConfigError` on failure
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::default();
    /// let port = config.get_required::<u16>("server.port")
    ///     .map_err(|e| eprintln!("missing config: {e}")).unwrap();
    /// assert_eq!(port, 3000);
    /// ```
    pub fn get_required<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<T, ConfigError> {
        self.get(key).ok_or_else(|| {
            if self.has_key(key) {
                ConfigError::InvalidType(key.to_string())
            } else {
                ConfigError::MissingKey(key.to_string())
            }
        })
    }


    /// Convenience method: get a `u16` value or return a `ConfigError`
    pub fn get_u16(&self, key: &str) -> Result<u16, ConfigError> {
        self.get_required(key)
    }


    /// Convenience method: get a `bool` value or return a `ConfigError`
    pub fn get_bool(&self, key: &str) -> Result<bool, ConfigError> {
        self.get_required(key)
    }
}
