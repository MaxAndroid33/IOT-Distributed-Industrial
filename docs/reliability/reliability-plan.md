# EPIC 7-9 Reliability Evidence Plan

This plan converts the offline, multi-edge, and performance roadmap goals into reproducible evidence. It does not approve implementation or claim performance pass results.

## Scope

- EPIC 7: Edge/Device offline operation, durable replay, reconnect reconciliation, and Edge/Central recovery.
- EPIC 8: two-edge coordination assumptions, cross-edge routing, endpoint selection, and explicit failure domains.
- EPIC 9: release reliability gates based on measured load, latency, recovery, and resource evidence.

EPIC 9 is a release-evidence gate for EPIC 7-8. It adds no architecture authority and requires measured data before thresholds are reported as passing.

## Workloads

| Workload | Target | Duration | Command |
|---|---:|---:|---|
| Telemetry message rate | 5000 msg/s | 30 min | `k6 run infrastructure/k6/telemetry-5000.js` |
| Browser sessions | 100 concurrent users | 10 min | `k6 run infrastructure/k6/browser-100.js` |

Set `INGEST_URL` for the telemetry workload and `BASE_URL` for the browser workload. The k6 scripts fail fast when the endpoints are not supplied.

## EPIC 7 Cases

| ID | Case | Required evidence | Exit criterion |
|---|---|---|---|
| R7-01 | Edge outage | Local control, telemetry, grant access, and recovery logs | No Central dependency blocks local Device operation |
| R7-02 | Central partition | Outbox growth bounded, data preserved, no duplicate side effects | Sync resumes through an idempotent reconciliation |
| R7-03 | Reconnect replay | Restarted consumers re-deliver pending records and ACK once | Final projected state equals the replay oracle |
| R7-04 | Duplicate delivery | Same event ID delivered repeatedly | Exactly one persisted/event side-effect outcome |
| R7-05 | Partition/latency/loss/recovery | Toxiproxy timestamps and service metrics | Recovery converges within measured SLO; no false success |

Run:

```powershell
cargo test -p edge_server --test reliability_skeleton
pnpm --dir frontend test
pnpm --dir frontend test:e2e
```

The Rust reliability skeleton is ignored until SQLx, JetStream, restart, and route fixtures exist.

## EPIC 8 Cases

| ID | Case | Required evidence | Exit criterion |
|---|---|---|---|
| R8-01 | Split-horizon routing | Local/external DNS, certificate, CORS, and credential subject records | Local and external routes preserve tenant/edge/device ownership |
| R8-02 | Authorized cross-edge route | Allowed and denied route traces | Ownership never changes and denial is explicit |
| R8-03 | Alternate route unreachable | Primary/alternate health, route decision, and client state | Client reports unreachable; no false HA claim |
| R8-04 | Independent failure domains | Process, host, storage, power, and network experiment results | Isolation assumptions and remaining shared risks are documented |

## EPIC 9 Release Gates

No EPIC 9 result is passing until raw k6 output and host metrics are attached. Proposed gates are starting hypotheses, not measured acceptance thresholds:

- Delivered telemetry: sustained 5000 msg/s target, with no unexplained drops.
- Telemetry HTTP/NATS end-to-end P50/P95/P99: report, then set thresholds only from an approved baseline.
- Browser: 100 concurrent users, P95 page interaction and API latency recorded.
- Recovery: partition and reconnect time, backlog drain time, duplicate count, and data-loss count.
- Resources: CPU, memory, PostgreSQL latency/rows, NATS JetStream backlog/slow consumers, HTTP 5xx, and restarts.

## Toxiproxy Commands

```powershell
docker compose --profile reliability up -d postgres nats central edge edge-b toxiproxy
pwsh -NoProfile -File infrastructure/toxiproxy/scenarios.ps1 -Scenario partition -DurationSeconds 60
pwsh -NoProfile -File infrastructure/toxiproxy/scenarios.ps1 -Scenario latency -DurationSeconds 300
pwsh -NoProfile -File infrastructure/toxiproxy/scenarios.ps1 -Scenario loss -DurationSeconds 300
pwsh -NoProfile -File infrastructure/toxiproxy/scenarios.ps1 -Scenario recovery
```

## Evidence Bundle

Store run metadata and machine-readable outputs without credentials:

- UTC start/end, git commit, Docker image IDs, OS/kernel, CPU/memory, and configuration hashes.
- k6 summary JSON and console output.
- Toxiproxy scenario, toxic names, toxicity, and timestamps.
- `/health`, `/ready`, NATS monitoring, PostgreSQL, and container metrics snapshots.
- Service logs filtered for correlation IDs, replay counts, ACK counts, and failures.
- Duplicate event IDs and side-effect counts.
- Raw results plus a signed independent reviewer summary.

Never commit passwords, private keys, bearer tokens, browser credentials, or production endpoints.

## Exit Review

EPIC 7, 8, and 9 each require independent QA/Reliability findings. Backend, Database, Security, Frontend, or Safety review applies only to the changed surface. A final report must state which thresholds passed, which were inconclusive, and every residual risk.
