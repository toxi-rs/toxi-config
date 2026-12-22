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

Only strings, because an integer or a boolean already in the file has
nothing in it to expand. That does not stop a reference filling a typed
setting, though: see below.

Several references in one value all resolve:

```toml
[database]
url = "postgres://${DB_USER}@${DB_HOST}/main"
```

## Typed settings

A variable arrives as text, and `[server] port` is a `u16`. A reference
standing alone is retyped so it lands where it belongs:

```toml
[server]
port = "$PORT"
workers = "${WEB_CONCURRENCY:-4}"

[database]
pool_size = "${DB_POOL:-20}"
ssl = "${DB_SSL:-true}"
```

`PORT` is the first value most platforms hand an application, so a
reference that could only fill a string would miss the case it exists for.

How it works, because the edges matter. The document is expanded, and the
path of every value that was **one reference and nothing else** is
recorded. Then the document is read into `Config` as it stands. If that
works, it is the answer and nothing is retyped. Only if it fails are the
recorded values converted to whatever TOML makes of them, integer, float
or boolean, and the read tried again. If the second read fails too, the
error you get is the first one, because it describes the document you
wrote.

Two things fall out of that:

**A reference with text around it stays text.** `url = "$HOST:$PORT"` is a
string, which is what you want, and `prefix = "${N}x"` is a string too.
Only `"$NAME"`, `"${NAME}"` and `"${NAME:-default}"` on their own are
candidates.

**A text value that is not a reference is left alone**, however numeric it
looks. `account = "007"` is still the string `"007"`, because only the
recorded reference paths are candidates.

**A reference that does not resolve to a scalar is left as text.** Only an
integer, a float or a boolean comes back; everything else stays the string
it was, so `url = "$DATABASE_URL"` is never mangled.

One edge to know about. Retyping is applied to every recorded reference at
once, not to the one field that failed. So a document that needs retyping
somewhere, and also has a reference standing alone in a setting that is
meant to be text, fails if that reference resolves to something numeric:

```toml
[server]
port = "$PORT"          # needs retyping

[app]
version = "$APP_VERSION"  # a String field
```

With `APP_VERSION=4` the second read turns it into the integer `4`,
`[app] version` refuses it, and the load reports the first error, the one
about `port`. `APP_VERSION=4.0.0` is fine, and so is the same file with no
reference that needs retyping. Where it bites, give the text value
something to hang on to: `version = "v$APP_VERSION"` is no longer a whole
reference and stays text.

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
