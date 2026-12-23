//! Defaults, environment parsing, and value coercion.

use super::*;


// ── Existing tests (preserved) ──────────────────────────────────────

#[test]
fn test_default_config() {
    let config = Config::default();
    assert_eq!(config.server.host, "127.0.0.1");
    assert_eq!(config.server.port, 3000);
}


#[test]
fn test_environment_parsing() {
    assert_eq!(Environment::from_str("production"), Environment::Production);
    assert_eq!(Environment::from_str("PROD"), Environment::Production);
}


#[test]
fn test_get_required_typed_values() {
    let config = Config::default();
    assert_eq!(config.get_u16("server.port").unwrap(), 3000);
}


#[test]
fn test_invalid_server_port_in_toml_returns_error() {
    let _guard = EnvGuard::acquire();
    let toml_str = r#"
        [server]
        port = "not-a-port"
    "#;
    let result = toml::from_str::<Config>(toml_str);
    assert!(result.is_err());
}


#[test]
fn test_config_defaults_work_without_env_vars() {
    let _guard = EnvGuard::acquire();
    let cfg = Config::load_from("non-existent.toml").unwrap();
    // All defaults should work, no env vars forced
    assert_eq!(cfg.server.host, "127.0.0.1");
    assert_eq!(cfg.server.port, 3000);
    assert_eq!(cfg.database.url, "");
    assert_eq!(cfg.cache.driver, "memory");
}


// Test 14: Float coercion
#[test]
fn test_float_coercion() {
    let toml = r#"[demo]
        threshold = 0.5"#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_THRESHOLD", "0.75")],
    )
    .unwrap();
    let val: f64 = config.get("demo.threshold").unwrap();
    assert!((val - 0.75).abs() < 1e-10);
}


// Test: coerce_env_value boolean
#[test]
fn test_coerce_boolean() {
    assert_eq!(coerce_env_value("true"), toml::Value::Boolean(true));
    assert_eq!(coerce_env_value("TRUE"), toml::Value::Boolean(true));
    assert_eq!(coerce_env_value("false"), toml::Value::Boolean(false));
    assert_eq!(coerce_env_value("FALSE"), toml::Value::Boolean(false));
}


// Test: coerce_env_value integer
#[test]
fn test_coerce_integer() {
    assert_eq!(coerce_env_value("30"), toml::Value::Integer(30));
    assert_eq!(coerce_env_value("-5"), toml::Value::Integer(-5));
    assert_eq!(coerce_env_value("0"), toml::Value::Integer(0));
    // Not an integer (has decimal)
    match coerce_env_value("3.14") {
        toml::Value::Float(_) => {}
        _ => panic!("expected Float"),
    }
}


// Test: coerce_env_value float
#[test]
fn test_coerce_float() {
    match coerce_env_value("2.5") {
        toml::Value::Float(f) => assert!((f - 2.5).abs() < 1e-10),
        _ => panic!("expected Float"),
    }
}


// Test: coerce_env_value string fallthrough
#[test]
fn test_coerce_string() {
    assert_eq!(
        coerce_env_value("hello"),
        toml::Value::String("hello".to_string())
    );
    assert_eq!(
        coerce_env_value("abc123"),
        toml::Value::String("abc123".to_string())
    );
}


// Test 15: String that looks numeric, coerced to typed Value
// "2.0" contains '.' → Float(2.0). The type in custom is Float,
// so reading as f64 works correctly. Reading as String would fail
// because serde's String visitor does not accept visit_f64.
#[test]
fn test_numeric_like_string_override() {
    let toml = r#"[demo]
        version = "1.0""#;
    let config = config_from_toml_with_env(
        toml,
        &[("DEMO_VERSION", "2.0")],
    )
    .unwrap();
    let val: f64 = config.get("demo.version").unwrap();
    assert!((val - 2.0).abs() < 1e-10);
}

#[test]
fn a_config_that_says_nothing_is_production() {
    let config = Config::default();
    assert!(
        config.is_production(),
        "an unconfigured deployment should give the least away, not the most"
    );
    assert!(!config.app.debug);
}

#[test]
fn the_file_decides_the_environment_when_nothing_overrides_it() {
    // This one edits the process environment too, so it has to queue up
    // behind the others. Without the guard it pulled TOXI_ENV out from
    // under whatever expansion test happened to be running.
    let _guard = EnvGuard::acquire();
    let dir = std::env::temp_dir().join(format!("toxi-cfg-env-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("env.toml");
    std::fs::write(&path, "[app]\nenvironment = \"production\"\n").unwrap();

    // Both of these are read by load_from, so neither may be left set.
    std::env::remove_var("TOXI_ENV");
    std::env::remove_var("ENVIRONMENT");
    std::env::set_var("TOXI_SKIP_DOTENV", "1");

    let config = Config::load_from(&path).unwrap();
    assert_eq!(config.app.environment, "production");
    assert!(config.is_production(), "the file said so");

    std::fs::write(&path, "[app]\nenvironment = \"development\"\n").unwrap();
    let config = Config::load_from(&path).unwrap();
    assert!(config.is_development(), "the file said so");

    let _ = std::fs::remove_dir_all(&dir);
}
