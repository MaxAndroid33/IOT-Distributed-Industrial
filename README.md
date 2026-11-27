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
- Central: `http://127.0.0.1:8080/health`
- Edge: `http://127.0.0.1:8081/health`
- Device: `http://127.0.0.1:8082/health`
- NATS monitoring: `http://127.0.0.1:8222/healthz`
