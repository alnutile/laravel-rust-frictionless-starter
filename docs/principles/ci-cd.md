# CI/CD

## The rule

**Branch, then pull request, then green CI, then merge, which deploys.** Nobody pushes to `main` directly, and that includes AI agents. `main` is always deployable because everything on it passed the same checks.

## Continuous integration

`.github/workflows/ci.yml` runs on every pull request and on every push to `main`:

| Job | Checks |
| --- | --- |
| **Rust** | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` against a `postgres:18-alpine` service container |
| **Frontend** | `npm ci`, `npm run types:check`, `npm run check` (Vite Plus lint and format), and `npm run build` |
| **Docker image** | Builds the production `Dockerfile`, the same image Railway deploys, so a broken build can't reach `main` |

The test suite needs a live Postgres because `refresh_database()` creates a real, isolated database copy for each test. See [tests.md](tests.md).

Protect `main` in GitHub (**Settings → Branches**): require a pull request, and require the **Rust**, **Frontend**, and **Docker image** checks to pass.

## Continuous deployment

Railway watches `main`. A merge triggers a deploy of every app service (`web`, `worker`, `scheduler`), each built from the same `Dockerfile`:

1. **Build:** a multi-stage Docker build. Vite builds `public/build`, Cargo builds the release binary with the migrations compiled in, and the runtime image is Debian slim containing the binary, `public/`, `resources/views/`, and `storage/`.
2. **Release step:** the `web` service's pre-deploy command, `./app migrate --force`, runs once per deploy before the new version takes traffic. If a migration fails, the deploy stops and the old version keeps serving.
3. **Health check:** Railway waits for `GET /up` to return 200 on the new container, then switches traffic and stops the old one.
4. **Workers and scheduler:** the `worker` (`./app queue:work`) and `scheduler` (`./app schedule:work`) services are replaced with the new build. Old workers get `SIGTERM` and finish their in-flight jobs first.

Because the old version keeps serving while the release step runs, **every migration must be safe for the previous version of the code**. That is the expand/contract discipline in [migrations-zero-downtime.md](migrations-zero-downtime.md).

Setup and settings are in [DEPLOY.md](../../DEPLOY.md).
