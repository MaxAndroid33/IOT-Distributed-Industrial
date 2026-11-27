# EPIC 9 Performance and Recovery Gates

**Review date:** 2026-11-27
**Overall EPIC 9 status:** BLOCKED

A gate may be marked PASS only when its evidence bundle is complete, thresholds are measured on the reviewed commit, and an independent QA/Reliability reviewer signs the result. "The script ran" is not acceptance evidence.

## Measurement Envelope

- Run on Docker Compose using the disposable local PostgreSQL 17 and NATS 2.11 configuration from `compose.yaml`.
- Record UTC start/end, git commit, Docker image IDs, OS/kernel, CPU/model/core count, memory, disk, k6 version, and Compose configuration hash.
- Report P50/P95/P99 for HTTP/NATS end-to-end telemetry latency. P50 is informational unless otherwise listed.
- Report delivered, acknowledged, rejected, dropped, duplicate, and redelivered message counts from matching event IDs.
- Collect Prometheus/container snapshots plus PostgreSQL and NATS monitoring snapshots throughout each run.
- Any unplanned restart, lost acknowledged event, incorrect command success, or command side effect outside the exact safety oracle fails the run.

## Gate 1: Telemetry 5000 msg/s

**Workload:** 5000 delivered messages per second for 30 minutes using `infrastructure/k6/telemetry-5000.js`.

PASS when all of the following hold:

- Median delivered rate over each complete 1-minute window is at least 4900 msg/s.
- The complete 30-minute run delivers at least 8.82 million messages and acknowledges at least 99.9% of submitted event IDs.
- No unexplained gap exceeds 10 seconds at more than 100 msg/s sustained deficit.
- HTTP/NATS end-to-end P95 is at most 500 ms and P99 is at most 1500 ms.
- HTTP 5xx rate is at most 0.1% and k6 delivery-error rate is at most 0.1%.
- Dropped, lost, and duplicate persisted event counts are each zero.
- PostgreSQL and NATS consumer lag, slow consumers, lock waits, restarts, and 5xx responses are included and show no unbounded trend.

FAIL when any threshold is exceeded or required raw k6, PostgreSQL, NATS, and host metrics are absent.

## Gate 2: 500 Devices

**Workload:** 500 distinct registered Device Servers or authenticated device identities emitting the steady 10 msg/s/device target for 30 minutes, total 5000 msg/s.

PASS when all of the following hold:

- At least 500 distinct device identities participate, with at least 99.9% of identities submitting at least 99.9% of their expected messages.
- Aggregate delivered and acknowledged rates are at least 4900 msg/s and at least 99.9% of submitted event IDs are acknowledged.
- P95 end-to-end latency is at most 500 ms and P99 is at most 1500 ms.
- HTTP 5xx and delivery-error rates are at most 0.1%.
- Lost, duplicate, and out-of-order final projected event counts are zero or explicitly reconciled according to the event sequence oracle.
- No device remains offline due to a service fault introduced by the run; any injected partition is reported under its separate recovery gate.
- PostgreSQL query P95 is at most 250 ms, lock waits are at most 1% of query windows, NATS has zero slow consumers, and no JetStream consumer remains unbounded.
- CPU, memory, disk, file descriptors, connections, and container restarts remain recorded for the full run.

FAIL if active-device coverage is below 500, identity evidence is missing, aggregate or per-device loss exceeds the limits, or resource exhaustion occurs.

## Gate 3: 100 Browser Users

**Workload:** 100 constant concurrent browser users for 10 minutes using `infrastructure/k6/browser-100.js`, visiting `/telemetry` and `/actuators` with the same fixture policy.

PASS when all of the following hold:

- At least 99.9% of page navigations complete with HTTP status below 400 and the documented browser interaction checks pass.
- P95 page/API interaction latency is at most 1500 ms and P99 is at most 3000 ms.
- k6 HTTP failure rate is at most 1% and browser check failure rate is at most 0.1%.
- No stale success, unauthorized route, exposed credential subject, or false actuator success appears.
- No unplanned service restart or browser credential leak occurs.

FAIL if the run uses preview-only routes without real subject-scoped credentials or if raw browser, server, and host evidence is incomplete.

## Gate 4: PostgreSQL Failure

**Failure:** Stop or isolate PostgreSQL for 60 seconds in the disposable Compose environment, then restore it.

PASS when:

- No unsafe or falsely successful actuator command is created while PostgreSQL is unavailable.
- Telemetry either remains buffered locally under the implemented durability oracle or the service explicitly reports not accepted; accepted acknowledged events are not lost.
- Reconnection replay completes within 300 seconds and outbox/inbox backlog reaches zero.
- Duplicate persisted event count and duplicate physical side-effect count are both zero.
- Data-loss count is zero and PostgreSQL RPO is zero for acknowledged writes.
- The PostgreSQL process has no unbounded query backlog after restore and container/service health converges.

FAIL for any accepted/lost event, false success, unsafe command, duplicate side effect, or recovery exceeding 300 seconds.

## Gate 5: NATS Failure

**Failure:** Isolate NATS from Edge/Central for 60 seconds, remove the partition, and resume replay.

PASS when:

- Clients receive an explicit unavailable state; no stale success or false physical command confirmation is reported.
- No acknowledged JetStream event is lost.
- Consumer lag and redeliveries are bounded and drain to zero within 300 seconds after recovery.
- Slow-consumer, NAK, redelivery, duplicate, and ACK/NAK counts are recorded.
- Duplicate persisted events and physical side effects are both zero.
- NATS health and stream/consumer health return to the measured baseline.

FAIL for acknowledged loss, false success, an unbounded backlog/slow consumer, duplicate side effect, or recovery exceeding 300 seconds.

## Gate 6: Partition, Latency, Loss, and Recovery

Run `infrastructure/toxiproxy/scenarios.ps1` for partition 60 seconds, latency 300 seconds, and loss 300 seconds. Run recovery after each injection.

PASS when:

- Partition: blocked calls stop receiving responses within 5 seconds or return an explicit unavailable/degraded state; no stale success.
- Latency: P95/P99 degradation matches the injected 250 ms base plus 50 ms jitter and no false success occurs.
- Loss: interrupted connections are retried or remain reconcilable; no accepted but lost event and no duplicate physical effect.
- Recovery: health, route, inbox/outbox, and projection convergence complete within 300 seconds.
- Route ownership and credential scope remain unchanged before, during, and after injection.
- Toxiproxy timestamps, toxic names, toxicity, and workload correlation IDs are included.

FAIL for stale success, ownership change, unbounded replay, lost acknowledged event, duplicate side effect, or recovery beyond 300 seconds.

## Gate 7: Command Safety

PASS only when every case below has executable assertions plus SQLx/PostgreSQL and disposable physical-feedback fixtures:

- Exactly one reservation/execution wins for a same-actuator race; the other request is deterministically busy.
- Different actuators may execute concurrently within the configured worker bounds.
- Duplicate event/key replay produces no duplicate persisted or physical side effect.
- Mismatched feedback does not mark success and remains indeterminate/unmatched.
- Missing feedback becomes indeterminate within the configured timeout and requires reconciliation.
- Late/out-of-order feedback cannot overwrite newer physical state or confirm an older command incorrectly.
- Restart preserves reserved/executing, inbox, and outbox records and replay converges exactly once.
- No command reports success unless sequence-valid feedback matches the command and actuator, and every success count has one matching physical feedback record.

FAIL for duplicate execution, false success, mismatched/missing feedback incorrectly marked successful, unsafe retry, or any unexplained physical side effect.

## EPIC 9 Acceptance Matrix

| Gate | Status | Exact evidence needed | Primary owner | Independent reviewer |
|---|---|---|---|---|
| Telemetry 5000 msg/s | BLOCKED | 30-minute k6 summary JSON, raw event IDs, P50/P95/P99, PostgreSQL/NATS/host snapshots | QA/Reliability + Backend | QA/Reliability lead or designated independent reviewer |
| 500 devices | BLOCKED | 500 identity IDs, 30-minute fleet run, per-device and aggregate counts | QA/Reliability + DevOps | Database + QA/Reliability lead |
| 100 browser users | BLOCKED | 10-minute k6 browser JSON, Playwright checks, page/API percentiles, server logs | QA/Reliability + Frontend | Frontend + QA/Reliability lead |
| PostgreSQL failure | BLOCKED | 60-second outage, accepted/lost/replay counts, restore timeline | DevOps + Database | Database + QA/Reliability lead |
| NATS failure | BLOCKED | 60-second outage, ACK/NAK/lags/slow consumer/redelivery/recovery counts | DevOps + Rust Backend | Database or Backend reviewer + QA/Reliability lead |
| Partition/latency/loss/recovery | BLOCKED | Toxiproxy output/timestamps plus workload and health/replay metrics | QA/Reliability + DevOps | Rust Backend + QA/Reliability lead |
| Command safety | BLOCKED | Executable race, feedback, timeout, lag, duplicate, and restart assertions | Rust Backend + Database | Safety + QA/Reliability lead |
