# Changelog: `toxi-config`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-config](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Security

- A configuration that said nothing was read as a development run, so `is_production` answered false on a deployment that set no variable and wrote no `[app] environment`. `toxi-core` had just been changed to read an unset `TOXI_ENV` as production, and these two halves of the same framework then disagreed about the one setting that decides how much an error tells a stranger. Nothing said is production here too; development is something you ask for, with `TOXI_ENV` or in `toxi.toml`.

### Added

- `$VAR` in `toxi.toml`. A value may name an environment variable rather than hold one, as `$NAME`, `${NAME}` or `${NAME:-default}`, and the name is resolved against the real environment and `.env` when the file is read. A platform that configures a deployment through a dashboard has nowhere to put a `.env` file, and a secret should not be committed, so the file now carries the shape of the configuration and the host carries the values. An unset name with no default stops the load naming both the variable and the key that wanted it, because a half-expanded connection string fails somewhere that says nothing about the cause. An exported but empty value counts as unset, so a dashboard that presents a blank box for every setting does not defeat the defaults. `$$` is a literal dollar and a dollar not followed by a name is left alone, so a password may contain one. A reference standing alone also fills a typed setting: `port = "$PORT"` reaches `[server] port` as the number it is, and so do `workers`, `pool_size`, `ssl` and `default_ttl`. `PORT` is the first value a platform hands an application, so a variable that could only fill a string would have missed the case it exists for. The retyping is tried only after the document has failed to read as written, and only on a value that is one reference and nothing else, so a reference with text around it and a text value that happens to look numeric are both left alone.

### Fixed

- `Config::get` could not see an environment variable. It walked the custom tables and then the config structure, so a dotted path like `server.port` resolved and a plain name like `GITHUB_CLIENT_ID` did not, whatever the host exported. An application reading its OAuth credentials that way got `None` on a correctly configured deployment and reported itself unconfigured. A name the structure does not carry now falls back to the environment, parsed the way the caller asked for it: `get::<String>` gives the text, `get::<u16>("PORT")` gives the number. The structure is still consulted first, so nothing that resolved before moves.


- `Config::load` overwrote `[app] environment` from the file on every load, so a `toxi.toml` saying `environment = "production"` was discarded unless `TOXI_ENV` repeated it, and `is_production` stayed false. The variable still wins where one is set; the file is read where it is not.

### Changed

- Dropped the `notify` dependency, which nothing used.

## 3.2.0 - 2026-12-17

- The environment layers over the typed sections. `DATABASE_URL` and `PORT` never reached `config.server.port` or `config.database.url`, which broke every container deploy - the server bound the port written in the file. Each field takes its namespaced name, and a few also take the bare name hosts set (`PORT`, `REDIS_URL`, `JWT_SECRET`).
- `var`, `var_or`, `var_as` and `is_set` read a value by name without reaching for `std::env`, and `is_production()` / `is_development()` / `is_testing()` replace comparing a string.
- A loaded `Config` carries the environment it resolved against, so it answers the same way wherever it is passed.

## 3.1.1 - 2026-09-25

- **toxi-config** (`3.1.1`): fixed a self-deadlock in the test helper that
  locked the non-reentrant `SERIAL_TEST` mutex while callers already held
  it, which hung the config suite indefinitely. Test-only change.
