//! Writing the loaded configuration back out as environment variables, so
//! that `toxi.toml` and `.env` are interchangeable.

use std::env;

use crate::Config;

impl Config {
    /// Record the environment this config resolved against.
    pub(crate) fn capture_env(&mut self) {
        self.captured = std::env::vars().collect();
    }

    /// Inject `[env]` entries, known config sections, and namespaced tables into the
    /// process environment.
    ///
    /// Every TOML section becomes an uppercase env prefix: `[server] host = "x"` produces
    /// `SERVER_HOST=x`. This means `toxi.toml` and `.env` are equivalent — a value can
    /// be defined in either place and both `config.get("section.key")` and
    /// `std::env::var("SECTION_KEY")` work.
    ///
    /// **Resolution order** (highest to lowest priority):
    /// 1. Real OS environment variables
    /// 2. `.env` file entries (loaded earlier via `dotenv`)
    /// 3. `[env]` flat table entries
    /// 4. Known sections (`[server]`, `[app]`, `[database]`, etc.)
    /// 5. Custom namespaced tables (`[google]`, `[platform]`, etc.)
    ///
    /// A variable is only set if it is not already defined (or is empty) in the
    /// OS environment, so real env vars and `.env` entries always take precedence.
    pub(crate) fn inject_env_vars(&self) {
        for (key, value) in &self.env {
            let already_set = env::var(key)
                .map(|v| !v.is_empty())
                .unwrap_or(false);
            if !already_set {
                env::set_var(key, value);
            }
        }

        // Serialize self to TOML and inject every top-level table as namespaced env vars.
        // Because `custom` uses #[serde(flatten)], both known sections (server, app, …)
        // and custom tables (google, platform, …) appear at the top level — so they all
        // produce the same env-var pattern: e.g. `[server] host = "x"` → `SERVER_HOST=x`.
        if let Ok(toml::Value::Table(table)) = toml::Value::try_from(self) {
            for (key, value) in table {
                if key == "env" {
                    continue; // already handled above
                }
                Self::inject_namespaced_env(&key, &value);
            }
        }
    }


    /// Recursively flatten a TOML value into environment variables.
    ///
    /// - Table `[google]` with `client_id = "abc"` produces `GOOGLE_CLIENT_ID=abc`.
    /// - Nested `[google.oauth]` with `client_id = "abc"` produces `GOOGLE_OAUTH_CLIENT_ID=abc`.
    /// - Non-string values (integers, booleans) are converted to strings.
    /// - Existing (non-empty) OS env vars are never overwritten.
    pub(crate) fn inject_namespaced_env(prefix: &str, value: &toml::Value) {
        let upper_prefix = prefix.to_uppercase();
        match value {
            toml::Value::Table(table) => {
                for (key, val) in table {
                    let env_key = format!("{}_{}", upper_prefix, key.to_uppercase());
                    Self::inject_namespaced_env(&env_key, val);
                }
            }
            _ => {
                let already_set = env::var(prefix)
                    .map(|v| !v.is_empty())
                    .unwrap_or(false);
                if !already_set {
                    let s = match value {
                        toml::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    env::set_var(prefix, s);
                }
            }
        }
    }
}
