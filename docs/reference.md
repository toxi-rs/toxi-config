# Every accessor, and every error

Two families. `get` and friends walk the configuration structure. `var` and
friends ask for a name. They overlap at the edges, and the edges are the
interesting part.

## Loading

| | |
|---|---|
| `Config::load()` | reads `toxi.toml` from the current directory |
| `Config::load_from(path)` | reads the file you name |
| `Config::default()` | the defaults, with nothing read and nothing captured |

A file that is not there is not an error: both loaders fall back to
`Config::default()` and then layer the environment over it.
[resolution.md](resolution.md) has the whole sequence.

## `get`

```rust
use toxi_config::Config;

let config = Config::default();
let port: Option<u16> = config.get("server.port");
assert_eq!(port, Some(3000));
```

`get::<T>(key)` returns `Option<T>` and looks in three places, in order,
stopping at the first that both resolves and deserializes into `T`:

1. **The custom tables.** The key is split on dots, the first segment is
   looked up in `custom`, and the rest walks down from there.
2. **The whole configuration, serialized.** Known sections and custom
   tables both, so `server.port`, `database.url` and
   `stripe.webhook.tolerance` all resolve here.
3. **The captured environment, under that exact key.** This is for a plain
   name the structure does not carry: `get::<String>("GITHUB_CLIENT_ID")`
   on a host that exports it.

The structure is consulted first, so a variable that happens to be called
`server.port` does not move anything.

The environment fallback tries the value as text first, and then as
whatever TOML makes of it. `get::<String>("PORT")` on `PORT=3000` gives
`"3000"`; `get::<u16>("PORT")` gives `3000`. A string that happens to look
like a number still reads as a string when a string is what you asked for.
An empty value is treated as unset and gives `None`.

```rust
use toxi_config::Config;

// The structure carries this one.
let config = Config::default();
assert_eq!(config.get::<String>("cache.driver").as_deref(), Some("memory"));

// Nothing carries this one, and nothing exports it either.
assert_eq!(config.get::<String>("NOTHING_SETS_THIS"), None);
```

A type that does not match is a miss, not an error: `get::<bool>("server.port")`
is `None`.

## `get_required`

```rust
use toxi_config::Config;

let config = Config::default();
let port = config.get_required::<u16>("server.port").unwrap();
assert_eq!(port, 3000);
```

The same lookup, with the `None` turned into an error that says which of
the two things went wrong. It asks `has_key`: a key that exists gives
`ConfigError::InvalidType`, one that does not gives
`ConfigError::MissingKey`.

```rust
use toxi_config::{Config, ConfigError};

let config = Config::default();

let missing = config.get_required::<String>("nothing.here").unwrap_err();
assert!(matches!(missing, ConfigError::MissingKey(_)));
assert_eq!(missing.to_string(), "missing configuration key: nothing.here");

let wrong = config.get_required::<bool>("server.port").unwrap_err();
assert!(matches!(wrong, ConfigError::InvalidType(_)));
```

`get_u16(key)` and `get_bool(key)` are `get_required` at those two types.

## `has_key`

```rust
use toxi_config::Config;

let config = Config::default();
assert!(config.has_key("server.port"));
assert!(!config.has_key("nonexistent.key"));
```

Custom tables, then the structure. It does **not** look at the environment,
so a name that `get` would answer from the environment is still `false`
here. That asymmetry is what lets `get_required` tell a missing key from a
mistyped one.

It is also true for a table rather than a leaf: `has_key("server")` is
`true`.

## `var`

```rust
use toxi_config::Config;

let config = Config::default();
assert_eq!(config.var("NOTHING_SETS_THIS"), None);
assert_eq!(config.var_or("LOG_LEVEL", "info"), "info");
```

`var(name)` returns `Option<String>` and looks in three places:

1. **The captured environment**, which is the real environment plus `.env`
   plus everything the load injected, as it stood at load time.
2. **The `[env]` table**, for a value that was not injected because
   something non-empty was already there.
