//! `$VAR` in the file, resolved through the real load path.

use super::*;

/// A guard plus a clean slate. `inject_env_vars` writes a loaded config
/// into the process environment, so a typed name left behind by an earlier
/// test outranks the file these tests are about.
fn isolated() -> EnvGuard {
    let guard = EnvGuard::acquire();
    for name in super::TYPED_ENV_NAMES {
        env::remove_var(name);
    }
    env::set_var("TOXI_SKIP_DOTENV", "1");
    guard
}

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
    let _guard = isolated();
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
    let _guard = isolated();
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
    let _guard = isolated();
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
    let _guard = isolated();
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

/// PORT is the first value a platform hands you, and `[server] port` is a
/// `u16`, so a reference has to arrive as one.
#[test]
fn a_reference_can_fill_a_numeric_setting() {
    let _guard = isolated();
    env::set_var("TOXI_EXPAND_PORT", "8123");

    let file = Scratch::with("[server]\nport = \"$TOXI_EXPAND_PORT\"\n", "num");
    let config = Config::load_from(&file.0).expect("a numeric setting takes a reference");
    assert_eq!(config.server.port, 8123);
}

#[test]
fn a_default_can_fill_a_numeric_setting() {
    let _guard = isolated();
    env::remove_var("TOXI_EXPAND_NO_PORT");

    let file = Scratch::with("[server]\nport = \"${TOXI_EXPAND_NO_PORT:-8080}\"\n", "numdef");
    let config = Config::load_from(&file.0).expect("a default fills a numeric setting");
    assert_eq!(config.server.port, 8080);
}

#[test]
fn a_boolean_setting_takes_one_too() {
    let _guard = isolated();
    env::set_var("TOXI_EXPAND_DEBUG", "true");

    let file = Scratch::with("[app]\ndebug = \"$TOXI_EXPAND_DEBUG\"\n", "bool");
    let config = Config::load_from(&file.0).expect("load");
    assert!(config.app.debug);
}

/// A value that only looks numeric must stay the string it is.
#[test]
fn a_string_setting_keeps_a_numeric_looking_value() {
    let _guard = isolated();
    env::set_var("TOXI_EXPAND_NAME", "12345");

    let file = Scratch::with("[app]\nname = \"$TOXI_EXPAND_NAME\"\n", "numstr");
    let config = Config::load_from(&file.0).expect("load");
    assert_eq!(config.app.name, "12345");
}

/// Retyping applies to the reference alone, not to a reference with text
/// around it.
#[test]
fn a_reference_inside_other_text_stays_text() {
    let _guard = isolated();
    env::set_var("TOXI_EXPAND_HOST_N", "2");

    let file = Scratch::with("[app]\nname = \"node-$TOXI_EXPAND_HOST_N\"\n", "mixed");
    let config = Config::load_from(&file.0).expect("load");
    assert_eq!(config.app.name, "node-2");
}

/// Retyping is per value. A numeric setting and a text setting that both
/// hold a lone reference must each get the type their field wants, even
/// when the text one happens to resolve to a number.
#[test]
fn one_value_needing_a_number_does_not_retype_the_others() {
    let _guard = isolated();
    env::set_var("TOXI_EXPAND_P", "8123");
    env::set_var("TOXI_EXPAND_V", "4");

    let file = Scratch::with(
        "[server]\nport = \"$TOXI_EXPAND_P\"\n\n[app]\nversion = \"$TOXI_EXPAND_V\"\n",
        "mixedtypes",
    );

    let config = Config::load_from(&file.0).expect("each field gets the type it wants");
    assert_eq!(config.server.port, 8123);
    assert_eq!(config.app.version, "4");
}
