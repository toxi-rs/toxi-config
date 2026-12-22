# How a Config is built

`Config::load()` reads `toxi.toml` from the current working directory.
`Config::load_from(path)` reads a file you name. Neither walks up looking
for a project root, and a file that is not there is not an error: you get
`Config::default()` with the environment layered over it.

## The steps

1. **Snapshot the environment.** The names of every variable already set,
   before `.env` is touched. Step 5 uses it to tell a variable the host
   exported from one the project supplied.
2. **Load `.env`**, unless `TOXI_SKIP_DOTENV` is set to anything at all.
   `dotenv` does not overwrite a variable that is already set, so an
   exported value beats the file.
3. **Read `TOXI_ENV`**, falling back to `ENVIRONMENT`. Remembered for
   step 9.
4. **Read and parse the file.** Every string in it is expanded first, so
   `$VAR` is resolved against the environment as it stands after step 2.
   An unset name with no default stops here. The result is deserialized
   into `Config`: the six known sections into their typed structs,
   everything else into `custom`. A document that will not read as written
   gets one more attempt, with the values that were a whole reference
   retyped, so `port = "$PORT"` reaches `[server] port` as a number. See
   [expansion.md](expansion.md).
5. **Fold the environment into the custom tables.** Covered below.
6. **Layer the environment over the typed sections.** Covered below.
7. **Inject the whole config back into the process environment.** Covered
   below.
8. **Settle the environment name**: the variable from step 3 if there was
   one, else `[app] environment` from the file if it says anything, else
   `production`.
9. **Capture the environment.** The process environment as it now stands is
   stored on the `Config`, and it is what `var` and `get`'s environment
   fallback read. A `Config` therefore answers the same way wherever it is
   passed and whatever happens to the real environment afterwards.

## The known sections

| Section | Field | Type | Default |
|---|---|---|---|
| `[app]` | `name` | `String` | `"toxi-app"` |
| | `version` | `String` | empty |
| | `environment` | `String` | empty, which reads as production |
| | `debug` | `bool` | `false` |
| `[server]` | `host` | `String` | `"127.0.0.1"` |
| | `port` | `u16` | `3000` |
| | `workers` | `usize` | the core count |
| `[database]` | `url` | `String` | empty |
| | `pool_size` | `u32` | `10` |
| | `ssl` | `bool` | `false` |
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

Every field is public, every section is `#[serde(default)]`, and every
field is too, so a `toxi.toml` that writes `[server] port = 8080` and
nothing else gets the defaults for the rest.

There is also `[env]`, a flat table of literal variable names, and
`custom`, which holds every root table that is not one of the six.

## Step 6: the environment over the typed sections

Each field reads its namespaced name. A few also accept the bare name the
hosting platforms set, and where both are listed the **later one wins**.

| Field | Names read |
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

Bare `HOST` is deliberately not read. On many systems it already holds the
machine's hostname, and binding the server to that would stop it answering.

A boolean takes `1`, `true`, `yes`, `on` and their negatives `0`, `false`,
`no`, `off`, in any case. Anything else is `ConfigError::InvalidEnvValue`
naming the variable and the value, and so is a number that will not parse.
The three `cors_*` lists are split on commas, each entry trimmed, empties
dropped.

This runs before step 7, so what it reads is the real environment plus
`.env`, never a value this crate has just put there.

## Step 5: the environment into the custom tables

A registry is built from the keys in `custom`, recursively: `[stripe]`
gives the prefix `STRIPE_`, `[stripe.webhook]` gives `STRIPE_WEBHOOK_`. The
registry is sorted longest prefix first, so `STRIPE_WEBHOOK_TOLERANCE`
lands under `stripe.webhook` and not under `stripe` as a field called
`webhook_tolerance`.

Two different paths that derive the same prefix stop the load with
`ConfigError::AmbiguousNamespace`, which names the prefix and both paths.
`[demo_service]` and `[demo.service]` are the case to watch.

The value is coerced before it is stored: `true` or `false` in any case
becomes a boolean, then a base ten integer with an optional minus becomes
an integer, then a string containing `.`, `e`, `E`, `inf` or `nan` that
parses becomes a float, and anything else stays a string with its original
case.

Two things this step does not do:

**A variable that was already set before `.env` was read is skipped.** That
is what the step 1 snapshot is for: without it, `PATH` would be folded in
as a `path` field of some unlucky table. The consequence is that a variable
exported in your shell, or set by a container platform, does **not** change
what `get("stripe.publishable_key")` answers. The file's value stays in the
structure. The same variable does reach `var("STRIPE_PUBLISHABLE_KEY")` and
`get("STRIPE_PUBLISHABLE_KEY")`, because those read the captured
environment, which has it. A `.env` entry, which is set after the snapshot,
changes both.

```text
toxi.toml:  [github] client_id = "from-file"

exported GITHUB_CLIENT_ID=from-os
  get("github.client_id") -> "from-file"
  get("GITHUB_CLIENT_ID") -> "from-os"
  var("GITHUB_CLIENT_ID") -> "from-os"

.env with GITHUB_CLIENT_ID=from-dotenv
  get("github.client_id") -> "from-dotenv"
  get("GITHUB_CLIENT_ID") -> "from-dotenv"
  var("GITHUB_CLIENT_ID") -> "from-dotenv"
```

Where a deployment platform exports its settings and you want them in the
structure, name them in the file instead and let the expansion in step 4 do
it: `client_id = "$GITHUB_CLIENT_ID"`.

**A variable naming a table and no field is skipped.** `DEMO_SERVICE=x`
against a `[demo.service]` table sets nothing, because there is no field to
set. The table keeps what the file gave it.

A variable matching no registered prefix is ignored, which is almost all of
them.

## Step 7: injection back into the process environment

Every setting is written into the process environment, so `toxi.toml` and
`.env` are interchangeable and a library that reads `std::env` directly
finds what the file said.

- `[env]` entries go in under their own names, first.
- Then the whole config is serialized and every root table is walked:
  `[server] host = "x"` becomes `SERVER_HOST=x`, `[stripe.webhook]
  tolerance = 300` becomes `STRIPE_WEBHOOK_TOLERANCE=300`.

Nothing already set to a non-empty value is overwritten, at either stage.
That is the whole of the priority order: a real variable beats `.env`
because `dotenv` will not overwrite it, `.env` beats `[env]` and the
sections because they are injected only into gaps, and `[env]` beats the
sections because it goes first.

A non-string value is rendered as TOML: an integer as its digits, a boolean
as `true` or `false`, an array in brackets. `cors_origins = ["a", "b"]`
becomes `SECURITY_CORS_ORIGINS=["a", "b"]`, which is not the comma
separated form step 6 reads back, so round tripping that one through the
environment does not give you the list again.

Injection is a write to the process environment and therefore global. A
second `Config::load` in the same process sees what the first one injected.

## Step 4: `$VAR` in the file

See [expansion.md](expansion.md).
