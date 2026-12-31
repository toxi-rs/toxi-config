# Sections, defaults and environment variables

`Config::load()` reads `toxi.toml` from the current directory.
`Config::load_from(path)` reads the file you name. If the file is missing
you get `Config::default()` with the environment applied.

## What `load` does

1. Loads `.env`, unless `TOXI_SKIP_DOTENV` is set.
   A variable that is already exported keeps its value.
2. Reads `toxi.toml` and resolves every `$VAR` reference. See
   [expansion.md](expansion.md).
3. Applies environment variables to the built-in sections and your own
   tables.
4. Exports every setting back into the process environment, without
   overwriting anything already set. With `load_without_export` or
   `TOXI_EXPORT_ENV=0`, only the `[env]` table is set.
5. Picks the environment: `TOXI_ENV`, then `ENVIRONMENT`, then
   `[app] environment`, then production.

The finished `Config` keeps a copy of the environment it was built from, so
it answers the same way wherever you pass it.

## Built-in sections

| Section | Field | Type | Default |
|---|---|---|---|
| `[app]` | `name` | `String` | `"toxi-app"` |
| | `version` | `String` | empty |
| | `environment` | `String` | empty, which means production |
| | `debug` | `bool` | `false` |
| `[server]` | `host` | `String` | `"127.0.0.1"` |
| | `port` | `u16` | `3000` |
| | `workers` | `usize` | the core count |
| `[database]` | `url` | `String` | empty |
| | `pool_size` | `u32` | `10` |
| | `ssl` | `bool`, or an sslmode string | `false` |
| `[cache]` | `driver` | `String` | `"memory"` |
| | `redis_url` | `String` | empty |
| | `default_ttl` | `u64` | `3600` |
| `[queue]` | `driver` | `String` | `"memory"` |
| | `redis_url` | `String` | empty |
| | `workers` | `usize` | `4` |
| `[security]` | `jwt_secret` | `String` | empty |
| | `jwt_expiry` | `u64` | `900` |
| | `cors_origins` | `Vec<String>` | empty |
| | `cors_methods` | `Vec<String>` | empty |
| | `cors_headers` | `Vec<String>` | empty |
| | `rate_limit` | `u32` | `0` |

`[database] ssl` takes `true`, `false` or a libpq sslmode: `disable`,
`prefer`, `require`, `verify-ca` or `verify-full`. `database.ssl` is `true`
when the mode requires TLS, and `database_ssl_mode()` gives the mode:

```rust
use toxi_config::{Config, SslMode};

let config: Config = toml::from_str("[database]\nssl = true\n").unwrap();
assert!(config.database.ssl);
assert_eq!(config.database_ssl_mode(), SslMode::Require);
assert_eq!(config.database_ssl_mode().as_str(), "require");
```

`DATABASE_SSL` takes the same values.

Every field is optional, so `[server] port = 8080` alone keeps the
defaults for the rest.

There is also `[env]`, a flat table of variable names and values, and
`custom`, which holds every other table.

## Environment variables for the built-in sections

Where two names are listed, the second wins if both are set.

| Field | Variables |
|---|---|
| `app.name` | `APP_NAME` |
| `app.version` | `APP_VERSION` |
| `app.debug` | `APP_DEBUG` |
| `server.host` | `SERVER_HOST` |
| `server.port` | `PORT`, then `SERVER_PORT` |
| `server.workers` | `WEB_CONCURRENCY`, then `SERVER_WORKERS` |
| `database.url` | `DATABASE_URL` |
| `database.pool_size` | `DATABASE_POOL_SIZE` |
| `database.ssl` | `DATABASE_SSL` |
| `cache.driver` | `CACHE_DRIVER` |
| `cache.redis_url` | `REDIS_URL`, then `CACHE_REDIS_URL` |
| `cache.default_ttl` | `CACHE_DEFAULT_TTL` |
| `queue.driver` | `QUEUE_DRIVER` |
| `queue.redis_url` | `QUEUE_REDIS_URL` |
| `queue.workers` | `QUEUE_WORKERS` |
| `security.jwt_secret` | `JWT_SECRET`, then `SECURITY_JWT_SECRET` |
| `security.jwt_expiry` | `SECURITY_JWT_EXPIRY` |
| `security.rate_limit` | `SECURITY_RATE_LIMIT` |
| `security.cors_origins` | `CORS_ORIGINS`, then `SECURITY_CORS_ORIGINS` |
| `security.cors_methods` | `SECURITY_CORS_METHODS` |
| `security.cors_headers` | `SECURITY_CORS_HEADERS` |

Bare `HOST` is not read, because many systems set it to the machine's
hostname.

Booleans accept `1`, `true`, `yes`, `on`, `0`, `false`, `no`, `off`, in any
case. A value that does not parse stops the load with
`ConfigError::InvalidEnvValue`. The `cors_*` lists are comma separated.

## Environment variables for your own tables

Each table gets a prefix from its path: `[stripe]` reads `STRIPE_*` and
`[stripe.webhook]` reads `STRIPE_WEBHOOK_*`. So `STRIPE_WEBHOOK_TOLERANCE`
sets `stripe.webhook.tolerance`. Values are turned into a boolean, integer
or float when they look like one, and stay text otherwise.

Only variables from `.env` change these tables. A variable exported by your
shell or host does not change what `get("stripe.publishable_key")` returns,
though `var("STRIPE_PUBLISHABLE_KEY")` does see it:

```text
toxi.toml:  [github] client_id = "from-file"

exported GITHUB_CLIENT_ID=from-os
  get("github.client_id") -> "from-file"
  var("GITHUB_CLIENT_ID") -> "from-os"

.env with GITHUB_CLIENT_ID=from-dotenv
  get("github.client_id") -> "from-dotenv"
  var("GITHUB_CLIENT_ID") -> "from-dotenv"
```

To take a host variable into a table, reference it in the file:
`client_id = "$GITHUB_CLIENT_ID"`.

Two tables with the same prefix, such as `[demo_service]` and
`[demo.service]`, stop the load with `ConfigError::AmbiguousNamespace`.

## Exporting settings to the environment

`load` and `load_from` write every setting into the process environment
as `SECTION_KEY` (`[stripe] key` becomes `STRIPE_KEY`), without
overwriting a variable that is already set, so libraries that read
`std::env` see your file's values.

To keep settings out of the process environment, load without exporting.
Only the `[env]` table is set, and `config.var("STRIPE_KEY")` still finds
everything:

```rust
use toxi_config::Config;

let config = Config::load_without_export().unwrap_or_default();
// later, if something does need them in std::env:
config.export_env();
```

`Config::load_from_without_export(path)` does the same for a file you
name, and `TOXI_EXPORT_ENV=0` turns the export off for `load` and
`load_from` without a code change. In 5.0, not exporting becomes the
default.

Lists are exported in TOML form (`["a", "b"]`), not comma separated.

Exporting is a process wide change, so a second `Config::load` in the same
process sees what the first one exported.
