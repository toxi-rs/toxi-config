//! What `load` leaves in the process environment, and `[database] ssl`
//! written as an sslmode.

use super::*;
use crate::SslMode;

fn write_toml(body: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "toxi-config-{}-{}",
        std::process::id(),
        body.len()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("toxi.toml");
    std::fs::write(&path, body).unwrap();
    path
}

#[test]
fn load_still_exports_every_setting() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::remove_var("TOXI_EXPORT_ENV");
    env::remove_var("STRIPEW_KEY");
    let path = write_toml("[stripew]\nkey = \"pk0\"\n");

    let _ = Config::load_from(&path).unwrap();
    assert_eq!(env::var("STRIPEW_KEY").unwrap(), "pk0");
}

#[test]
fn load_without_export_keeps_sections_out_of_the_process_environment() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::remove_var("TOXI_EXPORT_ENV");
    for name in ["SERVER_PORT", "STRIPEX_KEY", "FROM_ENV_TABLE"] {
        env::remove_var(name);
    }
    let path = write_toml("[stripex]\nkey = \"pk\"\n\n[env]\nFROM_ENV_TABLE = \"yes\"\n");

    let config = Config::load_from_without_export(&path).unwrap();

    assert!(env::var("SERVER_PORT").is_err());
    assert!(env::var("STRIPEX_KEY").is_err());
    // the config still answers for them
    assert_eq!(config.var("STRIPEX_KEY").as_deref(), Some("pk"));
    assert_eq!(config.var("SERVER_PORT").as_deref(), Some("3000"));
    // [env] is the table for variables you do want set
    assert_eq!(env::var("FROM_ENV_TABLE").unwrap(), "yes");
}

#[test]
fn export_env_writes_every_setting() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::remove_var("TOXI_EXPORT_ENV");
    env::remove_var("STRIPEY_KEY");
    let path = write_toml("[stripey]\nkey = \"pk2\"\n");

    let config = Config::load_from_without_export(&path).unwrap();
    assert!(env::var("STRIPEY_KEY").is_err());
    config.export_env();
    assert_eq!(env::var("STRIPEY_KEY").unwrap(), "pk2");
}

#[test]
fn export_env_0_turns_the_export_off() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::set_var("TOXI_EXPORT_ENV", "0");
    env::remove_var("STRIPEZ_KEY");
    let path = write_toml("[stripez]\nkey = \"pk3\"\n");

    let config = Config::load_from(&path).unwrap();
    assert!(env::var("STRIPEZ_KEY").is_err());
    assert_eq!(config.var("STRIPEZ_KEY").as_deref(), Some("pk3"));
}

#[test]
fn ssl_accepts_sslmode_strings() {
    let _guard = EnvGuard::acquire();
    env::remove_var("DATABASE_SSL");
    for (raw, mode, on) in [
        ("\"disable\"", SslMode::Disable, false),
        ("\"prefer\"", SslMode::Prefer, false),
        ("\"require\"", SslMode::Require, true),
        ("\"verify-ca\"", SslMode::VerifyCa, true),
        ("\"verify-full\"", SslMode::VerifyFull, true),
        ("true", SslMode::Require, true),
        ("false", SslMode::Disable, false),
    ] {
        let config = crate::load::parse_expanded(&format!("[database]\nssl = {raw}\n")).unwrap();
        assert_eq!(config.database.ssl, on, "{raw}");
        assert_eq!(config.database_ssl_mode(), mode, "{raw}");
    }
}

#[test]
fn ssl_mode_from_the_environment() {
    let config = config_from_toml_with_env("", &[("DATABASE_SSL", "verify-full")]).unwrap();
    assert!(config.database.ssl);
    assert_eq!(config.database_ssl_mode(), SslMode::VerifyFull);
    assert_eq!(config.database_ssl_mode().as_str(), "verify-full");
}

#[test]
fn an_unknown_sslmode_is_an_error() {
    assert!(crate::load::parse_expanded("[database]\nssl = \"sometimes\"\n").is_err());
}
