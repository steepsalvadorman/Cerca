# Cerca — backend

Rust API (axum + sqlx + Postgres) for the Cerca marketplace. Hexagonal
architecture, one folder per feature under `src/features/`, each split
into `domain` / `application` / `infrastructure` / `interfaces`.

## Running locally

```bash
docker compose up -d          # Postgres on :5433 (see ../docker-compose.yml)
cp .env.example .env          # then fill in DATABASE_URL and JWT_SECRET
cargo run
```

Migrations in `migrations/` run automatically at startup, so a fresh
database is ready after the first boot.

Migrations describe the schema only. Demo data (4 technicians, 1 client,
their profiles and teams) lives in `seeds/demo.sql` and is **opt-in**:

```bash
cargo run --bin seed           # load the demo fixture
```

It used to be part of migration 0002, which meant five accounts sharing the
hash of `password123` — and `password123` itself, in this file — existed in
**every** environment, production included. Two things changed:

* the seed block in migration 0002 is neutralised by migration 0011, which
  nulls those password hashes; and
* every demo account in `seeds/demo.sql` ships with a **NULL** password, so
  the fixture makes the app browsable without carrying a usable credential.

To sign in as a demo user locally, give it a password you choose:

```bash
cargo run --bin seed -- --hash 'my-local-password'
# then: UPDATE users SET password_hash = '<that hash>' WHERE email = 'client@cerca.com';
```

`APP_ENV=production` makes the server refuse to boot while any account still
carries the old public hash.

```bash
cargo test                    # needs the Postgres above running
```

Tests use `#[sqlx::test]`, which creates a throwaway database per test —
they never touch your development data.

## Environment variables

| Variable | Required | Notes |
|---|---|---|
| `DATABASE_URL` | yes | Server refuses to start without it |
| `JWT_SECRET` | yes | Changing it invalidates every existing session |
| `APP_ENV` | no | Set to `production` to enable the deployment guards (today: refuse to boot while a publicly-known demo password hash is still in the database) |
| `PORT` | no | Defaults to 8080, which is the `internal_port` in `fly.toml` |
| `RUST_LOG` | no | Defaults to `backend=debug,tower_http=debug` |
| `CORS_ALLOWED_ORIGINS` | no | Comma-separated. Empty = no browser may call the API cross-origin, which is correct for a mobile-only client |
| `S3_*` | no | Document uploads answer 503 until these are set; everything else works |
| `GOOGLE_CLIENT_IDS` | no | Comma-separated OAuth client ids allowed in a Google ID token's `aud`. `/auth/google` answers 503 until set; everything else works |
| `FCM_SERVICE_ACCOUNT_JSON` | no (required in production) | The whole Firebase service account key file (Firebase console → Project settings → Service accounts → Generate new private key). Unset means push notifications are off; set but invalid stops the server at startup |
| `RESEND_API_KEY`, `EMAIL_FROM` | no (required in production) | Resend key and a sender on a verified domain. Password reset, email verification and complaint copies. Unset in development: emails are written to the log; in production the server refuses to start |
| `COMPLAINTS_INBOX` | no (required in production) | Team inbox that receives every Libro de Reclamaciones sheet |
| `REPORTS_INBOX` | no | Team inbox for "Reportar un problema". Falls back to `COMPLAINTS_INBOX` |
| `CULQI_WEBHOOK_SECRET` | no (required in production) | The `?token=` of the webhook URL set in the Culqi panel (`https://<app>.fly.dev/webhooks/culqi?token=…`). The webhook reads every charge back from Culqi, so it is safe without it, but then anyone can make the server call Culqi |
| `PAYMENTS_MODE` | no | `culqi` charges for real and needs `CULQI_SECRET_KEY` and `CULQI_PUBLIC_KEY`. `fake` simulates every charge (dev only: the server **refuses to boot** with it under `APP_ENV=production`). Unset means payments answer 503 |
| `CULQI_SECRET_KEY`, `CULQI_PUBLIC_KEY` | with `culqi` | From the Culqi panel. Test keys (`sk_test_…`) are refused in production |
| `TRUSTED_PROXY_HOPS` | no | Proxies in front of the server that append to `X-Forwarded-For`. Fly.io: `1`. `0` (default) trusts no forwarded header |

## Deploying

Production runs on **Fly.io** (region `gru`, São Paulo — the closest to
Lima) with the database and documents on **Supabase**. Configuration is
`fly.toml` in this folder; `../.github/workflows/deploy-backend.yml`
deploys on every push to `main` that touches `backend/**`, after the test
suite passes.

### 1. Database — Supabase Postgres

The API uses standard Postgres through `sqlx`, so Supabase is used as the
managed database without adding its SDK to Flutter or exposing database
credentials in the mobile app.

1. Create a Supabase project in **South America (São Paulo), `sa-east-1`**,
   next to the Fly region. Keep its database password somewhere safe.
2. In the project dashboard, select **Connect → Session pooler**.
3. Copy the port `5432` connection string and replace `[YOUR-PASSWORD]`.
4. Add `?sslmode=require` if the copied URL does not already specify SSL.

Do not use Transaction pooler on port `6543`: it does not support prepared
statements. On first startup the API applies every file in
`backend/migrations/` automatically.

Pointing `DATABASE_URL` at a new database starts it empty. The schema
migrates automatically; existing users and jobs do not (use `pg_dump` and
restore first if they matter).

### 2. Document storage — Supabase Storage

