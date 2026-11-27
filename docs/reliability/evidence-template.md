# EPIC 9 Local Reliability Evidence Bundle

**Bundle ID:** `<run-id>`
**Review date:** `<UTC date>`
**Git commit:** `<full commit SHA>`
**Reviewer:** `<name or agent role>`
**Independent reviewer:** `<name or agent role>`
**Overall status:** BLOCKED / PASS / FAIL

Do not change the status to PASS until raw measurements and independent findings are attached. A local checkout, passing unit test, successful build, or script syntax check is not EPIC 9 pass evidence.

## Run Metadata

| Field | Recorded value |
|---|---|
| UTC start |  |
| UTC end |  |
| Git commit |  |
| Git dirty status |  |
| Docker Compose file hash |  |
| Docker image IDs/digests |  |
| OS/kernel/architecture |  |
| CPU model/core count |  |
| Memory/disk |  |
| k6 version and script SHA-256 |  |
| k6 VU/device configuration |  |
| PostgreSQL version/configuration hash |  |
| NATS version/configuration hash |  |
| Fixture credentials used | None; record fixture name only |

## Raw Evidence Files

- `k6-summary.json`
- `k6-console.txt`
- `docker-ps.txt`
- `docker-inspect.txt`
- `postgres-snapshots/`
- `nats-snapshots/`
- `container-metrics/`
- `toxiproxy-timeline.json`
- `health-ready-snapshots/`
- `correlation-logs/`
- `inbox-outbox-snapshots/`
- `command-feedback-snapshots/`
- `independent-review.md`

Never attach passwords, private keys, bearer tokens, browser credentials, unrestricted NATS credentials, or production endpoints.

## EPIC 9 Acceptance Matrix

| Gate | Local status | Measured result | Missing evidence | Primary implementation owner | Independent reviewer |
|---|---|---|---|---|---|
| CI Rust/clippy/workspace test | NOT APPLICABLE AS LOAD PASS | CI definitions exist in `.github/workflows/ci.yml`; local baseline has no EPIC 9 report | Cargo output for the exact reviewed commit and independent findings | Rust Backend | QA/Reliability |
| CI migration up/down/constraints | AVAILABLE FOUNDATION | `infrastructure/validate-migrations.ps1` validates disposable role migrations and returned success locally | Exact archived run metadata, database names are evidence; migration run plus race/recovery evidence remain absent | Database | Database + QA/Reliability |
| CI frontend unit/lint/build/E2E | PARTIAL | Frontend build and Playwright e2e terminal results passed locally; Vitest/Playwright raw artifacts are not bundled; Playwright `.last-run.json` says passed | Unit/build/E2E logs and artifacts for the exact commit, plus independent accessibility review | Frontend | Frontend + QA/Reliability |
| Telemetry 5000 msg/s, 30 min | BLOCKED | Script exists; it has no pass thresholds and no raw run attached | 30-minute k6 JSON/output, event-ID reconciliation, P50/P95/P99, host/PostgreSQL/NATS snapshots | QA/Reliability + Rust Backend | QA/Reliability lead |
| 500 devices | BLOCKED | Device target exists in the plan only | 500 distinct identities, 30-minute run, per-device/aggregate counts, host/DB/NATS evidence | QA/Reliability + DevOps | Database + QA/Reliability lead |
| 100 browser users | BLOCKED | A browser k6 script exists; it has no 10-minute raw run attached | 10-minute browser k6 JSON, browser interaction failures, P50/P95/P99, server/host evidence | QA/Reliability + Frontend | Frontend + QA/Reliability lead |
| PostgreSQL 60-second failure | BLOCKED | Toxiproxy/Compose foundations exist; no SQL/PG stop-run report exists | Outage timeline, accepted/lost events, replay backlog, RPO, recovery <=300 seconds | DevOps + Database | Database + QA/Reliability lead |
| NATS 60-second failure | BLOCKED | Toxiproxy config and compose service exist; no NATS outage run exists | ACK/NAK/redelivery/slow consumer snapshots, loss/duplicate counts, recovery <=300 seconds | DevOps + Rust Backend | Backend/Database + QA/Reliability lead |
| Partition 60 seconds | BLOCKED | Toxiproxy scenario script exists; no scenario run report exists | Timestamped partition, workload, route/state, and recovery evidence | QA/Reliability + DevOps | Rust Backend + QA/Reliability lead |
| Latency 300 seconds | BLOCKED | Toxiproxy scenario script exists; no measured run exists | Timestamped 250 ms + 50 ms injection, P95/P99, false-success check, recovery | QA/Reliability + DevOps | QA/Reliability lead |
| Loss 300 seconds | BLOCKED | Toxiproxy scenario script exists; no reset-peer run exists | Timestamped loss, connection interruption, replay/loss/duplicate counts | QA/Reliability + DevOps | QA/Reliability lead |
| Partition recovery | BLOCKED | Recovery script removes toxics only | 300-second recovery timeline, health convergence, backlog drain, duplicate/loss/route checks | QA/Reliability + DevOps | Backend/Database + QA/Reliability lead |
| Command safety | BLOCKED | Database constraint tests and ignored Rust/actuator safety skeletons exist | Real race, mismatch, missing feedback, lag, duplicate, and restart assertions | Rust Backend + Database | Safety + QA/Reliability lead |
| Offline grants and revocation | BLOCKED | Security plan exists; implementation and test skeletons remain | Granted/expired/tampered/wrong-scope/revoked cases, signed fixtures, independent security evidence | Rust Backend + Security | Security + QA/Reliability |
| NATS browser permissions | BLOCKED | Broker config foundation is absent from load evidence | Subject allow/deny matrix, short-lived credential expiry/refresh test, no wildcard/admin subject | DevOps + Backend + Frontend | Security + QA/Reliability |
| Multi-edge route/recovery | BLOCKED | Edge-B and Toxiproxy proxies exist in Compose; route/recovery skeleton tests are ignored | Two-route reachability, ownership traces, recovery convergence, and independent failure-domain evidence | Rust Backend + DevOps | Backend/Database/QA/Reliability |

