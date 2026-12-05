# Laravel Rust Frictionless Starter

A [Laravel for Rust](https://laravel.com/rust/docs) starter template that teaches a way of working, not a vendor. The demo app is a small CMS. Its purpose is to show the habits that make shipping safe:

- **Tests for every behaviour.** HTTP feature tests, plus direct tests for jobs and scheduled work.
- **CI on every pull request.** Formatting, lint, tests against real Postgres, the frontend build, and the production Docker image.
- **Branch, pull request, green CI, merge, deploy.** Nothing is pushed to `main` directly, and merging to `main` deploys.
- **Zero-downtime migrations.** Migrations are forward-only and follow an expand/contract discipline. They run as a separate release step.
- **Queues and a scheduler.** Slow work runs on a worker, and recurring work runs on a schedule. Both are tested without running the worker or the scheduler.
- **Dynamic UI** with Inertia v3, React, TypeScript, and Tailwind v4.

It is the Laravel Rust counterpart to the `supabse-vibecoding-starter`.

## Rule hierarchy

When instructions disagree, this order decides:

1. **The Laravel for Rust docs** for the installed version. They ship inside the crate, and `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints their path. The web version is at https://laravel.com/rust/docs.
2. **The shipped agent skills** in `.agents/skills/` and the conventions in `AGENTS.md`.
3. **This repository's docs** (`docs/principles/`, `DEPLOY.md`).
4. Any task brief.

Never guess a Laravel for Rust API from Laravel PHP or another Rust framework. If the framework can't do something, do the closest thing the docs support and record the gap in [`docs/principles/framework-gaps.md`](docs/principles/framework-gaps.md).

## What the demo does

| Area | Where |
| --- | --- |
| Public home page with published posts and a tag filter (`/?tag=rust`) | `src/http/handlers/posts.rs`, `resources/js/pages/Posts/` |
| Post pages by slug (`/posts/{slug}`). Drafts return 404 to everyone except their author | `PostPolicy::view` in `src/models/post.rs` |
| Log in and out (throttled) | `src/http/handlers/sessions.rs` |
| Authors create, edit, publish, unpublish, and delete **only their own** posts | `src/http/handlers/dashboard/`, `PostPolicy` |
| `AiClient` trait with a deterministic `FakeAiClient` (no API key needed) | `src/services/ai.rs` |
| `TagContentJob` runs when a post is saved without tags; `ExpandDraftJob` writes a draft's body | `src/jobs/mod.rs` |
| `sweep_ai_work` runs every five minutes: expands drafts marked *ready for AI* and tags untagged published posts | `src/console/mod.rs` |
| *Updates* panel at the top of a post: an AI note on what has changed since it was published (`post_updates` table, latest note shown) | `ChangeNote` in `src/models/change_note.rs`, `GeneratePostUpdateJob`, `resources/js/pages/Posts/Show.tsx` |
| `laravel updates:generate` queues a note for each published 2025/2026 post without one (`--dry-run` lists them) | `src/console/updates_generate.rs` |
| Idempotent demo seeder | `database/seeders/mod.rs` |

To switch to a real AI provider, set `AI_PROVIDER=openrouter` and `OPENROUTER_API_KEY` (optionally `OPENROUTER_MODEL`, default `google/gemini-4-neon`) on both `web` and `worker`. `OpenRouterAiClient` in `src/services/ai.rs` calls OpenRouter's chat completions API. `AI_PROVIDER=anthropic` selects a stub that returns an error until it is implemented.

`updates:generate` refuses to queue jobs while the fake provider is selected, because fake notes would show to readers and would also mark those posts as covered. Pass `--allow-fake` to override this locally.

## Principles

- [Tests](docs/principles/tests.md)
- [CI/CD](docs/principles/ci-cd.md)
- [Zero-downtime migrations](docs/principles/migrations-zero-downtime.md), including a runbook for your own host
- [Framework gaps](docs/principles/framework-gaps.md) found while building this starter on the beta

## Getting started

Requirements: Rust (see `rust-version` in `Cargo.toml`), Node 22.18 or newer, and PostgreSQL. The test suite gives every test its own copy of a real Postgres database.

```shell
cp .env.example .env
cargo run -- key:generate

# Postgres must be running at DATABASE_URL (default postgres://postgres@127.0.0.1/laravel)
npm ci
cargo run -- migrate
DEMO_PASSWORD=choose-one cargo run -- db:seed

npm run dev        # web server, queue worker, and Vite, with auto-reload
cargo run -- schedule:work   # in another terminal, to run the scheduler locally
```

Then open http://localhost:8000.

Day-to-day commands:

```shell
cargo test                              # the whole suite (needs Postgres)
cargo clippy --all-targets -- -D warnings
cargo fmt
npm run types:check && npm run check && npm run build
```

## Demo

The live demo runs on Railway (see [DEPLOY.md](DEPLOY.md)). The seeder creates one login:

| Email | Password |
| --- | --- |
| `demo@example.com` | `frictionless-demo` |

**This is a demo password and is public.** Change `DEMO_PASSWORD` and re-seed, or delete the user, before you put anything real in an environment built from this template.

There is no sign-up page, and there never will be. Accounts exist only when the demo seeder or `owner:create` makes them. `owner:create` creates the owner's account (`alfrednutile@gmail.com`) with a random temporary password, which it prints once. It then moves every post the demo author owns to that account. Re-running it is safe because it never resets an existing password. Signed-in users change their password under **Password** (`/settings/password`).

Things to try after logging in:

1. Open **My posts**. Create a draft, tick *ready for AI*, and the scheduled sweep expands its body within five minutes. **Expand with AI** on any draft queues the job immediately.
2. Create a post and leave **Tags** empty. `TagContentJob` tags it from its content.
3. Publish and unpublish a post, then view the home page as a guest. Drafts never appear there.

## The blog content

The public site serves the DailyAI blog imported from [astro-and-zapier-chat](https://github.com/alnutile/astro-and-zapier-chat). `blog:import` reads a local checkout and upserts every post by its filename slug, so the URLs match chat.dailyai.studio and re-running it is safe:

```shell
git clone --depth 1 https://github.com/alnutile/astro-and-zapier-chat /tmp/blog
laravel blog:import /tmp/blog        # or set BLOG_SOURCE_PATH and run `laravel blog:import`
```

Posts belong to the owner account, so run `owner:create` first. Bodies are stored as raw markdown and rendered to HTML on the server with the `markdown` crate (raw HTML in a body is escaped). The source repo's `public/images` tree lives in `public/images`, so cover and body images resolve at `/images/...`. Imported posts are marked as already AI-tagged, so the scheduled sweep never re-tags real posts.

## Image uploads

The post editor has an **Upload cover** button, which sets `cover_image`, and an **Insert image** button, which drops `![](url)` into the body at the cursor. Both buttons post to `POST /dashboard/uploads`. That route requires a signed-in user and accepts only JPEG, PNG, GIF, or WebP files of 5 MB or less. It checks the file's contents, not its name. Files go to the framework's `s3` disk under `uploads/` and are served publicly at `/uploads/<file>` by the app, so the bucket itself can stay private.

Railway's container disk is wiped on every deploy, so nothing is written to local disk. Until `AWS_BUCKET` is set, uploads are off: the editor shows a notice, and the upload route answers `422` with "Uploads are off until a storage bucket is configured." Tests use `storage::fake("s3")`.

## Using this as a template

On GitHub, click **Use this template**. Then:

1. Rename the package in `Cargo.toml`. Keep `[lib] name = "app"`.
2. Create your Railway project by following [DEPLOY.md](DEPLOY.md).
3. Protect `main`: require the CI checks and a pull request.

## License

MIT.