Any S3-compatible provider works (R2, Backblaze B2, MinIO, AWS); only
these variables change.

1. Storage → new bucket, **private** (these are identity documents —
   never make this bucket public).
2. Project Settings → Storage → S3 access keys → generate one.
3. Note the endpoint (`https://<project-ref>.supabase.co/storage/v1/s3`),
   the region, the key pair and the bucket name for step 3 below.

The API only ever *signs* URLs — file bytes go straight from the
technician's device to the bucket and never through this server.

Note: a free Supabase project pauses after about a week without
activity and needs to be resumed from the dashboard. With real users,
use a paid project.

### 3. Fly.io — first time

Install `flyctl` (https://fly.io/docs/flyctl/install/) and sign in with
`fly auth login`. Then, from this folder:

```bash
# Fly app names are global: pick one that is free, e.g. cerca-api-pe.
fly apps create <app-name>

fly secrets set --app <app-name> --stage \
  DATABASE_URL='postgres://…pooler.supabase.com:5432/postgres?sslmode=require' \
  JWT_SECRET="$(openssl rand -base64 48)" \
  GOOGLE_CLIENT_IDS='<android-client-id>,<web-client-id>' \
  CULQI_SECRET_KEY='sk_live_…' \
  CULQI_PUBLIC_KEY='pk_live_…' \
  S3_ENDPOINT='https://<project-ref>.supabase.co/storage/v1/s3' \
  S3_REGION='sa-east-1' \
  S3_ACCESS_KEY_ID='…' \
  S3_SECRET_ACCESS_KEY='…' \
  S3_BUCKET='<bucket>' \
  FCM_SERVICE_ACCOUNT_JSON="$(cat firebase-service-account.json)" \
  RESEND_API_KEY='re_…' \
  EMAIL_FROM='Cerca <no-responder@tu-dominio.pe>' \
  COMPLAINTS_INBOX='reclamos@tu-dominio.pe' \
  CULQI_WEBHOOK_SECRET="$(openssl rand -hex 24)"

fly deploy --app <app-name>
fly scale count 1 --app <app-name>   # exactly one machine, see fly.toml
curl https://<app-name>.fly.dev/health   # → ok
```

`JWT_SECRET` must stay the same across deploys: changing it signs everyone
out. The secrets the deploy workflow insists on are the
`# secret (required)` lines at the bottom of `fly.toml`.

**Before Culqi approves the merchant account.** Production refuses to boot
without live Culqi keys, which is intended. To test with real devices in the
meantime, use a separate staging app with simulated payments, overriding
the production values of `fly.toml` at deploy time (the server only accepts
`fake` when `APP_ENV` is not `production`):

```bash
fly apps create <staging-app>
fly secrets set --app <staging-app> DATABASE_URL=… JWT_SECRET=… S3_…=…
fly deploy --app <staging-app> --env APP_ENV=staging --env PAYMENTS_MODE=fake
fly scale count 1 --app <staging-app>
```

Use a separate Supabase project for staging so test data never mixes with
real users.

### 4. Automatic deploys from GitHub

1. `fly tokens create deploy --app <app-name>` and copy the token.
2. GitHub → Settings → Environments → **New environment** `production`.
   Under *Deployment branches*, allow only `main`. Add the secret
   `FLY_API_TOKEN` with the token.
3. GitHub → Settings → Secrets and variables → Actions → **Variables** →
   `FLY_APP_NAME` = `<app-name>`.

From then on, every push to `main` that touches `backend/**` runs the
tests, checks the required secrets exist on the app, deploys and calls
`/health`. Without `FLY_APP_NAME` the deploy job is skipped, not failed.

### 5. Operating it

```bash
fly logs --app <app-name>
# Review a technician's documents in Supabase Storage, then:
fly ssh console --app <app-name> -C "/app/verify_technician --list"
fly ssh console --app <app-name> -C "/app/verify_technician --profile-id 12"

# Reports and suspensions (MVP-13)
fly ssh console --app <app-name> -C "/app/admin reports"
fly ssh console --app <app-name> -C "/app/admin suspend <user-id|email> --reason 'Reporte #3: …'"
fly ssh console --app <app-name> -C "/app/admin resolve 3 --note 'Suspendido'"
fly ssh console --app <app-name> -C "/app/admin unsuspend <user-id|email>"

# Credit purchases Culqi left pending (MVP-16). The webhook and a sweep
# every 10 minutes settle most of them on their own; these are the rest.
fly ssh console --app <app-name> -C "/app/admin purchases"
fly ssh console --app <app-name> -C "/app/admin purchase-paid <purchase-id> --charge chr_live_…"
fly ssh console --app <app-name> -C "/app/admin purchase-failed <purchase-id> --reason 'No se realizó el cobro'"
```

**Culqi webhook.** In the Culqi panel → Eventos → Webhook, add
`https://<app-name>.fly.dev/webhooks/culqi?token=<CULQI_WEBHOOK_SECRET>` for
the charge events (`charge.creation.succeeded`). Culqi does not sign its
webhooks, so the server treats each one as a hint: it reads the charge back
from Culqi with the secret key and credits the purchase only if Culqi says
the charge succeeded, for that purchase, amount and currency.

### Pointing the app at it

The Flutter client defaults to `http://10.0.2.2:8080` (the Android
emulator's alias for the host). For a deployed backend:

```bash
flutter run --dart-define=API_BASE_URL=https://<app-name>.fly.dev
```
