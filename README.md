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

[Docs](https://rust-toxi.dev/docs/toxi-config) ·
[Repo](https://github.com/toxi-rs/toxi-config) ·
[Changelog](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)
