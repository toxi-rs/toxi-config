//! Custom namespaced tables and the environment variables that address them.

use super::*;


#[test]
fn test_namespaced_env_injection() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [google]
        client_id = "g-123"
        client_secret = "g-secret"
    "#;
    let prev_id = env::var("GOOGLE_CLIENT_ID").ok();
    let prev_secret = env::var("GOOGLE_CLIENT_SECRET").ok();
    env::remove_var("GOOGLE_CLIENT_ID");
    env::remove_var("GOOGLE_CLIENT_SECRET");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("GOOGLE_CLIENT_ID").unwrap(), "g-123");
    assert_eq!(env::var("GOOGLE_CLIENT_SECRET").unwrap(), "g-secret");

    if let Some(v) = prev_id {
        env::set_var("GOOGLE_CLIENT_ID", v);
    } else {
        env::remove_var("GOOGLE_CLIENT_ID");
    }
    if let Some(v) = prev_secret {
        env::set_var("GOOGLE_CLIENT_SECRET", v);
    } else {
        env::remove_var("GOOGLE_CLIENT_SECRET");
    }
}


#[test]
fn test_nested_namespaced_env_injection() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [google.oauth]
        client_id = "nested-123"
        client_secret = "nested-secret"
    "#;
    let prev_id = env::var("GOOGLE_OAUTH_CLIENT_ID").ok();
    let prev_secret = env::var("GOOGLE_OAUTH_CLIENT_SECRET").ok();
    env::remove_var("GOOGLE_OAUTH_CLIENT_ID");
    env::remove_var("GOOGLE_OAUTH_CLIENT_SECRET");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("GOOGLE_OAUTH_CLIENT_ID").unwrap(), "nested-123");
    assert_eq!(env::var("GOOGLE_OAUTH_CLIENT_SECRET").unwrap(), "nested-secret");

    if let Some(v) = prev_id {
        env::set_var("GOOGLE_OAUTH_CLIENT_ID", v);
    } else {
        env::remove_var("GOOGLE_OAUTH_CLIENT_ID");
    }
    if let Some(v) = prev_secret {
        env::set_var("GOOGLE_OAUTH_CLIENT_SECRET", v);
    } else {
        env::remove_var("GOOGLE_OAUTH_CLIENT_SECRET");
    }
}


#[test]
fn test_single_name_var_in_namespace() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [platform]
        name = "myapp"
    "#;
    let prev = env::var("PLATFORM_NAME").ok();
    env::remove_var("PLATFORM_NAME");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("PLATFORM_NAME").unwrap(), "myapp");

    if let Some(v) = prev {
        env::set_var("PLATFORM_NAME", v);
    } else {
        env::remove_var("PLATFORM_NAME");
    }
}


#[test]
fn test_os_env_takes_precedence_over_namespaced() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [google]
        client_id = "toml-value"
    "#;
    let prev = env::var("GOOGLE_CLIENT_ID").ok();
    env::set_var("GOOGLE_CLIENT_ID", "os-value");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("GOOGLE_CLIENT_ID").unwrap(), "os-value");

    if let Some(v) = prev {
        env::set_var("GOOGLE_CLIENT_ID", v);
    } else {
        env::remove_var("GOOGLE_CLIENT_ID");
    }
}


#[test]
fn test_env_table_takes_precedence_over_namespace() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [env]
        GOOGLE_CLIENT_ID = "from-env-table"

        [google]
        client_id = "from-namespace"
    "#;
    let prev = env::var("GOOGLE_CLIENT_ID").ok();
    env::remove_var("GOOGLE_CLIENT_ID");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("GOOGLE_CLIENT_ID").unwrap(), "from-env-table");

    if let Some(v) = prev {
        env::set_var("GOOGLE_CLIENT_ID", v);
    } else {
        env::remove_var("GOOGLE_CLIENT_ID");
    }
}


