# Industrial IoT Distributed Platform

## Local CI-equivalent checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

docker compose config --quiet
sqlx migrate run --source migrations
sqlx migrate info --source migrations

cd frontend
pnpm install --frozen-lockfile
pnpm run check:shadcn
pnpm run lint
pnpm run test
pnpm run build
pnpm exec playwright install chromium
pnpm run test:e2e
```

Run the SQLx commands against a disposable local PostgreSQL database. Do not reuse production credentials or the CI password outside an isolated environment.

## Dashboard

```powershell
cd frontend
pnpm install --frozen-lockfile
pnpm run dev
```

## Local infrastructure

The Compose stack is for local development only. It uses documented, non-production example values and must not be reused for production credentials or network exposure.

```powershell
Copy-Item .env.example .env
docker compose config --quiet
docker compose up --build --wait
```

The application services wait for PostgreSQL and NATS to become healthy. PostgreSQL and NATS data are retained in named volumes; stop and remove the local prototype with:

```powershell
docker compose down
docker compose down --volumes
```

Local endpoints:
- Central: `http://127.0.0.1:8080/health` and `/ready`
- Edge: `http://127.0.0.1:8081/health` and `/ready`
- Device: `http://127.0.0.1:8082/health` and `/ready`
- NATS monitoring: `http://127.0.0.1:8222/healthz`

## Production-readiness wiring

Compose is a local development and CI reference, not a production deployment definition.

- **Health:** `/health` reports process liveness. `/ready` is the dependency-aware readiness contract used by local Compose healthchecks and CI smoke checks.
- **Readiness:** deployers must gate traffic on `/ready` and stop routing from an instance that cannot recover readiness before restart thresholds expire.
- **Logging:** Rust services emit tracing to stdout or stderr. Set `RUST_LOG` per service for filtering; retain correlation IDs, tenant/site/resource IDs, replay/ACK counts, and outcomes without credentials or payload secrets. Central, Edge, and Device are each exposed through `RUST_LOG_CENTRAL`, `RUST_LOG_EDGE`, and `RUST_LOG_DEVICE` Compose overrides.
- **Metrics:** application `/metrics` endpoints and Prometheus service discovery are release wiring work, not claims of an existing implementation. Scrape targets must carry service and deployment labels and must not expose secrets.
- **Traces:** OTLP exports are not enabled by the Rust runtimes yet. A deployment setting `OTEL_EXPORTER_OTLP_ENDPOINT` is not sufficient until tracing dependencies, propagators, sampling, and resource attributes are wired and tested.

CI configures no production credentials. It validates Compose syntax and profiles, builds the Rust images, starts the local stack, and checks all three `/ready` endpoints. Runbooks for operational procedures are in `docs/runbooks/`.

## Runtime images and residual risk

The Central, Edge, and Device Dockerfiles use `rust:1.92` only in the build stage and `debian:bookworm-slim` for the runtime. Runtime packages are limited to CA certificates and curl, because Compose uses curl for readiness probes. Processes run as a non-root `app` user.

Scanner findings must be treated as build-input findings until a local or CI image scan is attached to a specific image digest. As of this change, no scanner result is recorded; Debian package and transitive dependency findings are residual risks to evaluate with a pinned image and application dependency scan before production approval.
