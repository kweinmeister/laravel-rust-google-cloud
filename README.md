# laravel-rust-google-cloud

A reference API built with [Laravel for Rust](https://laravel.com/rust) and the official Google Cloud Rust SDK ([`google-cloud-aiplatform-v1`](https://docs.rs/google-cloud-aiplatform-v1)) for Cloud Run, PostgreSQL / [AlloyDB Express](https://docs.cloud.google.com/alloydb/docs/express-overview), and Gemini. It uses an asynchronous support ticket triage workflow as the worked example: tickets are stored as `pending` and classified in a background job into strongly typed Rust enums (`priority`, `category`) plus a one-sentence `summary`.

**Status:** Reference sample (Apache-2.0, Rust `1.99+` / Edition `2024`). Intended as a compact, production-patterned starting point—not a full helpdesk product.

## Quickstart

Run the full test suite locally with zero Google Cloud credentials (uses `FakeTriager` and in-memory SQLite):

```bash
cargo test
```

Run the API and queue worker locally against SQLite and live Gemini via [Application Default Credentials](https://docs.cloud.google.com/docs/authentication/application-default-credentials) (ADC):

```bash
gcloud auth application-default login

cp .env.example .env
# Set GOOGLE_CLOUD_PROJECT in .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve
```

In a second terminal, process queued `TriageTicket` jobs:

```bash
cargo run -- queue:work
```

## Design & Non-Goals

- **Compile-time input & auth guards:** Mutating endpoints (`StoreTicket`, `RegisterUser`) use `#[laravel::input(fills = ...)]`, preventing mass assignment and enforcing explicit authorization (`#[validate(authenticated)]` / `#[validate(anyone)]`) at compile time.
- **Per-user isolation & API hardening:** `TicketPolicy::view` returns `404` (`Access::deny_as_not_found()`) for other users' tickets. Session routes use `EncryptCookies`, `StartSession`, `PreventRequestForgery`, and per-route `Throttle` limits.
- **Strict LLM type boundary & retries:** `GeminiTriager` calls `google-cloud-aiplatform-v1` with `default-features = false` and `features = ["default-rustls-provider", "prediction-service"]` (skipping 33 unused AI Platform service clients). Responses deserialize into `TriageDecision` with `#[serde(deny_unknown_fields)]`: invalid/hallucinated outputs route to `needs_review`; transient provider errors retry (`tries = 3`, backoff `10s`/`1m`, timeout `60s`) before `TriageTicket::failed` routes them to `needs_review`.
- **Single-binary portability:** Enables both `database-sqlite` (local/tests) and `database-postgres` (PostgreSQL / [AlloyDB Express](https://docs.cloud.google.com/alloydb/docs/express-overview)), embeds Rust migrations into the binary with `laravel::db::migrations!`, and enforces `[lints.rust] unsafe_code = "forbid"`.

**What this repo deliberately skips:** No frontend UI, no multi-tenant organizations, and no stateless bearer-token guard (uses encrypted session cookies). If you only need enum classification without a generated text summary, consider the [Gemini Decisions API](https://aistudio.google.com/docs/decisions-api) (`gemini-decision-1`) instead of `generate_content`.

## API & Configuration

### Endpoints

| Method | Path                    | Auth            | Rate Limit          | Description                                                       |
| ------ | ----------------------- | --------------- | ------------------- | ----------------------------------------------------------------- |
| `GET`  | `/up`                   | Public          | —                   | Health check                                                      |
| `POST` | `/api/register`         | Public          | `10/min`            | Register a user (`name`, `email`, `password`) and start a session |
| `POST` | `/api/tickets`          | Session         | `30/min` (per user) | Create a `pending` ticket (`subject`, `body`) and enqueue triage  |
| `GET`  | `/api/tickets/{ticket}` | Session (owner) | —                   | Fetch a ticket owned by the authenticated user                    |

### Environment Variables

| Variable                | Required | Default                             | Description                                                       |
| ----------------------- | -------- | ----------------------------------- | ----------------------------------------------------------------- |
| `APP_KEY`               | Yes      | —                                   | Encryption key for session cookies (`cargo run -- key:generate`)  |
| `APP_URL`               | Prod     | `http://localhost:8000`             | Public service URL (checked by `TrustHosts` in production)        |
| `GOOGLE_CLOUD_PROJECT`  | Yes      | —                                   | GCP project ID for Gemini requests                                |
| `GOOGLE_CLOUD_LOCATION` | No       | `global`                            | Gemini endpoint location (`global` or region, e.g. `us-central1`) |
| `GEMINI_MODEL`          | No       | `gemini-4-hydrogen`                 | Gemini model ID                                                   |
| `DB_CONNECTION`         | No       | `sqlite`                            | `sqlite` or `postgres`                                            |
| `DATABASE_URL`          | Yes      | `sqlite://database/database.sqlite` | Database connection URL                                           |

Authentication to Google Cloud uses ADC exclusively—no API keys or service account JSON files.

## Testing & Linting

```bash
# Unit & HTTP feature tests (20 tests, offline)
cargo test

# Opt-in live Gemini integration test (requires ADC + GOOGLE_CLOUD_PROJECT)
cargo test --test triage_ticket_job -- --ignored --nocapture

# Strict linting & formatting (matches .github/workflows/ci.yml)
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo fmt --check
```

## Deploy to Cloud Run

The multi-stage `Dockerfile` builds the release binary on `rust:1.100-slim` (Debian Trixie) and copies only the executable into `debian:trixie-slim` (matching glibc) with `ca-certificates` and a non-root user.

Build locally or with Cloud Build (`.gcloudignore` reuses `.dockerignore`):

```bash
docker build -t laravel-rust-google-cloud .

# Or build in Google Cloud Build with BuildKit enabled:
gcloud builds submit \
  --config cloudbuild.yaml \
  --substitutions=_IMAGE=<REGION>-docker.pkg.dev/<PROJECT>/<REPO>/laravel-rust-google-cloud:latest .
```

Production checklist:

1. **IAM:** Grant the Cloud Run runtime service account `roles/aiplatform.user` for keyless ADC access to Gemini.
2. **Database:** Set `DB_CONNECTION=postgres` and store `DATABASE_URL` (e.g. `postgres://postgres:<PASSWORD>@<HOST>:5432/postgres?sslmode=require` for AlloyDB Express) in Secret Manager; use Private Service Connect or the AlloyDB Auth Proxy for private networking.
3. **Host & proxies:** Set `APP_URL` to your Cloud Run service URL for `TrustHosts` (`trust_proxies(["*"])` is configured in `src/app.rs` for Cloud Run's load balancer).
4. **Migrations & worker:** Run `laravel-rust-google-cloud migrate --force` once per release (e.g. via a Cloud Run Job) rather than on container startup, and run `laravel-rust-google-cloud queue:work` to process queued triage jobs.

> Project conventions and Google Cloud / Laravel Rust rules for AI coding agents live in [AGENTS.md](AGENTS.md) and [.agents/rules/google-cloud-laravel-rust.md](.agents/rules/google-cloud-laravel-rust.md).

## License

Apache-2.0 — see [LICENSE.md](LICENSE.md) and [NOTICE](NOTICE).
