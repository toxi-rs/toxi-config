# Accessors and errors

There are two ways to read a value. `get` and friends read by path through
the config. `var` and friends read an environment variable by name.

## Loading

| | |
|---|---|
| `Config::load()` | reads `toxi.toml` from the current directory |
| `Config::load_from(path)` | reads the file you name |
| `Config::default()` | the defaults, nothing read |
| `Config::load_without_export()` | like `load`, but sets only `[env]` in the process environment |
| `Config::load_from_without_export(path)` | the same for a file you name |
| `config.export_env()` | writes every setting into the process environment |

A missing file is not an error. See [resolution.md](resolution.md).

## `get`

```rust
use toxi_config::Config;

let config = Config::default();
let port: Option<u16> = config.get("server.port");
assert_eq!(port, Some(3000));
assert_eq!(config.get::<String>("cache.driver").as_deref(), Some("memory"));
assert_eq!(config.get::<String>("NOTHING_SETS_THIS"), None);
```

`get::<T>(key)` returns `Option<T>`. It looks in your own tables, then the
built-in sections, then the environment under that exact name. So
`get::<String>("GITHUB_CLIENT_ID")` works when the host exports it, and
`get::<u16>("PORT")` parses the number.

A value of the wrong type returns `None`: `get::<bool>("server.port")` is
`None`.

## `get_required`

```rust
use toxi_config::{Config, ConfigError};

let config = Config::default();
assert_eq!(config.get_required::<u16>("server.port").unwrap(), 3000);

let missing = config.get_required::<String>("nothing.here").unwrap_err();
assert!(matches!(missing, ConfigError::MissingKey(_)));
assert_eq!(missing.to_string(), "missing configuration key: nothing.here");

let wrong = config.get_required::<bool>("server.port").unwrap_err();
assert!(matches!(wrong, ConfigError::InvalidType(_)));
```

Like `get`, but returns `MissingKey` or `InvalidType`. `get_u16(key)` and
`get_bool(key)` are shortcuts for those two types.

## `has_key`

```rust
use toxi_config::Config;

let config = Config::default();
assert!(config.has_key("server.port"));
assert!(config.has_key("server"));
assert!(!config.has_key("nonexistent.key"));
```

Checks your own tables and the built-in sections. It does not check the
environment.

## `var`

```rust
use toxi_config::Config;

let mut config = Config::default();
config.env.insert("RETRIES".to_string(), "5".to_string());

assert_eq!(config.var("RETRIES").as_deref(), Some("5"));
assert_eq!(config.var_as::<u32>("RETRIES"), Some(5));
assert_eq!(config.var_as::<bool>("RETRIES"), None);
assert!(config.is_set("RETRIES"));
assert_eq!(config.var_or("LOG_LEVEL", "info"), "info");
```

`var(name)` returns `Option<String>`. It looks in the environment as it was
at load time (including `.env`, with every setting under its
`SECTION_KEY` name), then the `[env]`
table, then a dotted path if the name has a dot, so `var("server.host")`
works too. Empty values count as unset.

| | |
|---|---|
| `var_or(name, fallback)` | the value, or `fallback` |
| `var_as::<T>(name)` | parsed with `FromStr`; `None` if unset or unparsable |
| `is_set(name)` | whether `var` finds a value |

## Environment

```rust
use toxi_config::{Config, Environment};

let mut config = Config::default();
assert_eq!(config.environment(), Environment::Production);

config.app.environment = "development".to_string();
assert!(config.is_development());

config.app.environment = "test".to_string();
assert!(config.is_testing());

config.app.environment = "staging".to_string();
assert!(config.is_development());

assert_eq!(Environment::from_str("PROD"), Environment::Production);
assert_eq!(Environment::Production.as_str(), "production");
```

`environment()` returns `Development`, `Testing` or `Production`. Empty
means production. `production`/`prod` and `testing`/`test` are recognised
in any case; anything else is development.

## Fields

`Config` is a plain struct with public fields: `app`, `server`,
`database`, `cache`, `queue`, `security`, plus `env` for the `[env]` table
and `custom` for your own tables.

```rust
use toxi_config::Config;

let config = Config::default();
assert_eq!(config.server.host, "127.0.0.1");
assert_eq!(config.database.pool_size, 10);
assert_eq!(config.security.jwt_expiry, 900);
assert_eq!(config.queue.workers, 4);
```

`Config` implements `Serialize` and `Deserialize`.

## Errors

| Variant | When |
|---|---|
| `Io` | the file exists but cannot be read |
| `TomlDe` | the file is not valid TOML, or a value has the wrong type |
| `YamlDe` | reserved; not returned by this crate |
| `UnsetVariable { var, at }` | `$NAME` in the file with no value and no default |
| `InvalidEnvValue { name, value }` | an environment variable for a built-in field does not parse |
| `MissingKey` | `get_required` found nothing |
| `InvalidType` | `get_required` found the key at another type |
| `AmbiguousNamespace { prefix, candidates }` | two of your tables map to the same variable prefix |
| `EmptyPropertyKey { var_name, namespace }` | reserved; not returned by `load` |

`Io`, `TomlDe` and `YamlDe` convert with `?`.

```text
invalid value for environment variable `SERVER_PORT`: `eighty`
```
