# Changelog: `toxi-config`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-config](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Security

- A configuration that said nothing was read as a development run, so `is_production` answered false on a deployment that set no variable and wrote no `[app] environment`. `toxi-core` had just been changed to read an unset `TOXI_ENV` as production, and these two halves of the same framework then disagreed about the one setting that decides how much an error tells a stranger. Nothing said is production here too; development is something you ask for, with `TOXI_ENV` or in `toxi.toml`.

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
