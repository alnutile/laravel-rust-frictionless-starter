# Deploying to Railway

The app runs on Railway as **three services built from one `Dockerfile`**, plus Railway Postgres:

| Service | Start command | Pre-deploy (release step) | Health check | Restart policy |
| --- | --- | --- | --- | --- |
| `web` | `./app` | `./app migrate --force` (demo deployment: `sh -c "./app migrate --force && ./app db:seed demo --force"`) | `GET /up` (120s) | On failure (5 retries) |
| `worker` | `./app queue:work` | — | — | Always |
| `scheduler` | `./app schedule:work` | — | — | Always |
| `Postgres` | Railway template | — | — | — |

Merging to `main` deploys all three app services. For why migrations run as a separate release step, see [docs/principles/ci-cd.md](docs/principles/ci-cd.md) and [docs/principles/migrations-zero-downtime.md](docs/principles/migrations-zero-downtime.md).

## Why three services

- The **queue worker** is a long-running process (`queue:work`) and must restart on every deploy so it runs the new binary.
- The **scheduler** needs `schedule:run` every minute. Railway cron services run at most every 5 minutes, so the scheduler runs as its own long-lived service with `schedule:work`, the framework's built-in loop that calls `schedule:run` at the start of each minute.
- Only `web` runs migrations and only `web` has a health check. Workers don't listen on a port.

All three share `CACHE_STORE=database`, so `without_overlapping` locks and `queue:restart` signals are coordinated across services.

## First-time setup

The project in this repository was created with the Railway CLI (v5.6) and its GraphQL API. To recreate it for your own copy:

```shell
railway login
railway init --name <project-name>        # Railway caps names at 32 characters
railway add --database postgres
railway add --service web
railway add --service worker
railway add --service scheduler
railway domain --service web              # prints https://<something>.up.railway.app
```

### Variables

Set these on **all three** app services. Generate the key with `cargo run -- key:generate --show`, and use a different key for each environment.

```ini
APP_NAME="Frictionless Starter"
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://<your web domain>
DB_CONNECTION=postgres
DATABASE_URL=${{Postgres.DATABASE_URL}}
LOG_CHANNEL=stderr
LOG_LEVEL=info
SESSION_DRIVER=database
CACHE_STORE=database
QUEUE_CONNECTION=database
AI_PROVIDER=fake             # or openrouter, with OPENROUTER_API_KEY (and optionally OPENROUTER_MODEL) on web AND worker
BROADCAST_CONNECTION=log
MAIL_MAILER=log
INERTIA_SSR=false
```

`web` also needs:

```ini
PORT=8000                    # Railway routes traffic to $PORT; the image sets SERVER_PORT=8000 and SERVER_HOST=0.0.0.0
DEMO_PASSWORD=frictionless-demo   # demo only, see below
```

For example:

```shell
railway variable set APP_ENV=production APP_DEBUG=false ... --service web --skip-deploys
```

`APP_URL` matters: in production, Laravel answers only requests for the `APP_URL` host and returns `400` for any other `Host`. `/up` runs before that check, so Railway's health check passes regardless.

The app also serves the hosts listed in `trust_hosts` in `src/app.rs`. That list replaces the `APP_URL` default, so a new custom domain needs an entry there before it will answer. The canonical host is `https://chat.dailyai.studio`. `dailyai.studio` and `www.dailyai.studio` 301-redirect to it (see the `domain` groups in `src/routes/web.rs`), and the Railway URL keeps working.

### Service settings

Set these in the dashboard (**Service → Settings**) or through Railway's GraphQL API (`serviceInstanceUpdate`):

- **All app services:** Dockerfile path `Dockerfile`, and **Source** set to this GitHub repo, branch `main`.
- **web:** start command `./app`, pre-deploy command `./app migrate --force`, health check path `/up`.
- **worker:** start command `./app queue:work`.
- **scheduler:** start command `./app schedule:work`.

Turn on **Wait for CI** for each service so Railway deploys only commits whose GitHub checks passed.

Connect the source from the CLI:

```shell
railway service source connect --repo <owner>/<repo> --branch main --service web
```

Repeat for `worker` and `scheduler`.

### Seed the demo content

The demo seeder (`database/seeders/mod.rs`) is idempotent: it uses `first_or_create` and skips posts that already exist. In the **demo deployment only**, it runs in `web`'s pre-deploy step after migrations:

