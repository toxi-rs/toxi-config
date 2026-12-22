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

        if let Some(root) = toml::Value::try_from(self).ok() {
            let mut cursor = Some(&root);
            for part in key.split('.') {
                cursor = cursor.and_then(|c| c.get(part));
            }
            if let Some(found) = cursor {
                if let Ok(parsed) = T::deserialize(found.clone()) {
                    return Some(parsed);
                }
            }
        }

        // A name the structure does not carry is an environment variable.
        // Without this `get("GITHUB_CLIENT_ID")` is None on a host that
        // exports it, and the caller reads that as unconfigured.
        self.captured
            .get(key)
            .filter(|v| !v.is_empty())
            .and_then(|raw| from_env_string::<T>(raw))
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

/// An environment variable is text. Try it as text first, then as whatever
/// TOML makes of it, so `PORT=3000` reads as a number and a string that
/// happens to look like one still reads as a string.
fn from_env_string<T: for<'de> Deserialize<'de>>(raw: &str) -> Option<T> {
    if let Ok(parsed) = T::deserialize(toml::Value::String(raw.to_string())) {
        return Some(parsed);
    }
    let wrapped = format!("v = {raw}");
    let value: toml::Value = toml::from_str(&wrapped).ok()?;
    T::deserialize(value.get("v")?.clone()).ok()
}

#[cfg(test)]
mod env_fallback {
    use crate::Config;

    /// A name with no dot is an environment variable, and a deployment
    /// that sets one on the host expects to be able to read it back.
    #[test]
    fn a_plain_name_comes_back_from_the_environment() {
        let mut config = Config::default();
        config
            .captured
            .insert("GITHUB_CLIENT_ID".to_string(), "Iv1.abc".to_string());

        assert_eq!(
            config.get::<String>("GITHUB_CLIENT_ID"),
            Some("Iv1.abc".to_string())
        );
        assert_eq!(config.var("GITHUB_CLIENT_ID"), config.get("GITHUB_CLIENT_ID"));
    }

    #[test]
    fn a_number_in_the_environment_parses() {
        let mut config = Config::default();
        config
            .captured
            .insert("WORKER_COUNT".to_string(), "12".to_string());

        assert_eq!(config.get::<u16>("WORKER_COUNT"), Some(12));
        assert_eq!(config.get::<bool>("WORKER_COUNT"), None);
    }

    /// The structure still wins, so nothing that resolved before moves.
    #[test]
    fn the_config_structure_is_still_consulted_first() {
        let mut config = Config::default();
        config
            .captured
            .insert("server.port".to_string(), "9999".to_string());

        assert_eq!(config.get::<u16>("server.port"), Some(3000));
    }

    #[test]
    fn an_unset_name_is_still_none() {
        let config = Config::default();
        assert_eq!(config.get::<String>("NOTHING_SETS_THIS"), None);
    }
}
