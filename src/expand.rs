//! `$VAR` inside `toxi.toml`, so the file says which setting it needs and
//! the platform holds the value.
//!
//! A host that only offers a dashboard has nowhere to put a `.env`, and a
//! secret does not belong in a committed file anyway. Naming the variable
//! keeps the shape of the configuration in the repository and the value
//! wherever it was set:
//!
//! ```toml
//! [database]
//! url = "$DATABASE_URL"
//!
//! [github]
//! client_id = "${GITHUB_CLIENT_ID}"
//! callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"
//! ```
//!
//! `$$` is a literal `$`, and a `$` that is not followed by a name or a
//! brace is left alone, so `p@ss$%word` survives. A name with no value and
//! no default stops the load and says which key wanted it, because a
//! half-expanded connection string fails further away from the cause.

use crate::error::ConfigError;

/// Expand every string in a parsed document, in place, recording the path
/// of each value that was a reference and nothing else. Those are the ones
/// [`coerce`] may retype.
pub(crate) fn expand_tracking(
    value: &mut toml::Value,
    at: &str,
    whole: &mut Vec<String>,
) -> Result<(), ConfigError> {
    match value {
        toml::Value::String(s) => {
            let was_whole = is_whole_reference(s);
            if let Some(expanded) = substitute(s, at)? {
                *s = expanded;
                if was_whole {
                    whole.push(at.to_string());
                }
            }
        }
        toml::Value::Table(table) => {
            for (key, nested) in table.iter_mut() {
                let path = if at.is_empty() {
                    key.clone()
                } else {
                    format!("{at}.{key}")
                };
                expand_tracking(nested, &path, whole)?;
            }
        }
        toml::Value::Array(items) => {
            for (i, item) in items.iter_mut().enumerate() {
                expand_tracking(item, &format!("{at}[{i}]"), whole)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// `None` when there was nothing to expand, so an untouched value keeps its
/// own allocation.
fn substitute(raw: &str, at: &str) -> Result<Option<String>, ConfigError> {
    if !raw.contains('$') {
        return Ok(None);
    }

    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;

    while let Some(i) = rest.find('$') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];

        if let Some(after) = rest.strip_prefix('$') {
            out.push('$');
            rest = after;
            continue;
        }

        let (name, default, consumed) = match parse_reference(rest) {
            Some(parsed) => parsed,
            None => {
                // Not a reference. A password is allowed to hold a dollar.
                out.push('$');
                continue;
            }
        };

        match std::env::var(&name) {
            Ok(value) if !value.is_empty() => out.push_str(&value),
            _ => match default {
                Some(fallback) => out.push_str(&fallback),
                None => {
                    return Err(ConfigError::UnsetVariable {
                        var: name,
                        at: at.to_string(),
                    })
                }
            },
        }
        rest = &rest[consumed..];
    }

    out.push_str(rest);
    Ok(Some(out))
}

/// The name, its `:-` default if it has one, and how much of `rest` the
/// reference took.
fn parse_reference(rest: &str) -> Option<(String, Option<String>, usize)> {
    if let Some(body) = rest.strip_prefix('{') {
        let end = body.find('}')?;
        let inner = &body[..end];
        let consumed = end + 2;
        return match inner.split_once(":-") {
            Some((name, fallback)) => {
                is_name(name).then(|| (name.to_string(), Some(fallback.to_string()), consumed))
            }
            None => is_name(inner).then(|| (inner.to_string(), None, consumed)),
        };
    }

    let end = rest
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(rest.len());
    let name = &rest[..end];
    is_name(name).then(|| (name.to_string(), None, end))
}

fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Whether the value is one reference and nothing else, so retyping it
/// cannot change the meaning of any surrounding text.
fn is_whole_reference(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix('$') else {
        return false;
    };
    if rest.starts_with('$') {
        return false;
    }
    match parse_reference(rest) {
        Some((_, _, consumed)) => consumed == rest.len(),
        None => false,
    }
}

/// Retype the recorded values from text to whatever TOML makes of them.
///
/// `port = "$PORT"` reads as a string, and `[server] port` is a `u16`, so
/// the typed section refuses it. This runs only after a strict parse has
/// already failed, so a value that merely looks numeric and is wanted as
/// text is never touched.
pub(crate) fn coerce(value: &mut toml::Value, at: &str, whole: &[String]) {
    match value {
        toml::Value::String(s) => {
            if !whole.iter().any(|p| p == at) {
                return;
            }
            if let Some(retyped) = as_scalar(s) {
                *value = retyped;
            }
        }
        toml::Value::Table(table) => {
            for (key, nested) in table.iter_mut() {
                let path = if at.is_empty() {
                    key.clone()
                } else {
                    format!("{at}.{key}")
                };
                coerce(nested, &path, whole);
            }
        }
        toml::Value::Array(items) => {
            for (i, item) in items.iter_mut().enumerate() {
                coerce(item, &format!("{at}[{i}]"), whole);
            }
        }
        _ => {}
    }
}

/// An integer, float or boolean, or nothing if it is none of those.
fn as_scalar(raw: &str) -> Option<toml::Value> {
    let parsed: toml::Value = toml::from_str(&format!("v = {raw}")).ok()?;
    match parsed.get("v")? {
        v @ (toml::Value::Integer(_) | toml::Value::Float(_) | toml::Value::Boolean(_)) => {
            Some(v.clone())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
