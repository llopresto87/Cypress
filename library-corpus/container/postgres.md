# postgres — container

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a tool, not a record of one
> project's versions. For exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile / base-image tag.

## What it is
PostgreSQL is an open-source relational database server. In a containerized
stack it usually runs from the official image as one service holding a
**cluster**: a single server process managing several **databases**, each with
its own schemas, and one shared set of **roles** (users and groups) that span
all of them. Clients connect over the network with a role, a password or other
authentication method, and a target database.

## Install, setup and configuration
- **Environment, first start only** (ignored, and unset by the entrypoint,
  once a database exists): `POSTGRES_PASSWORD` (required: the entrypoint
  refuses to start without it unless `POSTGRES_HOST_AUTH_METHOD=trust`),
  `POSTGRES_USER` (default `postgres`), `POSTGRES_DB` (default: the user name),
  `POSTGRES_INITDB_ARGS`, `POSTGRES_INITDB_WALDIR`,
  `POSTGRES_HOST_AUTH_METHOD`. Each takes a `_FILE` form that reads the value
  from a file (an image convention, used with Compose secrets).
- **Init phase.** On an empty data directory the entrypoint runs `initdb`,
  starts a temporary server that listens on the Unix socket only
  (`listen_addresses=''`), creates the user and database, runs
  `/docker-entrypoint-initdb.d/*` in sorted name order (by the current
  locale), stops the temporary server, logs `PostgreSQL init process
  complete; ready for start up.` and execs the real server. `*.sql` and
  compressed SQL run as `POSTGRES_USER`; an executable `*.sh` is run, a
  non-executable one is sourced into the entrypoint shell.
- **Data path.** From the 18 line, `PGDATA` is
  `/var/lib/postgresql/<major>/docker` and the declared volume is the parent
  `/var/lib/postgresql`, so one mount can hold two majors for a fast
  `pg_upgrade --link`. On 17 and older, `PGDATA` and the volume are
  `/var/lib/postgresql/data`; a volume mounted at the parent there persists
  nothing (an anonymous volume takes the declared path).
- **`pg_hba.conf`** of the image: local socket connections use `trust`, and
  the entrypoint appends `host all all all <POSTGRES_HOST_AUTH_METHOD>` on an
  empty data directory, `scram-sha-256` by default (see Major lines).
- **Variants and locale.** Debian images set `LANG=en_US.utf8`; Alpine
  images use musl and support ICU locales only from the 15 line, with an
  upstream `POSTGRES_INITDB_ARGS` recipe for the locale.
- **Stop signal** is SIGINT (fast shutdown), and upstream recommends a stop
  timeout longer than the runtime's 10 s default.

## Core API / usage shape
- **Official image bootstrap.** On first start against an empty data directory
  the image initializes the cluster, creates a bootstrap superuser and an
  initial database from environment variables, then runs any scripts placed in
  its init directory (`/docker-entrypoint-initdb.d/`). Those scripts run
  **once**, only when the data directory is empty; changing them later does
  nothing to an existing volume.
- **Roles and privileges.** `CREATE ROLE` with attributes (`LOGIN`,
  `SUPERUSER`, `CREATEDB`, …), `GRANT`/`REVOKE` on databases, schemas, tables
  and sequences, and object ownership. The owner of an object has full rights
  over it.
- **Client authentication.** `pg_hba.conf` decides which roles may connect to
  which databases from which addresses, and with which method.
- **More databases and roles.** `POSTGRES_DB` creates one database; others
  come from init scripts. `CREATE DATABASE` has no `IF NOT EXISTS`, so
  scripts use `SELECT 'CREATE DATABASE x' WHERE NOT EXISTS (…) \gexec` in
  `psql`.
- **Versioning.** A **major** release changes the on-disk format, and moving
  between majors needs a dump and restore or `pg_upgrade`. A **minor** release
  is a drop-in bug and security fix within a major, applied by replacing the
  binaries (in a container, the image) with the same data directory.

