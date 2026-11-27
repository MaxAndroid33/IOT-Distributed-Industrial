# Reliability Failure Domains

This document separates infrastructure assumptions from failures already demonstrated. It is evidence-oriented and must not infer independence from topology alone.

## Primary Domains

| Domain | Failure examples | Expected behavior | Evidence required |
|---|---|---|---|
| Process | Panic, restart, cancellation, hung worker | Bounded retry, durable state, clean reconnect | Restart logs, inbox/outbox state, replay counts |
| Host | Container/node restart, disk full, CPU/memory pressure | Work pauses or sheds load; no unsafe side effect | Host metrics, restarts, backlog, SLO impact |
| Storage | PostgreSQL outage, corruption, disk loss | Durable records survive within configured RPO; restore is explicit | SQLx transaction results, backup/restore checksums |
| Power | Device/Edge power loss | Device local control; Edge resumes projections/replay | Restart replay and physical feedback evidence |
| Network | Partition, latency, loss, DNS, certificate failure | Local operation remains where authorized; remote operations become explicit | Toxiproxy timeline, route decision, recovery state |

## Toxiproxy Scenarios

All scenarios target disposable local proxies. Recovery removes toxics and verifies reconnection.

| Scenario | Injection | Observable result |
|---|---|---|
| Partition | Timeout toxic on downstream traffic | Calls stop receiving responses within a known timeout |
| Latency | 250 ms base latency plus 50 ms jitter | P95/P99 rises; no false success |
| Loss | Repeated reset-peer or slicer toxic | Connections/messages are interrupted or fragmented |
| Recovery | Remove scenario toxics | Health restores, replay drains, no duplicate side effect |

The scenario script is an injection mechanism only. It is not evidence that routing, authorization, persistence, or recovery works.

## Split-Horizon Assumptions

- A local LAN route is not an alternate Central route unless DNS, certificate, network, and ownership policy are independently verified.
- Local and external credentials must not share unrestricted subjects or browser privileges.
- A split-horizon endpoint change must preserve the tenant, site, Edge, and Device ownership context.
- TLS trust and CORS behavior require real certificates and browser checks; local mock success is insufficient.

Record for every endpoint:

- Hostname and DNS source.
- Certificate issuer/expiry and SAN coverage.
- Allowed origin and credential subject scopes.
- Tenant/site/edge/device ownership fields.
- Health/dependency state and last successful sync.

## Multi-Edge Independence

An alternate Edge route is independent only when it has separate process, host, storage, power, network, and failure assumptions, or the implementation's surviving route is explicitly partial.

For the prototype, do not claim high availability while the primary and alternate routes share Docker host, storage, power, or broker dependencies.

Required alternate-route evidence:

1. Primary route reachable and alternate unreachable.
2. Primary route unreachable and alternate reachable.
3. Both unreachable.
4. Recovery of each route independently.
5. Allowed cross-edge requests preserve ownership.
6. Denied requests and unreachable routes return explicit states, never stale success.

## Shared Risks

At minimum, assess these shared risks for every run:

- PostgreSQL and Edge in the same process/host/restart domain.
- PostgreSQL and NATS sharing Docker host power/network/storage assumptions.
- Device, Edge, Central, DNS, certificates, and browser credentials sharing a control plane.
- Toxiproxy being attached to the host instead of a separate network domain.
- Outbox/inbox replay sharing the same database or process that lost state.

## Required Evidence Metrics

- Unplanned restarts and container exit codes.
- CPU, memory, disk usage, open connections, and file descriptors.
- PostgreSQL active/blocked queries, P95 query latency, lock waits, and storage usage.
- NATS JetStream consumer lag, redeliveries, ACK/NAK counts, slow consumers, and stream size.
- HTTP P50/P95/P99 latency, 4xx/5xx rates, active users, and connection failures.
- Inbox/outbox record count, backlog age, duplicate event count, poison event count, and replay drain time.
- Recovery time to health, route, and projection convergence.
- Lost or incorrectly applied physical command feedback: this must be zero or the run is failed.

No metric is a pass without the run context and independent review.
