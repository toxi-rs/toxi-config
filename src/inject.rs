//! The loaded settings as environment variable names, so `toxi.toml` and
//! `.env` are interchangeable: `[server] host` answers to `SERVER_HOST`.
//!
//! `load` sets only the `[env]` table in the process environment. Every
//! other setting is kept in the `Config`, where `var` finds it, and goes
//! into the process environment only when the app asks for it.

use std::env;

use crate::Config;

fn is_set(key: &str) -> bool {
    env::var(key).map(|v| !v.is_empty()).unwrap_or(false)
}

impl Config {
    /// Record the environment this config resolved against, plus every
    /// setting under its variable name, then export what was asked for.
    pub(crate) fn finish_env(&mut self) {
        self.inject_env_table();
        if env::var("TOXI_EXPORT_ENV").map(|v| matches!(v.trim(), "1" | "true" | "yes" | "on")).unwrap_or(false) {
            self.inject_env_vars();
        }
        self.capture_env();
    }

    /// Record the environment, with the settings folded in under their
    /// variable names. A real variable wins over a setting.
    pub(crate) fn capture_env(&mut self) {
        let mut captured: std::collections::HashMap<String, String> = env::vars().collect();
        for (key, value) in self.env_pairs() {
            let empty = captured.get(&key).map(|v| v.is_empty()).unwrap_or(true);
            if empty {
                captured.insert(key, value);
            }
        }
        self.captured = captured;
    }

    /// Write every setting into the process environment as `SECTION_KEY`,
    /// without overwriting a variable that is already set.
    ///
    /// `load` does not do this by default, so a library you call never sees
    /// settings it was not meant to. Call this when something reads
    /// `std::env` for a value your `toxi.toml` holds, or set
    /// `TOXI_EXPORT_ENV=1` to have `load` do it.
    ///
    /// ```rust
    /// use toxi_config::Config;
    ///
    /// let config = Config::load().unwrap_or_default();
    /// config.export_env();
    /// ```
    pub fn export_env(&self) {
        self.inject_env_vars();
    }

    /// Set the `[env]` entries that are not already set.
    pub(crate) fn inject_env_table(&self) {
        for (key, value) in &self.env {
            if !is_set(key) {
                env::set_var(key, value);
            }
        }
    }

    /// Set `[env]` and every section and table in the process environment.
    pub(crate) fn inject_env_vars(&self) {
        for (key, value) in self.env_pairs() {
            if !is_set(&key) {
                env::set_var(key, value);
            }
        }
    }

    /// Every setting as `(NAME, value)`, `[env]` first, in priority order:
    /// the first pair for a name wins.
    pub(crate) fn env_pairs(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> =
            self.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        // `custom` is flattened, so known sections and your own tables all
        // sit at the top level and get the same `SECTION_KEY` names.
        if let Ok(toml::Value::Table(table)) = toml::Value::try_from(self) {
            for (key, value) in table {
                if key != "env" {
                    flatten(&key.to_uppercase(), &value, &mut out);
                }
            }
        }
        out
    }
}

/// `[google.oauth] client_id` becomes `GOOGLE_OAUTH_CLIENT_ID`.
fn flatten(prefix: &str, value: &toml::Value, out: &mut Vec<(String, String)>) {
    match value {
        toml::Value::Table(table) => {
            for (key, val) in table {
                flatten(&format!("{}_{}", prefix, key.to_uppercase()), val, out);
            }
        }
        toml::Value::String(s) => out.push((prefix.to_string(), s.clone())),
        other => out.push((prefix.to_string(), other.to_string())),
    }
}
