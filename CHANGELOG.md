# Changelog: `toxi-config`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-config](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## Unreleased

### Added

- `Config::load_without_export()` and `load_from_without_export(path)` load without writing the settings into the process environment: only the `[env]` table is set, and `var` and `get` still find everything. `TOXI_EXPORT_ENV=0` does the same for `load` and `load_from`. `load` keeps exporting in 4.x; in 5.0 not exporting becomes the default.
- `Config::export_env()` writes every setting into the process environment as `SECTION_KEY`, for a config loaded without exporting.
- `[database] ssl` (and `DATABASE_SSL`) takes an sslmode: `disable`, `prefer`, `require`, `verify-ca` or `verify-full`, as well as a bool. `Config::database_ssl_mode()` returns it as `SslMode`; `database.ssl` is `true` when the mode requires TLS.

## 4.0.0 - 2026-12-18

The same config API on the 4 series, with production as the starting environment.

### Security

- With no `TOXI_ENV` and no `[app] environment`, the app now runs as production. Ask for development explicitly.

### Added

- `$VAR`, `${VAR}` and `${VAR:-default}` references in `toxi.toml`, resolved against the environment and `.env`. An unset name with no default stops the load with an error naming the variable and the key. Empty values count as unset. `$$` is a literal dollar.
- A standalone reference can fill a number or boolean setting, such as `port = "$PORT"`.

### Fixed

- `Config::get` falls back to the environment for a plain name the config does not carry, parsed to the type you ask for.
- `[app] environment` in `toxi.toml` is respected when `TOXI_ENV` is not set.

### Changed

- **Breaking:** a `toxi.toml` value that contains `$NAME` is now read as a reference. If you meant a literal dollar sign, write `$$`.
- **Breaking:** with no environment set, the app runs as production (see Security). Set `TOXI_ENV=development` on development machines.
- Dropped the unused `notify` dependency.
- The minimum supported Rust version is now 1.89.

## 3.2.0 - 2026-12-17

- The environment layers over the typed sections. `DATABASE_URL` and `PORT` never reached `config.server.port` or `config.database.url`, which broke every container deploy - the server bound the port written in the file. Each field takes its namespaced name, and a few also take the bare name hosts set (`PORT`, `REDIS_URL`, `JWT_SECRET`).
- `var`, `var_or`, `var_as` and `is_set` read a value by name without reaching for `std::env`, and `is_production()` / `is_development()` / `is_testing()` replace comparing a string.
- A loaded `Config` carries the environment it resolved against, so it answers the same way wherever it is passed.

## 3.1.1 - 2026-09-25

- **toxi-config** (`3.1.1`): fixed a self-deadlock in the test helper that
  locked the non-reentrant `SERIAL_TEST` mutex while callers already held
  it, which hung the config suite indefinitely. Test-only change.