#[test]
fn test_get_namespaced_custom_value() {
    let toml_str = r#"
        [google]
        client_id = "abc"

        [google.oauth]
        redirect_url = "http://localhost/callback"
    "#;
    let config: Config = toml::from_str(toml_str).unwrap();
    assert_eq!(config.get::<String>("google.client_id").unwrap(), "abc");
    assert_eq!(
        config.get::<String>("google.oauth.redirect_url").unwrap(),
        "http://localhost/callback"
    );
}


#[test]
fn test_has_key_namespaced() {
    let toml_str = r#"
        [platform]
        name = "test"

        [platform.api]
        key = "secret"
    "#;
    let config: Config = toml::from_str(toml_str).unwrap();
    assert!(config.has_key("platform.name"));
    assert!(config.has_key("platform.api.key"));
    assert!(!config.has_key("platform.missing"));
}


#[test]
fn test_non_string_namespaced_values() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [myapp]
        port = 8080
        debug = true
    "#;
    let prev_port = env::var("MYAPP_PORT").ok();
    let prev_debug = env::var("MYAPP_DEBUG").ok();
    env::remove_var("MYAPP_PORT");
    env::remove_var("MYAPP_DEBUG");

    let config: Config = toml::from_str(toml_str).unwrap();
    config.inject_env_vars();

    assert_eq!(env::var("MYAPP_PORT").unwrap(), "8080");
    assert_eq!(env::var("MYAPP_DEBUG").unwrap(), "true");

    if let Some(v) = prev_port {
        env::set_var("MYAPP_PORT", v);
    } else {
        env::remove_var("MYAPP_PORT");
    }
    if let Some(v) = prev_debug {
        env::set_var("MYAPP_DEBUG", v);
    } else {
        env::remove_var("MYAPP_DEBUG");
    }
}


// ── New: Scenario Tests ─────────────────────────────────────────────

// Test 1: Flat custom namespace with string override
#[test]
fn test_flat_custom_string_override() {
    let toml = r#"[demo]
        url = "from-toml""#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_URL", "from-dotenv")],
    )
    .unwrap();
    assert_eq!(
        config.get::<String>("demo.url").unwrap(),
        "from-dotenv"
    );
}


// Test 2: Flat custom namespace with integer override
#[test]
fn test_flat_custom_integer_override() {
    let toml = r#"[demo]
        timeout = 10"#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_TIMEOUT", "30")],
    )
    .unwrap();
    assert_eq!(config.get::<i64>("demo.timeout").unwrap(), 30);
}


// Test 3: Flat custom namespace with boolean override
#[test]
fn test_flat_custom_boolean_override() {
    let toml = r#"[demo]
        debug = false"#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_DEBUG", "true")],
    )
    .unwrap();
    assert!(config.get::<bool>("demo.debug").unwrap());
}


// Test 4: Dotted sub-table namespace with string override
#[test]
fn test_dotted_subtable_override() {
    let toml = r#"[demo.service]
        url = "from-toml-nested""#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_SERVICE_URL", "from-dotenv-nested")],
    )
    .unwrap();
    assert_eq!(
        config.get::<String>("demo.service.url").unwrap(),
        "from-dotenv-nested"
    );
}


// Test 5: Multiple custom namespaces
#[test]
fn test_multiple_custom_namespace_overrides() {
    let toml = r#"
        [demo]
        url = "demo-toml"

        [google]
        client_id = "google-toml"
    "#;
    let config = config_from_toml_with_env(
        toml,
        &[
            ("DEMO_URL", "demo-dotenv"),
            ("GOOGLE_CLIENT_ID", "google-dotenv"),
        ],
    )
    .unwrap();
    assert_eq!(
        config.get::<String>("demo.url").unwrap(),
        "demo-dotenv"
    );
    assert_eq!(
        config.get::<String>("google.client_id").unwrap(),
        "google-dotenv"
    );
}


