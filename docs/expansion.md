# `$VAR` in `toxi.toml`

A value may name an environment variable rather than hold one. The file
carries the shape of the configuration and the host carries the values,
which is what you want when the platform configures a deployment through a
dashboard and there is nowhere to put a `.env`, and what you want anyway
for anything secret.

```toml
[database]
url = "$DATABASE_URL"

[github]
client_id = "${GITHUB_CLIENT_ID}"
callback = "${PUBLIC_URL:-http://localhost:3000}/auth/callback"

[app]
name = "${SERVICE_NAME:-local-dev}"
```

Expansion happens when the file is read, before it is deserialized, so the
expanded value is what the typed sections and the custom tables are built
from. `.env` has already been loaded by then, so a name set there counts as
set.

## The three forms

| Written | Means |
|---|---|
| `$NAME` | the variable, and the load fails if it is unset |
| `${NAME}` | the same, where the next character would otherwise be part of the name |
| `${NAME:-default}` | the variable, or `default` if it is unset |

A name is a letter or underscore followed by letters, digits and
underscores. `$NAME` ends at the first character that is not one of those,
so `$PUBLIC_URL/auth` resolves `PUBLIC_URL` and keeps `/auth`. The braces
are for the cases where it would not: `${PREFIX}_suffix` resolves `PREFIX`,
where `$PREFIX_suffix` would look for a variable called `PREFIX_suffix`.

A default runs to the closing brace and is taken literally, spaces,
slashes, colons and all. It is not expanded again, so `${A:-$B}` falls back
to the two characters `$B`.

## The rules

**An unset name with no default stops the load.** The error names both the
variable and the key that wanted it:

```text
`database.url` wants $DATABASE_URL, and nothing sets it. Export it, put it
in .env, or give it a default with ${DATABASE_URL:-value}.
```

Stopping is the point. A half expanded connection string fails later,
inside a driver, with a message about a host called `` rather than about
the setting nobody provided.

**An exported but empty value counts as unset.** A dashboard that presents
a blank box for every setting would otherwise defeat every default: with
`PUBLIC_URL` exported as the empty string, `${PUBLIC_URL:-http://localhost:3000}`
is still `http://localhost:3000`. With no default, an empty value is the
same error as an unset one.

**`$$` is a literal dollar.** `"$$HOME"` is the five characters `$HOME`.

**A dollar that names nothing is left alone.** Passwords contain dollars:
`p@ss$%w0rd`, `costs $5` and a value ending in a bare `$` all survive
untouched.

**A value with no dollar in it is not touched at all**, and keeps its own
allocation.

## Where it reaches

Every string in the document, at any depth. Nested tables, arrays, and
arrays inside tables:

```toml
[app]
name = "$SERVICE_NAME"
tags = ["$SERVICE_NAME", "static"]

[app.nested]
deep = "${SERVICE_NAME}-deep"
```

Only strings. An integer or a boolean in the file is a number or a boolean,
and there is nothing in it to expand. To take a port from the environment,
either write it as a string and let the typed section parse it, or use
`SERVER_PORT`, which the typed sections read directly.

Several references in one value all resolve:

```toml
[database]
url = "postgres://${DB_USER}@${DB_HOST}/main"
```

## Which environment it resolves against

The real process environment, plus whatever `.env` put there, as it stands
at the moment the file is read. Not the `[env]` table in the same file, and
not another value in the same file: expansion runs before any of that
exists.

So this does not work:

```toml
[env]
REGION = "eu-west-1"

[storage]
bucket = "uploads-$REGION"   # REGION is not set yet
```

`[env]` entries are injected into the process environment after the file is
parsed. Put the value in `.env`, or export it, or write it out.
