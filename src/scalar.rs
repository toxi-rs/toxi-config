//! Reading a number or a boolean that may arrive as text.
//!
//! A value from the environment is always a string, and `toxi.toml` can
//! name one with `$VAR`, so `port = "$PORT"` has to reach a `u16`. Each
//! field decides for itself rather than the loader guessing which values
//! to retype.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::de::{self, Deserializer, Visitor};
use serde::Deserialize;

/// Deserialize `T` from its own representation or from a string holding
/// one. An empty string is the same as absent, so a host that exports a
/// blank value gets the default rather than an error.
pub(crate) fn flexible<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + FromStr + Default,
    <T as FromStr>::Err: fmt::Display,
{
    deserializer.deserialize_any(Flexible(PhantomData))
}

struct Flexible<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for Flexible<T>
where
    T: Deserialize<'de> + FromStr + Default,
    <T as FromStr>::Err: fmt::Display,
{
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a value, or a string holding one")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<T, E> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Ok(T::default());
        }
        trimmed.parse().map_err(de::Error::custom)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<T, E> {
        T::deserialize(de::value::U64Deserializer::new(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<T, E> {
        T::deserialize(de::value::I64Deserializer::new(value))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<T, E> {
        T::deserialize(de::value::F64Deserializer::new(value))
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<T, E> {
        T::deserialize(de::value::BoolDeserializer::new(value))
    }
}
