# `$VAR` in `toxi.toml`

A value can name an environment variable instead of holding one. Commit the
file, and let the host or `.env` supply the values.

```toml
[database]
url = "$DATABASE_URL"

[github]
client_id = "${GITHUB_CLIENT_ID}"
callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"

[app]
name = "${SERVICE_NAME:-local-dev}"
```

References are resolved when the file is read, after `.env` is loaded.

## Forms

| Written | Means |
|---|---|
| `$NAME` | the variable; the load fails if it is unset |
| `${NAME}` | the same, with clear edges |
| `${NAME:-default}` | the variable, or `default` if it is unset |
| `$$` | a literal `$` |

A name is letters, digits and underscores, not starting with a digit.
`$PUBLIC_URL/auth` resolves `PUBLIC_URL` and keeps `/auth`. Use braces when
text follows directly: `${PREFIX}_suffix`.

A default is taken literally up to the closing brace and is not expanded
again, so `${A:-$B}` falls back to the text `$B`.

## Rules

- An unset name with no default stops the load:

  ```text
  `database.url` wants $DATABASE_URL, and nothing sets it. Export it, put it
  in .env, or give it a default with ${DATABASE_URL:-value}.
  ```

- An empty value counts as unset, so the default still applies.
- A `$` not followed by a name is kept as is, so passwords like
  `p@ss$%w0rd` are safe.
- References work in any string, at any depth, including arrays, and
  several can appear in one value:

  ```toml
  [database]
  url = "postgres://${DB_USER}@${DB_HOST}/main"
  ```

## Number and boolean settings

A reference on its own can fill a number or boolean field:

```toml
[server]
port = "$PORT"
workers = "${WEB_CONCURRENCY:-4}"

[database]
pool_size = "${DB_POOL:-20}"
ssl = "${DB_SSL:-true}"
```

A reference with text around it, like `"$HOST:$PORT"`, always stays text.
A plain text value like `account = "007"` is never turned into a number.

One limit: if a file needs a reference turned into a number somewhere, every
standalone reference is converted where it can be. A text field written as
`version = "$APP_VERSION"` with `APP_VERSION=4` then becomes the number `4`
and the load fails. Add some text around it, such as
`version = "v$APP_VERSION"`, to keep it a string.

## What references can see

The process environment plus `.env`. Not the `[env]` table and not other
values in the same file, so this does not work:

```toml
[env]
REGION = "eu-west-1"

[storage]
bucket = "uploads-$REGION"   # REGION is not set yet
```

Put `REGION` in `.env` or export it instead.