3. **A dotted path**, but only if the name contains a dot. `var("server.host")`
   gives `"127.0.0.1"`; `var("SERVER_HOST")` gives the same thing by a
   different route, because the load injected it.

An empty value counts as unset at every stage.

| | |
|---|---|
| `var_or(name, fallback)` | `String`, with `fallback.into()` when nothing sets it |
| `var_as::<T>(name)` | `Option<T>` through `FromStr` |
| `is_set(name)` | `var(name).is_some()` |

`var_as` folds "nothing set it" and "what was set does not parse" into the
same `None`. That is usually what a caller holding a default wants. Use
`var` and parse it yourself to tell the two apart.

```rust
use toxi_config::Config;

let mut config = Config::default();
config.env.insert("RETRIES".to_string(), "5".to_string());

// The `[env]` table is the second place var looks.
assert_eq!(config.var("RETRIES").as_deref(), Some("5"));
assert_eq!(config.var_as::<u32>("RETRIES"), Some(5));
assert_eq!(config.var_as::<bool>("RETRIES"), None);
assert!(config.is_set("RETRIES"));
```

## Which environment

| | |
|---|---|
| `environment()` | `Environment::Development`, `Testing` or `Production` |
| `is_production()` | `environment() == Production` |
| `is_development()` | `environment() == Development` |
| `is_testing()` | `environment() == Testing` |

`environment()` reads `app.environment`, which `load` has already settled
from `TOXI_ENV`, then `ENVIRONMENT`, then the file, then production. An
empty string is production: nothing said is production, and development is
something you ask for.

```rust
use toxi_config::{Config, Environment};

let mut config = Config::default();
assert_eq!(config.environment(), Environment::Production);

config.app.environment = "development".to_string();
assert!(config.is_development());

config.app.environment = "test".to_string();
assert!(config.is_testing());

// Anything unrecognised is development.
config.app.environment = "staging".to_string();
assert!(config.is_development());
```

## The fields

`Config` is a plain struct and every section is public, so reading
`config.server.port` directly is fine and is what `toxi-core` does. The
sections are `app`, `server`, `database`, `cache`, `queue` and `security`,
plus `env: HashMap<String, String>` for the `[env]` table and
`custom: HashMap<String, toml::Value>` for everything else.

```rust
use toxi_config::Config;

let config = Config::default();
assert_eq!(config.server.host, "127.0.0.1");
assert_eq!(config.database.pool_size, 10);
assert_eq!(config.security.jwt_expiry, 900);
assert_eq!(config.queue.workers, 4);
```

`Config` is `Serialize` and `Deserialize`, so a loaded one can be written
back out. The captured environment is skipped on the way in and out: it is
not part of the file format.

## Errors

```rust
use toxi_config::ConfigError;

let err = ConfigError::MissingKey("server.port".to_string());
assert_eq!(err.to_string(), "missing configuration key: server.port");
```

| Variant | When |
|---|---|
| `Io(std::io::Error)` | the file exists but could not be read |
| `TomlDe(toml::de::Error)` | the file is not valid TOML, or a value is the wrong type for its field |
| `YamlDe(serde_yaml::Error)` | carried, but nothing in this crate parses YAML |
| `UnsetVariable { var, at }` | `$NAME` in the file, nothing sets it, no default |
| `InvalidEnvValue { name, value }` | an environment variable the typed sections read that will not parse as the field's type |
| `MissingKey(String)` | `get_required` for a key nothing carries |
| `InvalidType(String)` | `get_required` for a key that exists at another type |
| `AmbiguousNamespace { prefix, candidates }` | two custom tables deriving the same environment prefix |
| `EmptyPropertyKey { var_name, namespace }` | carried, but the load skips a table level variable rather than refusing it |

`Io`, `TomlDe` and `YamlDe` are `#[from]`, so `?` works on them.

The two you will actually see:

```text
`database.url` wants $DATABASE_URL, and nothing sets it. Export it, put it
in .env, or give it a default with ${DATABASE_URL:-value}.

invalid value for environment variable `SERVER_PORT`: `eighty`
```
