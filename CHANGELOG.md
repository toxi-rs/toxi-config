# Changelog: `toxi-config`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-config](https://github.com/toxi-rs/toxi-config/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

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
