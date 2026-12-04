# Framework gaps and decisions

This starter was built on **Laravel for Rust 0.2.0** (beta), following the bundled docs and `.agents/skills`. Where the brief asked for something the framework doesn't do directly, the idiomatic alternative is recorded below. Nothing here works around the framework.

## Framework (Laravel for Rust 0.2.0)

| Topic | What we found | What we did |
| --- | --- | --- |
| **Auth pages** | The skeleton registers the session guard but ships no login, registration, or logout routes. The docs leave these to the app. | Wrote `sessions::{create, store, destroy}` from `authentication.md`, with throttling via `rate_limit`. No registration page: the demo uses a seeded user. |
| **Tests need a live database server** | `refresh_database()` creates real per-test database copies, so there's no in-memory mode for Postgres. | Local runs use Postgres; CI uses a `postgres:18-alpine` service. SQLite is supported, but production runs Postgres, so tests do too. |
| **Scheduler process** | The scheduler is `schedule:run` every minute (cron) or `schedule:work` (a long-running loop). No in-process scheduler runs alongside the HTTP server. Ticks exist, but they run in *every* server and worker process. | A dedicated Railway `scheduler` service runs `schedule:work`. |
| **Unique slugs** | A `creating` hook can query the database, so slugs are made unique there. Two concurrent creates with the same title can still race, and the second insert hits the `posts_slug_unique` index. | Accepted for the demo; the unique index guarantees integrity. A production app might retry on `db::is_unique_violation`. |
| **`laravel::now()` returns `ZonedDateTime`** | `Option<Timestamp>` fields need `laravel::now().timestamp()` when the value isn't going straight into `create!`/`update!`. | Minor ergonomics; noted. |
| **Trait-object services** | `Inject<dyn Trait>` requires the `async-trait` crate, as `container.md` documents. | Added `async-trait`; `AiClient` is registered with `singleton_as`. |
| **Markdown** | No built-in Markdown rendering for post bodies. | Bodies are plain text, split into paragraphs on blank lines in React. |
| **`PORT`** | The server reads `SERVER_HOST`/`SERVER_PORT`, not the `PORT` many platforms inject (Laravel Cloud is auto-detected). | The image sets `SERVER_PORT=8000`; Railway's `PORT` is set to `8000` to match. |

## Platform (Railway)

| Topic | What we found | What we did |
| --- | --- | --- |
| **Project name length** | Railway caps project names at 32 characters, and `laravel-rust-frictionless-starter` has 33. | The Railway project is named `laravel-rust-frictionless`. |
| **Per-service settings** | `railway.toml` applies to every service built from the repo, but web, worker, and scheduler need different start commands, and only web should have a health check and a pre-deploy migration. Railway's newer `.railway/railway.ts` infrastructure-as-code needs an extra TypeScript SDK package. | Settings are applied per service through the CLI and GraphQL API, and documented in `DEPLOY.md`. |
| **Cron minimum** | Railway cron services run at most every 5 minutes and must exit. | `scheduler` runs `schedule:work` as a long-lived service instead. |
| **Pre-deploy is not a shell** | Railway runs the pre-deploy command without a shell, so `a && b` passes `&&` as an argument. | Chain commands with `sh -c "..."`. |
| **Redeploy reuses old settings** | `railway redeploy` keeps the previous deployment's settings snapshot. | Settings changes ship with the next fresh deploy (a merge to `main`). |
| **No `railway ssh` without a key** | One-off commands such as seeding need an SSH key registered on the account. | The demo seeds in the pre-deploy step instead (idempotent). See `DEPLOY.md`. |
