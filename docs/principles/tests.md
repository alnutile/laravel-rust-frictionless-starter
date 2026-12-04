# Tests

A behaviour is done when a test proves it. Every pull request runs the whole suite, and nothing merges to `main` while it is red.

## What we test, and how

This follows the shipped `testing-laravel-rust-apps` skill and the installed `testing.md` guide.

| Kind | Style | Example |
| --- | --- | --- |
| HTTP behaviour | Real requests through `app.get` / `app.post` / `app.put` / `app.delete`, asserting the response, the Inertia page, and the database | `tests/public_posts.rs`, `tests/dashboard_posts.rs` |
| Authorization | Each protected endpoint gets an owner test, a non-owner test (404, so records don't leak), and a guest test (redirect to `/login`) | `tests/dashboard_posts.rs`, `tests/post_publications.rs` |
| Dispatch | `queue::fake()` to assert *that* work was queued, without running it | `posts_saved_without_tags_are_queued_for_ai_tagging` |
| Jobs | `app.job(Job { .. })` runs one attempt directly, then the test asserts its effects | `tests/ai_jobs.rs` |
| Scheduled work | The schedule points at a plain `pub async fn`, and the test calls it directly. Tests never run `schedule:run` | `tests/scheduling.rs` |
| Seeders | `app.seed(seeders::demo)` in an isolated test database | `tests/seeding.rs` |

Rules of thumb:

- **Test the app, not the framework.** Don't test routing, built-in validation rules, or the queue worker itself.
- **Use factories with named states** (`Post::factory().published()`, `.ready_for_ai()`) so each test shows the data it depends on.
- **Never hard-code IDs.** Each test runs in a rolled-back transaction, and sequences keep counting across tests.
- **Keep external services behind a trait** and use the fake in tests. `FakeAiClient` is deterministic, so tests can assert exact tags and text.
- **Bind fakes to a name** (`let queue = queue::fake();`). `let _ = queue::fake();` drops the guard immediately.

## The test database

`src/testing.rs` enables `refresh_database()`. Laravel migrates a template database once, gives each parallel test its own numbered copy, and rolls every test back. Tests therefore need a real PostgreSQL server at `DATABASE_URL`, with permission to create databases:

- **Locally:** any Postgres works. For example, `brew install postgresql@17 && brew services start postgresql@17`, then `createuser -s postgres`.
- **CI:** a `postgres:18-alpine` service container. See [ci-cd.md](ci-cd.md).

The suite does not use SQLite in place of Postgres. Production runs Postgres, so tests run Postgres. The `enumeration` column, timestamp precision, and case-sensitive text comparisons all behave like production.

## Running

```shell
cargo test                 # everything
cargo test dashboard       # tests whose names contain "dashboard"
cargo test --test ai_jobs  # one file
```