// Test 7: No env override — TOML value preserved
#[test]
fn test_no_env_override_preserves_toml() {
    let toml = r#"[demo]
        url = "from-toml"
        timeout = 10"#;
    let config = config_from_toml_with_env(toml, &[]).unwrap();
    assert_eq!(
        config.get::<String>("demo.url").unwrap(),
        "from-toml"
    );
    assert_eq!(config.get::<i64>("demo.timeout").unwrap(), 10);
}


// Test 8: Partial override — some properties overridden, others not
#[test]
fn test_partial_override() {
    let toml = r#"[demo]
        url = "toml-url"
        timeout = 10"#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_URL", "env-url")],
    )
    .unwrap();
    assert_eq!(
        config.get::<String>("demo.url").unwrap(),
        "env-url"
    );
    assert_eq!(config.get::<i64>("demo.timeout").unwrap(), 10);
}


// Test 9: OS env vars are ignored (pre_dotenv_keys guard)
#[test]
fn test_os_env_vars_ignored() {
    // Use the real load_path which takes a real pre_dotenv_keys snapshot.
    // We create a minimal TOML with no custom namespaces to avoid collision.
    let _guard = EnvGuard::acquire();
    let prev_path = env::var("PATH").ok();
    let prev_home = env::var("HOME").ok();
    env::set_var("PATH", "/usr/bin:/bin");
    env::set_var("HOME", "/root");
    // load_from takes a snapshot internally and will blacklist PATH/HOME
    let config = Config::load_from("non-existent.toml").unwrap();
    assert!(config.get::<String>("path").is_none());
    assert!(config.get::<String>("home").is_none());
    if let Some(v) = prev_path {
        env::set_var("PATH", v);
    } else {
        env::remove_var("PATH");
    }
    if let Some(v) = prev_home {
        env::set_var("HOME", v);
    } else {
        env::remove_var("HOME");
    }
}


// Test 10: Ambiguous namespace detection — dotted vs flat collision
#[test]
fn test_ambiguous_namespace_dotted_vs_flat() {
    let toml = r#"
        [demo_service]
        url = "flat"

        [demo.service]
        url = "dotted"
    "#;
    let result = config_from_toml_with_env(toml, &[]);
    assert!(result.is_err());
    match result {
        Err(ConfigError::AmbiguousNamespace { prefix, candidates }) => {
            assert_eq!(prefix, "DEMO_SERVICE_");
            assert!(candidates.contains(&"demo_service".to_string()));
            assert!(candidates.contains(&"demo.service".to_string()));
        }
        _ => panic!("expected AmbiguousNamespace error"),
    }
}


// Test 11: Case-sensitive collision detection
#[test]
fn test_case_sensitive_collision() {
    let toml = r#"
        [demo]
        url = "lower"

        [DEMO]
        url = "upper"
    "#;
    let result = config_from_toml_with_env(toml, &[]);
    assert!(result.is_err());
    match result {
        Err(ConfigError::AmbiguousNamespace { prefix, .. }) => {
            assert_eq!(prefix, "DEMO_");
        }
        _ => panic!("expected AmbiguousNamespace error"),
    }
}


// Test 12: Env var with no matching namespace is ignored
#[test]
fn test_unknown_env_var_ignored() {
    let toml = r#"[demo]
        url = "ok""#;
    let config = config_from_toml_with_env(
        toml,
        &[("UNKNOWN_KEY", "somevalue")],
    )
    .unwrap();
    // Unknown key does not appear in custom
    assert!(!config.custom.contains_key("unknown"));
    // Known namespace still works
    assert_eq!(
        config.get::<String>("demo.url").unwrap(),
        "ok"
    );
}


// Test 13: Table-level override is silently skipped
#[test]
fn test_table_level_override_skipped() {
    let toml = r#"[demo.service]
        url = "nested""#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_SERVICE", "not-a-property")],
    )
    .unwrap();
    // The table-level env var (no remaining key) is skipped
    // The nested value from TOML is preserved
    assert_eq!(
        config.get::<String>("demo.service.url").unwrap(),
        "nested"
    );
}
