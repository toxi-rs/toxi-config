//! Custom namespaced tables: discovering them, and folding environment
//! variables back into them.

use std::collections::{HashMap, HashSet};
use std::env;

use crate::{Config, ConfigError};

/// A registry entry mapping an uppercase env prefix to a config path within `custom`.
pub(crate) struct NamespaceEntry {
    /// Uppercase prefix with trailing underscore, e.g. `"DEMO_SERVICE_"`.
    pub(crate) env_prefix: String,
    /// Segments of the config path, e.g. `["demo", "service"]`.
    pub(crate) config_path: Vec<String>,
}

/// Coerce a raw environment variable string into the most specific `toml::Value` variant.
///
/// Order of precedence: Boolean → Integer → Float → String.
pub(crate) fn coerce_env_value(raw: &str) -> toml::Value {
    let trimmed = raw.trim();

    // Stage 1 — Boolean (exact case-insensitive match only)
    match trimmed.to_lowercase().as_str() {
        "true" => return toml::Value::Boolean(true),
        "false" => return toml::Value::Boolean(false),
        _ => {}
    }

    // Stage 2 — Integer (base-10 digits, optional leading minus)
    if let Ok(n) = trimmed.parse::<i64>() {
        return toml::Value::Integer(n);
    }

    // Stage 3 — Float (must contain `.`, `e`, `E`, `inf`, or `nan`)
    if trimmed.contains('.')
        || trimmed.contains('e')
        || trimmed.contains('E')
        || trimmed.eq_ignore_ascii_case("inf")
        || trimmed.eq_ignore_ascii_case("-inf")
        || trimmed.eq_ignore_ascii_case("nan")
    {
        if let Ok(f) = trimmed.parse::<f64>() {
            return toml::Value::Float(f);
        }
    }

    // Stage 4 — String fallthrough (preserve original casing)
    toml::Value::String(raw.to_string())
}

impl Config {

    /// Collect environment variable overrides and inject them into `self.custom`.
    ///
    /// Scans all current `std::env::vars()`, matches them against the existing
    /// namespace registry (built from `self.custom` keys), and injects typed values
    /// into the correct nested path within the `custom` HashMap.
    ///
    /// `pre_dotenv_keys` is a snapshot of env var names taken **before** `.env`
    /// was loaded, so real OS-level variables (PATH, HOME, XDG_*) are excluded.
    pub(crate) fn collect_env_overrides(&mut self, pre_dotenv_keys: &HashSet<String>) -> Result<(), ConfigError> {
        let registry = self.build_namespace_registry()?;

        for (env_name, raw_value) in env::vars() {
            if pre_dotenv_keys.contains(&env_name) {
                continue;
            }

            let Some(entry) = registry.iter().find(|e| {
                env_name.starts_with(&e.env_prefix)
                    || env_name == e.env_prefix.trim_end_matches('_')
            }) else {
                continue;
            };

            let remaining = if env_name.starts_with(&entry.env_prefix) {
                &env_name[entry.env_prefix.len()..]
            } else {
                ""
            };

            if remaining.is_empty() {
                continue;
            }
            let field_key = remaining.to_lowercase();
            let value = coerce_env_value(&raw_value);

            Self::inject_env_override(&mut self.custom, &entry.config_path, &field_key, value);
        }

        Ok(())
    }


    /// Build a sorted namespace registry from known sections and custom HashMap keys.
    ///
    /// Each entry maps an uppercase env prefix (e.g., `DEMO_SERVICE_`) to a config
    /// path (e.g., `["demo", "service"]`). The registry is sorted longest-prefix-first
    /// so that `DEMO_SERVICE_` is matched before `DEMO_`.
    ///
    /// If two different config paths produce the same env prefix, a
    /// `ConfigError::AmbiguousNamespace` is returned.
    pub(crate) fn build_namespace_registry(&self) -> Result<Vec<NamespaceEntry>, ConfigError> {
        let mut registry: Vec<NamespaceEntry> = Vec::new();

        // Recursively collect paths from custom HashMap
        for (key, value) in &self.custom {
            Self::collect_custom_paths(key, value, &[], &mut registry);
        }

        // Check for ambiguous prefixes
        let mut seen: HashMap<String, Vec<String>> = HashMap::new();
        for entry in &registry {
            seen.entry(entry.env_prefix.clone())
                .or_default()
                .push(entry.config_path.join("."));
        }

        for (prefix, paths) in &seen {
            let unique: HashSet<&str> = paths.iter().map(|s| s.as_str()).collect();
            if unique.len() > 1 {
                return Err(ConfigError::AmbiguousNamespace {
                    prefix: prefix.clone(),
                    candidates: unique.into_iter().map(|s| s.to_string()).collect(),
                });
            }
        }

        // Sort longest prefix first for longest-match resolution
        registry.sort_by_key(|e| std::cmp::Reverse(e.env_prefix.len()));
        Ok(registry)
    }


    /// Recursively walk a TOML value tree and register every table path as a namespace entry.
    pub(crate) fn collect_custom_paths(
        key: &str,
        value: &toml::Value,
        ancestors: &[String],
        registry: &mut Vec<NamespaceEntry>,
    ) {
        if let toml::Value::Table(table) = value {
            let mut path: Vec<String> = ancestors.to_vec();
            // If the key itself contains dots (from serde flatten of [demo.service]),
            // split into individual segments
            for segment in key.split('.') {
                path.push(segment.to_string());
            }

            let prefix = path.iter()
                .map(|s| s.to_uppercase())
                .collect::<Vec<_>>()
                .join("_")
                + "_";

            registry.push(NamespaceEntry {
                env_prefix: prefix,
                config_path: path.clone(),
            });

            // Recurse into sub-tables for dotted sub-table detection
            for (sub_key, sub_val) in table {
                Self::collect_custom_paths(sub_key, sub_val, &path, registry);
            }
        }
    }


    /// Inject a typed value into `self.custom` at the path described by `config_path`
    /// with the leaf key `field_key`.
    ///
    /// For a flat namespace `["demo"]` with field_key `"url"`, this writes
    /// `custom["demo"]["url"] = value`.
    ///
    /// For a nested path `["demo", "service"]` with field_key `"url"`, this writes
    /// `custom["demo"]["service"]["url"] = value`.
    pub(crate) fn inject_env_override(
        custom: &mut HashMap<String, toml::Value>,
        config_path: &[String],
        field_key: &str,
        value: toml::Value,
    ) {
        if config_path.is_empty() {
            return;
        }

        let namespace = &config_path[0];
        let Some(toml::Value::Table(ref mut top_table)) = custom.get_mut(namespace) else {
            return;
        };

        if config_path.len() == 1 {
            top_table.insert(field_key.to_string(), value);
            return;
        }

        let mut current = top_table;
        for segment in &config_path[1..] {
            match current.get_mut(segment) {
                Some(toml::Value::Table(ref mut next)) => current = next,
                _ => return,
            }
        }
        current.insert(field_key.to_string(), value);
    }
}
