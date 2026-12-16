//! Environment over file for the typed sections, and the `[env]` table.

use super::*;



// ── Environment over file, for the typed sections ───────────────────

#[test]
fn env_overrides_the_file_for_the_typed_sections() {
    let toml_str = r#"
        [server]
        host = "0.0.0.0"
        port = 8080

        [database]
        url = "sqlite://./data.db"
    "#;
    let config = config_from_toml_with_env(
        toml_str,
        &[
            ("SERVER_PORT", "9123"),
            ("SERVER_HOST", "127.0.0.1"),
            ("DATABASE_URL", "postgres://host/db"),
        ],
    )
    .unwrap();
    assert_eq!(config.server.port, 9123);
    assert_eq!(config.server.host, "127.0.0.1");
    assert_eq!(config.database.url, "postgres://host/db");
}


#[test]
fn a_platform_port_wins_over_the_file() {
    // What every container host does: inject PORT and expect it to be used.
    let toml_str = r#"
        [server]
        port = 8080
    "#;
    let config = config_from_toml_with_env(toml_str, &[("PORT", "80")]).unwrap();
    assert_eq!(config.server.port, 80);
}


#[test]
fn the_namespaced_name_beats_the_platform_alias() {
    let toml_str = "[server]\nport = 8080\n";
    let config =
        config_from_toml_with_env(toml_str, &[("PORT", "80"), ("SERVER_PORT", "9000")]).unwrap();
    assert_eq!(config.server.port, 9000);
}


#[test]
fn the_file_still_applies_when_nothing_is_set() {
    let toml_str = "[server]\nport = 8080\nhost = \"0.0.0.0\"\n";
    let config = config_from_toml_with_env(toml_str, &[]).unwrap();
    assert_eq!(config.server.port, 8080);
    assert_eq!(config.server.host, "0.0.0.0");
}


#[test]
fn an_empty_variable_does_not_override() {
    let toml_str = "[database]\nurl = \"sqlite://./data.db\"\n";
    let config = config_from_toml_with_env(toml_str, &[("DATABASE_URL", "")]).unwrap();
    assert_eq!(config.database.url, "sqlite://./data.db");
}


#[test]
fn an_unparseable_port_is_an_error_rather_than_a_silent_fallback() {
    let toml_str = "[server]\nport = 8080\n";
    let err = config_from_toml_with_env(toml_str, &[("SERVER_PORT", "http")]).unwrap_err();
    match err {
        ConfigError::InvalidEnvValue { name, value } => {
            assert_eq!(name, "SERVER_PORT");
            assert_eq!(value, "http");
        }
        other => panic!("expected InvalidEnvValue, got {other:?}"),
    }
}


#[test]
fn the_injected_env_agrees_with_the_override() {
    // inject_env_vars runs after the override, so SERVER_PORT in the
    // process environment must report the port the server will bind.
    let toml_str = "[server]\nport = 8080\n";
    let config = config_from_toml_with_env(toml_str, &[("PORT", "4321")]).unwrap();
    assert_eq!(config.server.port, 4321);
    assert_eq!(config.get_u16("server.port").unwrap(), 4321);
}


#[test]
fn secrets_and_lists_come_from_the_environment() {
    let toml_str = r#"
        [security]
        jwt_secret = "change-me-in-production"
    "#;
    let config = config_from_toml_with_env(
        toml_str,
        &[
            ("JWT_SECRET", "a-real-secret"),
            ("CORS_ORIGINS", "https://a.example, https://b.example"),
        ],
    )
    .unwrap();
    assert_eq!(config.security.jwt_secret, "a-real-secret");
    assert_eq!(
        config.security.cors_origins,
        vec!["https://a.example", "https://b.example"]
    );
}


#[test]
fn a_bare_host_variable_is_ignored() {
    // Many shells set HOST to the machine name; binding to it would break.
    let toml_str = "[server]\nhost = \"0.0.0.0\"\n";
    let config = config_from_toml_with_env(toml_str, &[("HOST", "some-machine-name")]).unwrap();
    assert_eq!(config.server.host, "0.0.0.0");
}


// Test 6: TOML values are used directly (no hardcoded env var overrides)
#[test]
fn test_toml_values_used_directly() {
    let toml = r#"[server]
        port = 9000"#;
    let config = config_from_toml_with_env(toml, &[]).unwrap();
    assert_eq!(config.server.port, 9000);
    assert_eq!(
        config.get::<u16>("server.port").unwrap(),
        9000
    );
}


// Test 6b: Custom env vars via [env] table override config values
#[test]
fn test_custom_env_table_overrides() {
    let toml = r#"
        [server]
        port = 3000

        [env]
        MY_PORT = "9000"
    "#;
    // Read back inside the guard: the injected variable is cleaned up when
    // it drops, so this cannot go through the helper.
    let _guard = EnvGuard::acquire();
    for name in TYPED_ENV_NAMES {
        env::remove_var(name);
    }
    let mut config: Config = toml::from_str(toml).unwrap();
    let pre: HashSet<String> = env::vars().map(|(k, _)| k).collect();
    config.collect_env_overrides(&pre).unwrap();
    config.apply_typed_env_overrides().unwrap();
    config.inject_env_vars();

    assert_eq!(config.server.port, 3000);
    assert_eq!(env::var("MY_PORT").unwrap(), "9000");
}


#[test]
fn test_flat_env_table_injection() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [env]
        FLAT_TEST_VAR = "flat_value"
    "#;
    let prev = env::var("FLAT_TEST_VAR").ok();
    env::remove_var("FLAT_TEST_VAR");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("FLAT_TEST_VAR").unwrap(), "flat_value");

    if let Some(v) = prev {
        env::set_var("FLAT_TEST_VAR", v);
    } else {
        env::remove_var("FLAT_TEST_VAR");
    }
}

#[test]
fn a_value_can_be_read_by_name_without_touching_std_env() {
    let toml_str = r#"
        [env]
        LOG_LEVEL = "debug"
    "#;
    let config = config_from_toml_with_env(toml_str, &[("GITHUB_CLIENT_ID", "abc123")]).unwrap();

    assert_eq!(config.var("GITHUB_CLIENT_ID").as_deref(), Some("abc123"));
    assert_eq!(config.var("LOG_LEVEL").as_deref(), Some("debug"));
    assert_eq!(config.var("NOTHING_SET"), None);
}

#[test]
fn a_named_value_has_a_fallback_and_a_parsed_form() {
    let config = config_from_toml_with_env("[server]\nport = 8080\n", &[("WORKERS", "8")]).unwrap();

    assert_eq!(config.var_or("MISSING", "default"), "default");
    assert_eq!(config.var_as::<u32>("WORKERS"), Some(8));
    assert_eq!(config.var_as::<u32>("MISSING"), None);
    assert!(config.is_set("WORKERS"));
    assert!(!config.is_set("MISSING"));
}

#[test]
fn a_dotted_name_reaches_the_typed_sections() {
    let config = config_from_toml_with_env("[server]\nhost = \"0.0.0.0\"\n", &[]).unwrap();
    assert_eq!(config.var("server.host").as_deref(), Some("0.0.0.0"));
}

#[test]
fn the_environment_is_reported_without_a_string_compare() {
    let mut config = Config::default();
    config.app.environment = "production".into();
    assert!(config.is_production());
    assert!(!config.is_development());
    assert_eq!(config.environment(), Environment::Production);
}
