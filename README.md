# toxi-config

Reads `toxi.toml`, `.env` and the OS environment into one typed `Config`.
Nothing else in Toxi reads configuration; everything goes through this.

```toml
[dependencies]
toxi-config = "4"
```

```rust
use toxi_config::Config;

let config = Config::load().unwrap_or_default();
let port: u16 = config.get("server.port").unwrap_or(3000);

// A plain name is an environment variable, whether it came from the host,
// `.env` or the `[env]` table.
let client_id = config.var("GITHUB_CLIENT_ID");
```

Known sections are `[app]`, `[server]`, `[database]`, `[cache]`, `[queue]`
and `[security]`, each a typed struct on `Config`. Anything else lands in
`custom` and is reachable by dotted key.

A value can name an environment variable instead of holding one, which is
how a platform that only offers a dashboard keeps its secrets out of the
repository:

```toml
[database]
url = "$DATABASE_URL"

[github]
client_id = "${GITHUB_CLIENT_ID}"
callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"
```

A reference works on a typed setting as well as a text one, so the value a
platform is most likely to hand you fits where it belongs:

```toml
[server]
port = "$PORT"
workers = "${WEB_CONCURRENCY:-4}"

[database]
pool_size = "${DB_POOL:-20}"
```

Those fields read a number or a boolean written as text, from a variable,
a `.env` entry or the file, so a value that is meant to be text is never
turned into a number behind your back. A blank value counts as absent and
takes the default.

`${NAME:-default}` covers a developer who set nothing. A name with no value
and no default stops the load and says which key wanted it, rather than
leaving a half-built connection string to fail somewhere else. `$$` is a
literal dollar, and a dollar that is not followed by a name is left alone,
so a password may hold one.

Highest priority wins, in this order: real environment variables, `.env`
entries, the flat `[env]` table, the known sections, then custom namespaced
tables. A namespaced table derives its variable names, so `url` under
`[database]` is `DATABASE_URL` and `api_key` under `[my_service]` is
`MY_SERVICE_API_KEY`. No variable name is forced on you; the two the crate
reads for itself are `TOXI_ENV` and `TOXI_SKIP_DOTENV`.

It does not watch files. Config is read once at load; call `Config::load`
again if you want it re-read.

## The rest of it

- **[docs/resolution.md](docs/resolution.md)**: what `load` does, step by
  step. Every section and every field with its default, every environment
  variable name the typed sections read, how custom namespaced tables are
  discovered, and where the priority order is not quite the one sentence
  above.
- **[docs/reference.md](docs/reference.md)**: every accessor, what each one
  looks at and in what order, and every error with what provokes it.

## Reading values

There are two families, and they look in different places.

```rust
use toxi_config::Config;

let config = Config::default();

// By path through the structure, typed. Falls back to the environment
// for a plain name the structure does not carry.
let port: Option<u16> = config.get("server.port");
let host = config.get_required::<String>("server.host").unwrap();
assert_eq!(port, Some(3000));
assert_eq!(host, "127.0.0.1");

// By name, as text. The environment first, then the `[env]` table, then
// a dotted path.
assert_eq!(config.var("NOTHING_SETS_THIS"), None);
assert_eq!(config.var_or("LOG_LEVEL", "info"), "info");
let workers: Option<usize> = config.var_as("WEB_CONCURRENCY");
assert_eq!(workers, None);
assert!(!config.is_set("SENTRY_DSN"));
```

| | Looks at |
|---|---|
| `get::<T>(path)` | custom tables, then the typed structure, then the environment by that exact name |
| `get_required::<T>(path)` | the same, and distinguishes a missing key from one of the wrong type |
| `has_key(path)` | custom tables, then the typed structure. Not the environment |
| `get_u16` / `get_bool` | `get_required` at that type |
| `var(name)` | the environment, then `[env]`, then a dotted path if the name has a dot |
| `var_or` / `var_as` / `is_set` | `var`, with a fallback, parsed, or as a yes/no |

An empty value counts as unset throughout. A host that exports `FOO=` means
"no value", not "the empty string", and a dashboard that shows a blank box
for every setting would otherwise defeat every default.

## Which environment is this

```rust
use toxi_config::{Config, Environment};

let config = Config::default();

// Nothing said is production. Development is something you ask for.
assert_eq!(config.environment(), Environment::Production);
assert!(config.is_production());
assert!(!config.is_development());
assert!(!config.is_testing());
```

`Config::load` settles it from `TOXI_ENV`, falling back to `ENVIRONMENT`,
falling back to `[app] environment` in the file, falling back to
production. An unset `TOXI_ENV` is production, which is the answer
`toxi-core` gives too, so the two halves of the framework agree about the
one setting that decides how much an error tells a stranger.

`Environment::from_str` takes `production` or `prod`, `testing` or `test`,
case insensitively; anything else, `staging` included, is
`Development`.

```rust
use toxi_config::Environment;

assert_eq!(Environment::from_str("PROD"), Environment::Production);
assert_eq!(Environment::from_str("test"), Environment::Testing);
assert_eq!(Environment::from_str("staging"), Environment::Development);
assert_eq!(Environment::Production.as_str(), "production");
```

## Custom tables

Any root table that is not one of the six known ones lands in `custom` and
keeps its shape:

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

The same values are injected into the process environment as
`STRIPE_PUBLISHABLE_KEY` and `STRIPE_WEBHOOK_TOLERANCE`, so a library that
insists on reading `std::env` finds them, and `config.var("STRIPE_PUBLISHABLE_KEY")`
answers as well.

Two tables that would derive the same prefix stop the load with
`AmbiguousNamespace` naming both: `[demo_service]` and `[demo.service]`
both want `DEMO_SERVICE_`.

## Errors

`Config::load` returns `ConfigError`. The two worth knowing:

```text
`database.url` wants $DATABASE_URL, and nothing sets it. Export it, put it
in .env, or give it a default with ${DATABASE_URL:-value}.

Ambiguous namespace prefix 'DEMO_SERVICE_' matches multiple config paths:
["demo.service", "demo_service"]. Rename one of the conflicting tables or
properties in toxi.toml.
```

[docs/reference.md](docs/reference.md) has the rest.

[Docs](https://rust-toxi.dev/docs/toxi-config) ·
[Repo](https://github.com/toxi-rs/toxi-config) ·
[Changelog](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)
