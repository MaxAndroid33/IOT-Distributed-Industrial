# Deployment Runbook

This runbook describes the local/controlled deployment reference only. It does not authorize production deployment.

## Preconditions

- Obtain an approved release commit and immutable image digests from CI.
- Complete independent QA/Reliability, database, security, and physical-safety review as applicable.
- Confirm migrations are reversible or have a restore plan.
- Confirm `/health`, `/ready`, logs, metrics, traces, rollback, and backup evidence for the release.
- Load credentials from the deployment secret manager. Never copy secrets into Compose, Git, logs, or shell history.

## Release checks

```powershell
docker compose config --quiet
docker compose build central edge device
docker compose up --detach --wait postgres nats central edge device

curl --fail --silent --show-error http://127.0.0.1:8080/health
curl --fail --silent --show-error http://127.0.0.1:8080/ready
curl --fail --silent --show-error http://127.0.0.1:8081/health
curl --fail --silent --show-error http://127.0.0.1:8081/ready
curl --fail --silent --show-error http://127.0.0.1:8082/health
curl --fail --silent --show-error http://127.0.0.1:8082/ready
```

Readiness must be checked before routing traffic to a new instance. Health means the process responds; readiness means the release's dependency gates are available.

## Observability expectations

- Log JSON or structured text to stdout/stderr with UTC timestamps and correlation IDs.
- Set `RUST_LOG` per role with `RUST_LOG_CENTRAL`, `RUST_LOG_EDGE`, or `RUST_LOG_DEVICE` in controlled deployments.
- Do not log authorization tokens, private keys, secrets, or raw physical-command payload secrets.
- Application metrics and OTLP trace export remain wiring requirements until implementation and tests are attached. A configured OTLP endpoint without a Rust exporter is not trace coverage.
- Scrape and trace labels must use stable tenant, site, edge, device, and service identifiers without exposing credentials.

## Rollout order

1. Take a verified backup and record database, migration, image, and configuration digests.
2. Apply reversible database migrations with a maintenance/compatibility check.
3. Start or upgrade data-plane dependencies and confirm their health.
4. Deploy Device, Edge, then Central according to the tested compatibility order. Pause if the architecture's compatibility review requires a different order.
5. Shift one instance or site at a time, wait for readiness, and monitor errors and recovery.
6. Stop rollout on failed health/readiness, unexpected restarts, backlog growth, duplicate effects, or missing data.

## Verification

- Use `/health` and `/ready` in probes and release automation.
- Snapshot container status, NATS JetStream backlog/slow consumers, PostgreSQL latency and errors, HTTP 5xx, restarts, and resource use.
- Verify command safety cases and reconciliation evidence for a changed physical-command path.
- Record the final image digests and evidence bundle; do not claim EPIC 9 pass without raw results and independent review.