```text
sh -c "./app migrate --force && ./app db:seed demo --force"
```

Railway runs the pre-deploy command without a shell, so chaining commands needs `sh -c`. A real app built from this template should keep only `./app migrate --force` and drop `DEMO_PASSWORD`.

To seed once by hand instead, register an SSH key with Railway (`railway ssh keys github`) and run:

```shell
railway ssh --service web -- ./app db:seed demo --force
```

Note that **Redeploy** in Railway reuses the previous deployment's settings. A changed start or pre-deploy command takes effect only on the next fresh deploy, such as a merge to `main` or `railway up`.

## Demo login

| Email | Password |
| --- | --- |
| `demo@example.com` | `frictionless-demo` |

**This is a clearly labelled, public demo password.** It exists only because this deployment is a demo. In any real environment, set a different `DEMO_PASSWORD` before seeding, or don't run the demo seeder.

## Owner account

There is no public sign-up. Create the owner's account once, after the demo seeder has run:

```shell
railway ssh --service web -- ./app owner:create
```

It prints a temporary password **once**. Keep it out of git, and change it at `/settings/password` after logging in. The command also moves every post owned by `demo@example.com` to the owner. Re-running it never resets the password, so it's safe. `blog:import` assigns posts to the owner, so run `owner:create` before the first import.

## Image storage

Uploads go to the framework's built-in `s3` disk, which it configures from these variables on **`web`**:

| Variable | Value |
| --- | --- |
| `AWS_BUCKET` | Bucket name. Uploads stay off while this is empty. |
| `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY` | The bucket's S3 credentials |
| `AWS_ENDPOINT` | The S3 endpoint for a non-AWS provider, such as Railway Buckets, Cloudflare R2, or MinIO |
| `AWS_DEFAULT_REGION` | The provider's region (defaults to `us-east-1`) |
| `AWS_USE_PATH_STYLE_ENDPOINT` | `true` only if the provider needs path-style URLs (MinIO does) |

The app serves the files itself at `/uploads/<file>`, so the bucket can stay private and `AWS_URL` isn't needed. To use a Railway bucket:

```shell
railway bucket create dailyai-uploads --region iad
railway bucket credentials --bucket dailyai-uploads --json   # bucket name, endpoint, region, keys
railway variable set AWS_BUCKET=... AWS_ACCESS_KEY_ID=... AWS_SECRET_ACCESS_KEY=... AWS_ENDPOINT=... AWS_DEFAULT_REGION=... --service web
```

## Importing the blog into production

The importer needs only a local checkout; production never fetches GitHub. The Postgres service has no public proxy, so the posts are streamed into the running `web` container over `railway ssh` and imported there:

```shell
git clone --depth 1 https://github.com/alnutile/astro-and-zapier-chat /tmp/blog
tar -czf /tmp/blog-posts.tgz -C /tmp/blog src/content/posts

# One-time: register a key (`railway ssh keys add`) and accept the host key...
railway ssh config --service web --path /tmp/railway-ssh
ssh -F /tmp/railway-ssh -o StrictHostKeyChecking=accept-new railway-web \
  'rm -rf /tmp/blog && mkdir -p /tmp/blog && tar -xz -C /tmp/blog && ./app blog:import /tmp/blog' < /tmp/blog-posts.tgz
```

It upserts by slug, so re-running it after new posts land in the source repo is safe. Images aren't part of the import: they ship in the Docker image from `public/images`.

## Day-to-day

- **Deploy:** merge a green pull request to `main`.
- **Logs:** `railway logs --service web` (or `worker`, `scheduler`).
- **Run a command in production:** `railway ssh --service web -- ./app <command>`, for example `migrate:status`, `schedule:list`, or `queue:failed`.
- **Roll back:** use **Redeploy** on a previous deployment in the dashboard. This is safe because migrations are expand-only until a later contract release.

## Verifying a deploy

```shell
curl -s -o /dev/null -w '%{http_code}\n' https://<domain>/up                            # 200
curl -s -o /dev/null -w '%{http_code}\n' https://<domain>/                              # 200
curl -s -o /dev/null -w '%{http_code}\n' https://<domain>/posts/tests-are-the-contract  # 200
```
