use super::*;

/// Env is process-wide, so these take one lock rather than racing.
static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Set(&'static str);

impl Drop for Set {
    fn drop(&mut self) {
        unsafe { std::env::remove_var(self.0) }
    }
}

fn set(name: &'static str, value: &str) -> Set {
    unsafe { std::env::set_var(name, value) }
    Set(name)
}

fn expand_str(raw: &str) -> Result<String, ConfigError> {
    let mut value = toml::Value::String(raw.to_string());
    expand(&mut value, "test.key")?;
    Ok(value.as_str().unwrap().to_string())
}

#[test]
fn a_bare_name_takes_the_value() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let _v = set("TOXI_EXPAND_A", "postgres://db/app");
    assert_eq!(expand_str("$TOXI_EXPAND_A").unwrap(), "postgres://db/app");
}

#[test]
fn a_braced_name_can_sit_against_other_text() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let _v = set("TOXI_EXPAND_B", "https://rust-toxi.dev");
    assert_eq!(
        expand_str("${TOXI_EXPAND_B}/auth/callback").unwrap(),
        "https://rust-toxi.dev/auth/callback"
    );
}

#[test]
fn a_default_covers_an_unset_name() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(
        expand_str("${TOXI_EXPAND_UNSET:-http://localhost:3000}").unwrap(),
        "http://localhost:3000"
    );
}

/// An exported but empty variable is not a value. A host that offers a
/// blank box for every setting would otherwise defeat the default.
#[test]
fn an_empty_value_falls_through_to_the_default() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let _v = set("TOXI_EXPAND_C", "");
    assert_eq!(expand_str("${TOXI_EXPAND_C:-fallback}").unwrap(), "fallback");
}

#[test]
fn an_unset_name_with_no_default_names_itself_and_the_key() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let err = expand_str("$TOXI_EXPAND_MISSING").unwrap_err();
    let message = err.to_string();
    assert!(message.contains("TOXI_EXPAND_MISSING"), "{message}");
    assert!(message.contains("test.key"), "{message}");
}

#[test]
fn a_doubled_dollar_is_a_literal_one() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(expand_str("$$HOME").unwrap(), "$HOME");
}

/// A password is allowed to hold a dollar.
#[test]
fn a_dollar_that_names_nothing_is_left_alone() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(expand_str("p@ss$%w0rd").unwrap(), "p@ss$%w0rd");
    assert_eq!(expand_str("costs $5").unwrap(), "costs $5");
    assert_eq!(expand_str("trailing $").unwrap(), "trailing $");
}

#[test]
fn a_value_with_no_dollar_is_untouched() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(expand_str("plain value").unwrap(), "plain value");
}

#[test]
fn it_reaches_nested_tables_and_arrays() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let _v = set("TOXI_EXPAND_D", "live");
    let mut doc: toml::Value = toml::from_str(
        r#"
        [app]
        name = "$TOXI_EXPAND_D"
        tags = ["$TOXI_EXPAND_D", "static"]

        [app.nested]
        deep = "${TOXI_EXPAND_D}-deep"
        "#,
    )
    .unwrap();
    expand(&mut doc, "").unwrap();

    assert_eq!(doc["app"]["name"].as_str(), Some("live"));
    assert_eq!(doc["app"]["tags"][0].as_str(), Some("live"));
    assert_eq!(doc["app"]["tags"][1].as_str(), Some("static"));
    assert_eq!(doc["app"]["nested"]["deep"].as_str(), Some("live-deep"));
}

#[test]
fn the_error_points_at_the_key_that_wanted_it() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let mut doc: toml::Value = toml::from_str(
        r#"
        [database]
        url = "$TOXI_EXPAND_NOT_THERE"
        "#,
    )
    .unwrap();
    let message = expand(&mut doc, "").unwrap_err().to_string();
    assert!(message.contains("database.url"), "{message}");
}

#[test]
fn two_references_in_one_value_both_resolve() {
    let _g = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let _u = set("TOXI_EXPAND_USER", "app");
    let _h = set("TOXI_EXPAND_HOST", "db.internal");
    assert_eq!(
        expand_str("postgres://${TOXI_EXPAND_USER}@${TOXI_EXPAND_HOST}/main").unwrap(),
        "postgres://app@db.internal/main"
    );
}
