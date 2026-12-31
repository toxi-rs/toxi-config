# toxi-config

Typed configuration for Toxi apps. It reads `toxi.toml`, `.env` and the
environment into one `Config`, so your app has a single place to ask for
settings.

## Install

```toml
[dependencies]
toxi-config = "4"
```

No feature flags.

## Quick start

`toxi.toml` in your project root:

```toml
[app]
name = "shop"

[server]
port = "${PORT:-3000}"

[database]
url = "$DATABASE_URL"

[stripe]
publishable_key = "pk_test_123"
```

```rust
use toxi_config::Config;

let config = Config::load().unwrap_or_default();

let port = config.server.port;
let db_url = &config.database.url;
let stripe_key: Option<String> = config.get("stripe.publishable_key");
let log_level = config.var_or("LOG_LEVEL", "info");
# let _ = (port, db_url, stripe_key, log_level);
```

`Config::load` reads `toxi.toml` from the current directory. Use
`Config::load_from(path)` for another file. A missing file is fine: you get
the defaults with the environment applied.

## Read a value by path

`get` walks the config by dotted path and returns `Option<T>`. A plain name
the file does not carry is looked up in the environment.

```rust
use toxi_config::Config;

let config = Config::default();

let port: Option<u16> = config.get("server.port");
assert_eq!(port, Some(3000));

let host = config.get_required::<String>("server.host").unwrap();
assert_eq!(host, "127.0.0.1");

assert!(config.has_key("server.port"));
```

`get_required` returns an error that says whether the key is missing or
has the wrong type.

## Read an environment variable

`var` reads a variable by name, whether the host exported it, `.env` set it
or the `[env]` table in `toxi.toml` holds it.

```rust
use toxi_config::Config;

let config = Config::default();

assert_eq!(config.var("NOTHING_SETS_THIS"), None);
assert_eq!(config.var_or("LOG_LEVEL", "info"), "info");
let workers: Option<usize> = config.var_as("WEB_CONCURRENCY");
assert!(!config.is_set("SENTRY_DSN"));
# let _ = workers;
```

An empty value counts as unset everywhere.

## Keep secrets out of the file

A value can name an environment variable instead of holding one:

```toml
[database]
url = "$DATABASE_URL"
pool_size = "${DB_POOL:-20}"

[github]
client_id = "${GITHUB_CLIENT_ID}"
callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"
```

`${NAME:-default}` gives a fallback. A name with no value and no default
stops the load with an error naming the variable and the key. `$$` is a
literal dollar. This works for number and boolean settings too, such as
`port = "$PORT"`.

## Your own tables

Any table that is not a built-in section is kept as written and read by
path:

```toml
[stripe]
publishable_key = "pk_test_123"

[stripe.webhook]
tolerance = 300
```

```rust
# use toxi_config::Config;
# let config: Config = toml::from_str(r#"
# [stripe]
# publishable_key = "pk_test_123"
#
# [stripe.webhook]
# tolerance = 300
# "#).unwrap();
let key: String = config.get("stripe.publishable_key").unwrap();
let tolerance: u64 = config.get("stripe.webhook.tolerance").unwrap();
assert_eq!(key, "pk_test_123");
assert_eq!(tolerance, 300);
```

After `load`, these values are also exported as environment variables
(`STRIPE_PUBLISHABLE_KEY`, `STRIPE_WEBHOOK_TOLERANCE`), so libraries that
read `std::env` see them, and `config.var("STRIPE_PUBLISHABLE_KEY")` finds
them too.

To keep them out of the process environment, load with
`Config::load_without_export()` (or set `TOXI_EXPORT_ENV=0`). Only the
`[env]` table is set then; `config.var` and `config.get` still find
everything. In 5.0 this becomes what `load` does.

## Production or development

```rust
use toxi_config::{Config, Environment};

let config = Config::default();
assert_eq!(config.environment(), Environment::Production);
assert!(config.is_production());
```

Set `TOXI_ENV=development` (or `[app] environment = "development"`) for a
dev run. If nothing is set, the app runs as production.

## Priority

Highest wins: exported environment variables, then `.env`, then the
`[env]` table, then the built-in sections, then your own tables.

Config is read once. Call `Config::load` again to re-read it.

## More

- [docs/resolution.md](https://github.com/toxi-rs/toxi-config/blob/main/docs/resolution.md): every built-in section and
  default, and the environment variables each one reads.
- [docs/expansion.md](https://github.com/toxi-rs/toxi-config/blob/main/docs/expansion.md): `$VAR` references in detail.
- [docs/reference.md](https://github.com/toxi-rs/toxi-config/blob/main/docs/reference.md): every accessor and every error.

[Docs](https://rust-toxi.dev/docs/toxi-config) ·
[Repo](https://github.com/toxi-rs/toxi-config) ·
[Changelog](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)
