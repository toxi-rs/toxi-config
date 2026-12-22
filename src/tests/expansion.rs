//! `$VAR` in the file, resolved through the real load path.

use super::*;

/// Writes a config file somewhere nothing else will trip over it.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn with(contents: &str, tag: &str) -> Self {
        let path = env::temp_dir().join(format!(
            "toxi-expand-{tag}-{}.toml",
            std::process::id()
        ));
        std::fs::write(&path, contents).expect("write scratch config");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn the_platform_holds_the_value_and_the_file_names_it() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::set_var("DASHBOARD_DB", "postgres://app@db.internal/main");
    env::set_var("DASHBOARD_NAME", "toxi-site");

    let file = Scratch::with(
        r#"
[app]
name = "$DASHBOARD_NAME"

[database]
url = "${DASHBOARD_DB}"
"#,
        "ok",
    );

    let config = Config::load_from(&file.0).expect("load");

    assert_eq!(config.app.name, "toxi-site");
    assert_eq!(config.database.url, "postgres://app@db.internal/main");
}

#[test]
fn a_default_carries_a_developer_who_set_nothing() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::remove_var("NOT_SET_ANYWHERE");

    let file = Scratch::with(
        r#"
[app]
name = "${NOT_SET_ANYWHERE:-local-dev}"
"#,
        "default",
    );

    let config = Config::load_from(&file.0).expect("load");
    assert_eq!(config.app.name, "local-dev");
}

/// A missing secret stops the load. A half-expanded connection string
/// fails later, somewhere that says nothing about the cause.
#[test]
fn a_missing_value_stops_the_load_and_says_which_one() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::remove_var("GITHUB_CLIENT_SECRET_FOR_TEST");

    let file = Scratch::with(
        r#"
[github]
client_secret = "$GITHUB_CLIENT_SECRET_FOR_TEST"
"#,
        "missing",
    );

    let err = Config::load_from(&file.0).expect_err("should refuse to load");
    let message = err.to_string();
    assert!(message.contains("GITHUB_CLIENT_SECRET_FOR_TEST"), "{message}");
    assert!(message.contains("github.client_secret"), "{message}");
}

#[test]
fn a_custom_table_is_expanded_too() {
    let _guard = EnvGuard::acquire();
    env::set_var("TOXI_SKIP_DOTENV", "1");
    env::set_var("DASHBOARD_CLIENT_ID", "Iv1.deadbeef");

    let file = Scratch::with(
        r#"
[github]
client_id = "$DASHBOARD_CLIENT_ID"
"#,
        "custom",
    );

    let config = Config::load_from(&file.0).expect("load");
    assert_eq!(
        config.get::<String>("github.client_id"),
        Some("Iv1.deadbeef".to_string())
    );
}
