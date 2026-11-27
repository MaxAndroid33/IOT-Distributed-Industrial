# Local Reliability and Observability

This directory contains development-only reliability and observability configuration. The values are non-production examples and must not be reused for credentials or network exposure.

## Reliability profile

Start the independent Edge B and Toxiproxy:

```powershell
docker compose --profile reliability up --build --wait
```

Endpoints:

- Edge A: `http://127.0.0.1:8081/health`
- Edge B direct: `http://127.0.0.1:8084/health`
- Edge B via Toxiproxy: `http://127.0.0.1:8083/health`
- Toxiproxy API: `http://127.0.0.1:8474`

Use the Toxiproxy API to add latency or connection failures only to the local Edge B proxy. Remove named volumes after destructive recovery tests.

## Observability profile

Start the local collection stack:

```powershell
docker compose --profile observability up --build --wait
```

Endpoints:

- Prometheus: `http://127.0.0.1:9090`
- Grafana: `http://127.0.0.1:3001`
- Loki: `http://127.0.0.1:3100`
- OTLP collector: `127.0.0.1:4317` (gRPC), `http://127.0.0.1:4318` (HTTP)

Grafana is provisioned with anonymous read-only access for local use. Prometheus currently scrapes only the OTel collector metrics endpoint; application `/metrics` endpoints and service labels must be added in a later implementation task. OpenTelemetry export settings must be wired into Rust runtimes in that task.

## k6 foundations

The telemetry script exercises Edge readiness as an availability-throughput proxy. It does not claim validated device telemetry ingestion because no HTTP telemetry ingestion contract exists yet.

```powershell
k6 run infrastructure/k6/telemetry-throughput.js
k6 run infrastructure/k6/dashboard-100-users.js
```

The dashboard script tests public preview routes only. It sends no usernames, passwords, tokens, or authorization credentials. Do not point it at a protected environment or real account system.

Stop reliability and observability resources with:

```powershell
docker compose --profile reliability --profile observability down
```