## Idioms & best practices
- **Track the current minor of your major.** Upstream supports each major for
  five years after its first release and ships minor releases at least once a
  quarter, and it recommends always running the current minor, because a minor
  upgrade is less risky than staying on an old one. Whichever way the image is
  tagged, make the running minor answerable from somewhere you control (a
  recorded digest, a startup log line, a `SELECT version()` probe in a
  deployment check); "are we current?" should never be unanswerable.
- **Application roles are not superusers, from the first init script on.** Use
  the bootstrap superuser only to create databases and roles. Give each
  consuming service (identity servers included) its own login role that owns,
  or is granted on, only its own database, with grants on `public` inside it.
  A superuser connection gives no blast-radius boundary: one injection or
  compromised container reaches every database in the cluster, including
  neighbours that were deliberately scoped.
- **Keep test and deployment on the same version line.** A test container
  pinned to an exact minor while deployment floats (or the other way round)
  means the suite witnesses a version that is not the one deployed, and any
  minor-specific defect is invisible to the gates. Move both together, or pin
  both.
- **One schema, one owner of its migrations.** When several components write
  the same tables, one of them owns the migrations and the others consume the
  result. A schema dump that another component's tests load, generated from the
  owner's migrations, has to be regenerated by a gate, not by memory.
- **Treat a schema change on a table another writer depends on as a change to
  both writers.** Before narrowing, retyping or constraining a column, check how
  every writer handles the new error (a value-too-long error is often outside a
  consumer's transient-retry set and leaves work silently parked).
- **Free text written by another system is `text`.** In PostgreSQL
  `varchar(n)` has no performance advantage over `text`; a guessed width only
  turns the first longer value into error `22001`, which aborts the whole
  transaction. Give externally authored free text `text` (with a `CHECK` only
  where a real limit exists), widen every column of that kind together, not
  only the one that failed, and refuse an oversized value instead of
  truncating it. A down-migration back to `varchar(n)` stops being clean once
  one longer row exists.
- **Bound a migration's lock wait.** Many `ALTER TABLE` forms take `ACCESS
  EXCLUSIVE`, which "conflicts with locks of all modes" (a plain `SELECT`
  included), and a lock request waits "indefinitely" behind a writer's open
  transaction. Observed in practice (the docs do not state the queue order):
  while it waits, later readers and writers queue behind it, so one slow
  transaction stalls the table. Run migration DDL with `SET LOCAL lock_timeout
  = '<a few seconds>'` inside the migration transaction ("Abort any statement
  that waits longer than the specified amount of time while attempting to
  acquire a lock", per acquisition attempt), never in `postgresql.conf`, where
  it "would affect all sessions". The statement fails (observed SQLSTATE
  `55P03`), the migration transaction rolls back whole, and a startup migrator
  that exits non-zero never serves a half-migrated schema; retry later. A
  `lock_timeout` at or above a nonzero `statement_timeout` is pointless.
- **Retention by partition.** Dropping or detaching a partition is "far faster
  than a bulk operation" and avoids the `VACUUM` cost of a bulk `DELETE`.
  `DROP TABLE` on a partition takes `ACCESS EXCLUSIVE` on the parent, `DETACH
  PARTITION ... CONCURRENTLY` only `SHARE UPDATE EXCLUSIVE`; detach first to
  archive with `COPY` or `pg_dump`, then drop. A table whose triggers forbid
  deleting rows (an append-only ledger) can still be pruned this way; rows that
  must stay individually deletable (erasure) belong in a separate table that
  is not pruned by partition. Do not run a purge at process start, or every
  restart deletes data.
- **An expression index serves only the same expression.** An index on
  `lower(btrim(col))` is used by `WHERE lower(btrim(col)) = ...`; the docs: a
  query on `lower(col1)` "can use an index if one has been defined on the
  result of the `lower(col1)` function". Write the filter character for
  character as the index expression (observed in practice: a filter on
  `lower(col)` was not served by a b-tree on the raw column). A `UNIQUE`
  expression index enforces constraints "not definable as simple unique
  constraints", case-insensitive uniqueness among them.
- **`MAX(n)+1` numbering needs a unique index and a bounded retry.** Two
  concurrent transactions read the same `MAX`; the unique index turns the
  collision into a unique violation (observed SQLSTATE `23505`), which the
  writer catches and retries a bounded number of times with a fresh `MAX`.
  `COUNT(*)+1` is both racy and wrong once rows are deleted. Use a sequence
  where gaps are acceptable. (observed in practice)
- **Log a hash handle, not the value.** Where a destroyed row's identity must
  stay recoverable from logs (to re-drive a failed publish, say), log a
  truncated hash
  (`left(encode(sha256(convert_to(lower(btrim(x)), 'UTF8')), 'hex'), 16)`),
  never the value; the database recomputes the same expression to select the
  surviving rows in another table. `sha256(bytea)` returns `bytea`, and
  `encode(..., 'hex')` gives lower-case hex. The handle is a selector, not an
  archive.
- **Probe readiness over TCP or with a real query.** `pg_isready` proves only
  that connections are accepted.

## General pitfalls
- **`pg_isready` without `-h` passes during init.** It probes the Unix
  socket, which the temporary init server also answers, so dependents can start
  before the init scripts finish. A TCP probe (`-h 127.0.0.1`) cannot succeed
  until the real server runs.
- **"ready to accept connections" is logged twice**, once by the temporary
  server and once by the real one; a log-based wait strategy must match the
  second (follows from the entrypoint code; the image docs do not mention it).
- **A failing init script stops the entrypoint**, and on the orchestrator's
  restart the data directory exists, so the scripts are skipped and the half
  initialized database is served.
- **Wrong volume path on a major change.** Moving to the 18 line with the old
  `/var/lib/postgresql/data` mount, or mounting the parent on an older line,
  leaves data in an anonymous volume.
- **Anyone who can `exec` into the container is superuser without a
  password** through the socket `trust` rule.
- **Collation differs by variant**: glibc (Debian) and musl (Alpine) sort
  non-ASCII text differently, so test on the variant you deploy (observed in
  practice; upstream links musl's differences page). The same holds within one
  variant over time: a new base image whose C library changed under an existing
  data directory changes collation rules (C and POSIX locales excepted). The
  server warns of a collation version mismatch (per database from the 15 line
  on), and indexes on text columns may now be wrong. Rebuild them (`REINDEX`),
  then record the new version with `ALTER DATABASE ... REFRESH COLLATION
  VERSION`, or dump and restore. Treat the image refresh as a data change, not
  a routine patch.
- **No TLS, no backups.** Observed in practice: the image answered TLS
  requests with `N` (cleartext unless `ssl=on` and a certificate are
  configured) and configured no backup, retention or point-in-time recovery;
  the absence is silent. The image docs describe neither.
- **Raw-SQL migrations written as `IF NOT EXISTS` with no history table**
  cannot express alter or drop safely and cannot report what ran.
- **A superuser bypasses every permission check except the right to log in.**
  So no `GRANT` or `REVOKE` is evidence of any restriction for a superuser
  connection, and a trigger-based guarantee (an append-only ledger, an audit
  table) is advisory against one, because a superuser can disable or drop the
  trigger.
- **Init scripts do not re-run.** A role, grant or extension added to an init
  script after the volume exists never reaches that environment. Carry later
  changes as migrations. Where a setting has to live in the init script anyway
  (a role setting or grant the application's own migrations cannot apply),
  apply it by hand to every existing volume before the first start of the
  release that expects it (bootstrap superuser, only the database service up),
  check it (`\drds` in `psql` for role settings), and name the statements in
  that release's notes as init-script settings for an existing database.
  Otherwise the application, or its first migration, runs without them
  (observed in practice: a startup self-check refused to start).
- **Moving an existing service off a superuser is a migration, not an edit to a
  connection string.** Ownership of the objects it created has to move to the
  new role first, or the service loses access to its own tables.
- **A schema dump generated from another component's migrations drifts
  silently.** Nothing fails when it falls behind, so the consuming suite stays
  green against a schema that no longer exists.
- **Server errors can carry the parameter values that caused them** (a
  duplicate key's values in the `DETAIL` line, say), and from there they reach
  exception messages and two logs: the client's and the server's. Close both.
  - *Client half.* Whether a driver copies the detail into its exception
    message is a client switch. The .NET driver's is on
    [`nuget/Npgsql.md`](../nuget/Npgsql.md); keep it out of deployed
    configuration. The JDBC driver's `logServerErrorDetail` defaults to `true`
    ("server error details are propagated"), so the `DETAIL` enters
    `SQLException.getMessage()`: set `logServerErrorDetail=false` in every
    deployed URL. Observed in practice: with it off only the message text loses
    the detail, and the structured `ServerErrorMessage` (constraint name,
    fields) stays available to code. A connection pool can carry the detail into
    the log without the application logging anything: HikariCP's "Connection
    ... marked as broken because of SQLSTATE(...)" WARN passes the
    `SQLException` whole as its last argument.
  - *Server half.* At the default `log_error_verbosity` the server logs the
    `DETAIL` line itself; `terse` "excludes the logging of `DETAIL`, `HINT`,
    `QUERY`, and `CONTEXT`". Only superusers or roles with the `SET` privilege
    can change it, so set it per application role: `ALTER ROLE <app_role> SET
    log_error_verbosity = terse;` applies "whenever the role subsequently
    starts a new session", and `ALTER ROLE ... RESET log_error_verbosity` undoes
    it.
- **Migrations applied automatically at application start have no review gate
  between merge and execution.** A destructive migration runs on the first boot
  after deploy.
- **`psql` names the failing line only with `-f`.** SQL piped on plain stdin
  gives a bare `ERROR:  ...`; with `-f -` (stdin read as a file) the same error
  reads `psql:<stdin>:<line>: ERROR:  ...`, the line counted from the start of
  the stream. The psql page says `-f` "enables some nice features such as error
  messages with line numbers" compared with `psql < filename`, which in turn is
  "(in theory) guaranteed to yield exactly the same output you would have
  received had you entered everything by hand". Pass `-f -` when a script
  parses the failure.
- **A claim row can decide a race before the rows it names exist (deferred
  foreign key).** Make a table's primary key the claim, and make its foreign
  key to the row the transaction is about to create `DEFERRABLE INITIALLY
  DEFERRED`. The transaction inserts the claim first, then the referenced row;
  the reference is checked at commit. Two concurrent transactions collide on
  the claim's primary key before either writes anything else: a unique check
  that meets a conflicting row from a still-uncommitted transaction waits for
  it, then fails if it commits (the index-uniqueness chapter). The loser leaves
  nothing behind. Only `UNIQUE`, `PRIMARY KEY`, `EXCLUDE` and foreign-key
  constraints accept `DEFERRABLE`; "`NOT NULL` and `CHECK` constraints are not
  deferrable", so the claim's own columns stay checked at insert. A deferrable
  constraint also cannot arbitrate `INSERT ... ON CONFLICT`.
- **A transaction-level advisory lock serialises writers against one closing
  transaction** (writers take `pg_advisory_xact_lock_shared(key)`, the closer
  `pg_advisory_xact_lock(key)`): such requests "are automatically released at
  the end of the transaction, and there is no explicit unlock operation".
  - Take the lock as its own statement and put the read it guards in the next
    one. Under READ COMMITTED each statement takes a new snapshot, so the
    statement after the wait sees what committed during it; a lock taken inside
    the guarded query reads with the snapshot from before the wait.
  - Observed in practice, and not stated on the explicit-locking page: a new
    shared request queued behind a waiting exclusive one, although compatible
    with the shared locks held, so a guard that may run outside a transaction
    must not take the lock there.
  - Count waiters with `SELECT count(*) FROM pg_locks WHERE locktype =
    'advisory' AND NOT granted`.
  - Pick a key no other code path holds, and check that the lock order cannot
    form a cycle with locks taken elsewhere (for example in deferred constraint
    triggers at commit).
- **`now()` is the transaction's start, `clock_timestamp()` the actual time.**
  An event stamped with `now()` after a long lock wait carries an instant
  earlier than the commits it waited for; stamp it with `clock_timestamp()`
  ("changes during statement execution").
- **`text = uuid` has no operator.** Joining a `text` column (one that can also
  hold a non-UUID word) to a `uuid` column fails; cast the `uuid` side
  (`t.id::text = s.ref`).
- **`NOT NULL` accepts the empty string.** A not-null constraint excludes only
  the null value, so an ORM's "required" mapped to `NOT NULL` lets `''`
  through. Add `CHECK (col <> '')` (or `btrim(col) <> ''`) where a value must be
  present.
- **Unique constraints treat NULLs as distinct.** "By default, null values in a
  unique column are not considered equal, allowing multiple nulls", and "a
  multicolumn unique index will only reject cases where all indexed columns are
  equal". A composite unique `(parent_id, name)` does not stop two root rows
  (`parent_id` NULL) with the same name: add a partial unique index `ON t
  (name) WHERE parent_id IS NULL`, or declare the constraint `NULLS NOT
  DISTINCT` (from the 15 line).
- **`ON DELETE NO ACTION` is the default, and a purge meets it.** "The default
  `ON DELETE` action is `ON DELETE NO ACTION`" (SQLSTATE `23503` on violation);
  `RESTRICT` is the same check but not deferrable. ORMs emit it for optional
  relations unless told otherwise. A retention or erasure sweep that commits per
  category fails that category on its first enforced run, and if failures are
  only counted it stays failed on every run. Check every foreign key into a
  table before scheduling a purge on it; deleting the dangling dependants first
  is often better than adding `CASCADE` to a table nothing else writes.
- **A row with no matching partition is refused**: "Inserting data into the
  parent table that does not map to one of the existing partitions will cause
  an error." With range partitions by time, create the next period's partition
  ahead of its first write (at startup and on a schedule), or every write fails
  at the period boundary. A `DEFAULT` partition catches such rows instead, but
  attaching a later partition then scans it under `ACCESS EXCLUSIVE`.
- **A hash or signature over a value stored as `jsonb` will not verify.**
  `json` "stores an exact copy of the input text"; `jsonb` "does not preserve
  white space, does not preserve the order of object keys, and does not keep
  duplicate object keys", and prints numbers through `numeric` (`1.230e-5`
  reads back as `0.00001230`). Text read back from `jsonb` is not the text that
  was hashed, so a verifier reports tampering on every row with a JSON field.
  Store hashed or signed content as `text` (or `json`, or `bytea`).
- **A dump and restore is not catalog-faithful.** Observed in practice: a
  `CHECK` with nested `AND`s came back flattened, so anything that fingerprints
  the catalog refused the restored database. `ALTER ROLE ... SET` is
  cluster-wide and is not in `pg_dump -d <db>`. Before a migrating upgrade take
  a physical copy as well (`pg_basebackup -Ft -X fetch -c fast`) and rehearse
  the rollback on an unpacked copy of it. From 18, `pg_verifybackup -F t -n
  <dir>` checks a tar-format base backup in place (on 18 the WAL of a tar backup
  is not parsed).
- **A `CHECK` passes on NULL.** Write two-valued clauses
  (`coalesce(..., false)`). For a one-dimensional array of bounded size:
  `cardinality(a) BETWEEN 1 AND n AND a = a[1:n] AND a[1] IS NOT NULL`.
- **Two limits a migration runs into.** A value added by
  `ALTER TYPE ... ADD VALUE` inside a transaction "cannot be used until after
  the transaction has been committed", so a predicate in the same migration
  states the complement (`status <> 'published'`) and does not name the new
  value. Separately, an expression index, in a migration or not, accepts only
  the text search functions that name a configuration:
  `to_tsvector('simple'::regconfig, col)`, never the one-argument form.

## Testing
- Run test containers on the same major **and variant** as deployment.
- Wait on a TCP connection or a real query, or on the second
  "ready to accept connections", never on the socket.
- Seed through `/docker-entrypoint-initdb.d` with a fresh volume per run, and
  keep schema evolution in migrations the tests also run.
- **A throwaway test database can give up durability for speed.** Upstream's
  "non-durable settings" are a memory-backed data directory and `fsync`,
  `synchronous_commit` and `full_page_writes` off. Upstream says these keep
  durability across a crash of the database software and risk loss or
  corruption only on an abrupt operating-system crash, except
  `synchronous_commit` off, which risks losing recent transactions (not
  corruption) on a database crash too; a memory-backed directory loses
  everything when it goes. A disposable database loses nothing it needed. For
  a container that means a tmpfs mount on the image's declared volume path (the
  parent `/var/lib/postgresql` from the 18 line, `/var/lib/postgresql/data` on
  17 and older; a tmpfs anywhere else leaves the declared path on an anonymous
  disk volume, per the data path rule above) and the three settings as `-c`
  server arguments. Observed in practice: with many test containers starting
  in parallel on a host whose disk I/O was the bottleneck, average container
  start fell by more than half. Testcontainers' PostgreSQL modules already
  start the server with `fsync=off` (the .NET module also with the other two);
  a custom command replaces the module's, so repeat `fsync=off` in it. Keep
  these settings out of every non-test configuration, and do not use such a
  database to test crash recovery.

## Security defaults
- Host connections need a password (`scram-sha-256` on current lines);
  socket connections inside the container are `trust`.
- `POSTGRES_HOST_AUTH_METHOD=trust` opens every host connection without a
  password; upstream warns against it.
- The bootstrap user is a superuser.
- No TLS is configured by the image, and the JDBC driver's default `sslmode`
  is `prefer`, which falls back to cleartext: set `sslmode=verify-full` where
  TLS is required.
- **Schema usage.** From the 15 line the default configuration supports the
  secure schema usage pattern; a database upgraded from 14 or earlier still
  grants `CREATE` on `public` to everyone, so run `REVOKE CREATE ON SCHEMA
  public FROM PUBLIC`. No secure pattern exists if an untrusted user owns the
  database or holds `ADMIN OPTION` on a relevant role.
- **`SECURITY DEFINER` functions.** Set the function's `search_path` to
  trusted schemas, then `pg_temp` last (the temporary schema is "searched
  first by default"). `EXECUTE` is granted to `PUBLIC` on every new function:
  revoke it and grant selectively inside the transaction that creates the
  function.
- The server logs a failing statement's `DETAIL` (row values) at the default
  `log_error_verbosity`; the client and server switches are under General
  pitfalls ("Server errors can carry the parameter values").

## Operational behaviour
- First start initializes and runs the init scripts; later starts go straight
  to the server.
- SIGINT on stop means a fast shutdown (active transactions roll back); give
  it a stop timeout longer than 10 s.
- Major upgrades need `pg_upgrade` (or dump and restore); the 18-line layout
  exists to make `pg_upgrade --link` work within one volume.

## Interop
- Compose health gating, secrets and `*_FILE`:
  [`docker-compose.md`](docker-compose.md).
- Drivers: the .NET driver, [`nuget/Npgsql.md`](../nuget/Npgsql.md); the
  Node.js driver, [`npm/pg.md`](../npm/pg.md). An in-process engine for
  JavaScript tests, [`npm/electric-sql-pglite.md`](../npm/electric-sql-pglite.md),
  runs the PostgreSQL engine without a server and is not a substitute for
  testing on this image.
- **Array parameters through the JDBC driver (pgJDBC).** Its documentation
  binds a `String[]` passed to `setObject` as `varchar[]` by default and lists
  no mapping for a `UUID[]`; `Connection.createArrayOf(typeName, elements)`
  with `setArray` is its general way to build an array of a named type. A
  `uuid[]` parameter therefore binds when the UUIDs are passed as text and the
  SQL casts them (`CAST(? AS uuid[])`, or `?::uuid[]`); a `text[]` column
  binds a `String[]` directly, and `java.sql.Array.getArray()` reads either
  back. The cast form is observed in practice through a JDBC template layer;
  the driver docs do not show it.
- **pgJDBC logging is java.util.logging only.** The URL properties
  `loggerLevel` and `loggerFile` are "no longer used by the driver and will be
  ignored. All logging configuration is handled by java.util.logging." Set the
  level of the JUL logger `org.postgresql` in the logging configuration
  (bridged to SLF4J under Spring Boot) and keep it above `FINEST`: at `FINEST`
  the driver logs server messages (observed in practice).
- **pgJDBC URL parameters: the value is percent-decoded, the key is not, and
  the split on `&` happens before decoding.** `?a=x%26b%3Dy` yields one
  property `a` with the value `x&b=y`; no property `b` is set and its default
  applies. A check that decodes the whole URL before reading it sees a property
  the driver never receives. The driver requires reserved characters (`&`, `=`,
  `?` among them) to be percent-encoded "in any part of the connection URL".
  Its `sslmode` default is under Security defaults, and `logServerErrorDetail`
  under General pitfalls.
- Test containers: [`maven/testcontainers.md`](../maven/testcontainers.md),
  [`nuget/Testcontainers.PostgreSql.md`](../nuget/Testcontainers.PostgreSql.md).

## Major lines
- **14 line**: the default host auth method became `scram-sha-256`; older
  lines used `md5`.
- **15 line**: Alpine images gained ICU locale support; the default
  configuration stops granting `CREATE` on `public` to everyone (an upgraded
  database keeps the old grant, see Security defaults); unique constraints and
  indexes accept `NULLS NOT DISTINCT`.
- **18 line**: version-specific `PGDATA` under a `/var/lib/postgresql`
  volume; 17 and older use `/var/lib/postgresql/data`.

## Upstream docs
- https://www.postgresql.org/docs/current/
- https://www.postgresql.org/support/versioning/
- https://www.postgresql.org/docs/current/role-attributes.html
- https://www.postgresql.org/docs/current/datatype-character.html
- https://www.postgresql.org/docs/current/non-durability.html
- https://www.postgresql.org/docs/18/app-psql.html (`-f`, error line numbers)
- https://www.postgresql.org/docs/18/sql-createtable.html (`DEFERRABLE`); https://www.postgresql.org/docs/18/index-unique-checks.html
- https://www.postgresql.org/docs/18/explicit-locking.html#ADVISORY-LOCKS; https://www.postgresql.org/docs/18/functions-datetime.html (`now()`, `clock_timestamp()`)
- https://www.postgresql.org/docs/current/sql-alterdatabase.html (`REFRESH
  COLLATION VERSION`); https://wiki.postgresql.org/wiki/Locale_data_changes
- https://www.postgresql.org/docs/current/ddl-constraints.html (`NOT NULL`,
  `ON DELETE`); https://www.postgresql.org/docs/current/indexes-unique.html;
  https://www.postgresql.org/docs/current/indexes-expressional.html
- https://www.postgresql.org/docs/current/ddl-partitioning.html;
  https://www.postgresql.org/docs/current/datatype-json.html;
  https://www.postgresql.org/docs/current/functions-binarystring.html
- https://www.postgresql.org/docs/current/runtime-config-client.html
  (`lock_timeout`); https://www.postgresql.org/docs/current/runtime-config-logging.html
  (`log_error_verbosity`); https://www.postgresql.org/docs/current/sql-alterrole.html
- https://www.postgresql.org/docs/current/ddl-schemas.html (secure schema
  usage); https://www.postgresql.org/docs/current/sql-createfunction.html
  (`SECURITY DEFINER`)
- https://hub.docker.com/_/postgres
- https://github.com/docker-library/docs/tree/master/postgres
- https://github.com/docker-library/postgres
- https://jdbc.postgresql.org/documentation/server-prepare/ (pgJDBC, section
  "Arrays"); https://jdbc.postgresql.org/documentation/use/ (`sslmode`,
  `logServerErrorDetail`, logging, URL encoding)
- https://www.postgresql.org/docs/release/18.0/ (tar-format backup
  verification)