## Exact Missing Evidence

1. Raw k6 summary JSON and console output for `telemetry-5000.js`, covering 30 minutes and 5000 msg/s.
2. Raw k6 summary JSON and browser output for `browser-100.js`, covering 10 minutes and 100 concurrent users.
3. A 500-device identity fixture and 30-minute fleet run with per-device and aggregate event reconciliation.
4. PostgreSQL 60-second outage evidence with accepted/lost event counts and replay/RPO/recovery records.
5. NATS 60-second outage evidence with ACK/NAK, redelivery, lag, slow-consumer, loss, duplicate, and recovery records.
6. Executed partition, latency, and loss Toxiproxy runs with toxic timestamps and workload correlation.
7. A recovery run demonstrating health, route, inbox/outbox, projection, and duplicate convergence within 300 seconds.
8. Host metrics for CPU, memory, disk, file descriptors, connections, restarts, and container exits.
9. PostgreSQL metrics for active/blocked queries, P95 latency, lock waits, storage, transaction outcomes, and backlog.
10. NATS metrics for stream size, consumer lag, ACK/NAK, redeliveries, slow consumers, and recovery.
11. Executable same-actuator race, cross-actuator concurrency, mismatch, timeout, listener-lag, duplicate, and restart command tests.
12. Physical-feedback fixtures proving success requires matching actuator/state feedback and no false success/loss.
13. Offline grant tests for expiry, tamper, wrong scope, revocation synchronization, key rotation, and restart.
14. Browser credential and NATS subject authorization test evidence for short-lived, subject-scoped credentials.
15. Independent review signatures from QA/Reliability plus Database, Rust Backend, Frontend, Security, DevOps, and Safety as applicable.

## Gate-by-Gate Results

Copy this block only after attaching the evidence named above.

### Telemetry 5000 msg/s

- Status: BLOCKED
- Submitted event count:
- Acknowledged event count:
- Delivered rate: `min/median/p95/p99`
- HTTP/NATS P50/P95/P99:
- Drop/loss/duplicate count:
- Resource peaks:
- Independent finding:

### 500 Devices

- Status: BLOCKED
- Distinct active identities:
- Per-device minimum/median delivery:
- Aggregate acknowledged rate:
- P50/P95/P99:
- Lost/duplicate/out-of-order count:
- Independent finding:

### 100 Browser Users

- Status: BLOCKED
- Completed pages/interactions:
- Failed page/check count:
- Page/API P50/P95/P99:
- Stale/unauthorized/credential finding:
- Independent finding:

### PostgreSQL Failure

- Status: BLOCKED
- UTC outage start/end:
- Acknowledged/lost/duplicate count:
- Replay drain time:
- Health/recovery time:
- Independent finding:

### NATS Failure

- Status: BLOCKED
- UTC outage start/end:
- ACK/NAK/redelivery/slow-consumer count:
- Lag and drain time:
- Lost/duplicate count:
- Independent finding:

### Toxiproxy Partition/Latency/Loss/Recovery

- Status: BLOCKED
- Toxic names/values/toxicity/timestamps:
- P50/P95/P99 baseline and injection:
- Stale-success/loss/duplicate count:
- Route ownership finding:
- Recovery time:
- Independent finding:

### Command Safety

- Status: BLOCKED
- Race winner/busy count:
- Physical feedback matches:
- Mismatch/missing/late feedback outcomes:
- Duplicate/restart side-effect count:
- Independent Safety and QA findings:

## Independent Review Sign-Off

| Owner | Scope | Findings | Status |
|---|---|---|---|
| QA/Reliability lead | Gate completeness and evidence integrity |  | PENDING |
| Database | Constraints, migration, replay, PostgreSQL failure |  | PENDING |
| Rust Backend | State machines, NATS/outbox/inbox, partition behavior |  | PENDING |
| Frontend | Browser workload, status rendering, credentials, accessibility |  | PENDING |
| DevOps | Compose, CI, host metrics, PostgreSQL/NATS/Toxiproxy runs |  | PENDING |
| Security | Offline grants, tenant scope, browser/NATS credentials |  | PENDING |
| Safety | Physical feedback oracle and command race/timeout/restart behavior |  | PENDING |

Independent review status must be explicit. QA/Reliability cannot provide the sole approval for EPIC 9 command safety or security-sensitive gates.
