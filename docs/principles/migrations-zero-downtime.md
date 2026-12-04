# Zero-downtime migrations

During a deploy, **two versions of the app run at once**. The migration runs first, while the old version is still serving traffic. Then the new version starts, and only after its health check passes does the old one stop. A migration is safe only if the *old* code keeps working against the *new* schema.

Laravel for Rust migrations are **forward-only**: there is no `down` and no rollback command (see the installed `migrations.md`). You never undo a migration; you write the next one. That fits expand/contract.

## Expand, then contract

Split every breaking schema change into releases that are each safe on their own:

| Release | Schema | Code |
| --- | --- | --- |
| 1. **Expand** | Add the new table, column (nullable or with a default), or index | Old code ignores it |
| 2. **Migrate** | Backfill in batches, in a non-transactional migration | New code writes both old and new, and reads old |
| 3. **Switch** | — | New code reads new and still writes both |
| 4. **Contract** | Drop the old column or table in a *later* release | Nothing references the old shape |

Each row is its own pull request and deploy. Never expand and contract in the same release.

### Example: renaming `posts.excerpt` to `posts.summary`

1. Migration `add_summary_to_posts_table` adds `summary` as nullable. Code writes `excerpt` and `summary`.
2. A non-transactional migration (`&AnyConnection`) backfills `summary = excerpt` in batches of about 1,000 rows, so it never holds one long lock.
3. Code reads `summary`.
4. Several releases later, migration `drop_excerpt_from_posts_table` drops `excerpt`.

## Rules

- **New columns are nullable or have a default.** A `NOT NULL` column without a default breaks the old code's inserts.
- **Never rename or drop a column or table in use.** Use expand/contract instead.
- **Build indexes on large tables online.** In a migration that takes `&AnyConnection` (no transaction), use `table.index(..).online()`, which emits `CREATE INDEX CONCURRENTLY` on Postgres. Drop a failed attempt first with `DROP INDEX CONCURRENTLY IF EXISTS`, because a failed concurrent build leaves an invalid index.
- **Backfill outside the schema transaction**, in batches, and make it idempotent. A non-transactional migration re-runs from the top if it fails partway.
- **Never edit or rename a migration that has run anywhere shared.** Laravel tracks migrations by filename: an edited file won't re-run, and a renamed one runs twice. Before the first deploy, you may edit an unshipped migration and `migrate:fresh` locally.
- **Run `migrate` from exactly one place per deploy.** It takes no distributed lock. On Railway that place is the `web` service's pre-deploy command.

The initial migrations in this repository (`create_tags_table`, `create_posts_table`, `create_post_tag_table`) are pure *expand*: new tables that no running code depends on.

## Own-host runbook

Laravel for Rust compiles to a single binary with the migrations embedded, so a deploy to your own server or VM follows these steps.

**Build** (CI or a build box):

```shell
cargo build --release
npm ci && npm run build
```

**Ship** a release directory next to the previous one:

```text
/srv/app/releases/2026-12-03-1530/
  app                  # target/release/laravel-rust-frictionless-starter, renamed
  public/              # includes public/build from Vite
  resources/views/
/srv/app/shared/storage/   # symlinked into each release
/srv/app/shared/.env       # APP_ENV=production, APP_DEBUG=false, APP_KEY, APP_URL, DATABASE_URL, ...
```

**Release step:** migrate once, from one machine, *before* switching:

```shell
cd /srv/app/releases/2026-12-03-1530
./app migrate --force
```

If this fails, stop. The old release is still serving, and the migration rolled back (Postgres runs each transactional migration in one transaction).

**Switch and restart:**

```shell
ln -sfn /srv/app/releases/2026-12-03-1530 /srv/app/current
systemctl restart app-web          # SIGTERM: stop accepting connections, drain in-flight requests (SERVER_SHUTDOWN_TIMEOUT, 20s default)
./app queue:restart                # workers finish their current job and exit
systemctl restart app-worker       # or let Restart=always bring them back on the new binary
```

For true zero downtime on one host, run two web processes behind a reverse proxy, or use systemd socket activation. Restart them one at a time and wait for `GET /up` to return 200 before restarting the next.

**Scheduler:** one cron entry on one machine:

```cron
* * * * * cd /srv/app/current && ./app schedule:run >> /dev/null 2>&1
```

Tasks that must run once across several machines use `on_one_runner()` with a shared cache store (`CACHE_STORE=database`).

**Rollback:** point `current` back at the previous release and restart. Because migrations are expand-only until the contract release, the previous binary still works against the newer schema.
