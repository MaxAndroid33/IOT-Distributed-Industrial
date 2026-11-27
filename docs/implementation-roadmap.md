# Next-Sprint Implementation Roadmap

**Planning scope:** EPIC 2 through EPIC 8  
**Task size:** 0.5-2 working days  
**Implementation:** Not started by this document  
**Governance:** one implementer, independent reviewer, and ADR/human approval where the change alters frozen architecture

## Sprint rules

- Complete dependencies before starting a task.
- Keep shared contracts and migrations under Architect coordination.
- Mark `Done` only when acceptance criteria and evidence are recorded.
- Rust work uses thin Actix handlers, domain/application boundaries, typed errors, bounded/cancellation-safe workers, and focused unit tests.
- Frontend work uses Next.js App Router boundaries, shadcn/ui, Tailwind, Zustand/TanStack Query where appropriate, loading/error/offline/reconnect states, component tests, and Playwright E2E coverage.
- Database work uses reversible SQLx migrations or a documented restore/downgrade strategy.
- Physical command work requires safety, race, and independent-review evidence.

## EPIC 2 - Database foundation

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E2-01A | Document Central schema proposal / Database | E0-05 | Central organization, user, role, permission, site, Edge registry, Device registry, ownership, and grant keys are explicit. Unit: constraint/policy tests. SQLx integration: migration-clean and constraint rejection. Independent Database/Security review. |
| E2-02A | Document Edge projection schema / Database | E2-01A | Edge projection tables distinguish local projections from Device authority and include inbox/outbox/audit fields. Unit: ownership-rule tests. Integration: migration and foreign-key tests. Architect review. |
| E2-03A | Document Device authority schema / Database | E2-01A | Identity/grants, sensors, actuators, actual state, command execution, hardware events, and inbox/outbox are explicit. Unit: lifecycle/constraint tests. SQLx integration: local operation remains independent of Edge. Security review. |
| E2-04A | Add one-active-command constraint / Database + Backend | E2-03A | A partial unique constraint or equivalent mechanism reserves one active command per actuator; different actuators remain concurrent. Unit: reservation domain tests. Race integration: one winner and deterministic busy response. Independent safety review. |
| E2-05A | Add inbox/outbox migration and deduplication / Database | E0-05, E2-01A | Event ID deduplication, retry state, processing state, and transactional update patterns are documented and migrated reversibly. Unit: state-transition tests. SQLx integration: transaction rollback/replay tests. |
| E2-06A | Specify telemetry measurement schema / Database | E0-03 | Timestamp, device/sensor identity, sequence, value, unit, quality, partitioning, indexes, and retention assumptions are explicit. Unit: validation tests. Integration: insert/query/retention test plan. Architect/QA review. |
| E2-08A | Create first reviewed SQLx migration set / Database | E2-01A, E2-02A, E2-03A, E2-05A | Clean upgrade and documented rollback/restore work. Unit: migration policy checks. SQLx integration: clean database, upgrade, constraint and index checks. CI migration job required. |
| E2-09A | Add backup/restore proof / DevOps + Database | E2-08A | Backup, restore, retention, RPO/RTO, and a destructive-test sandbox are documented. Reliability: restore test and checksum evidence. Security review of credential handling. |

**EPIC 2 exit:** schemas reviewed, migrations reproducible, critical constraints race-tested, restore evidence accepted.

## EPIC 3 - NATS topology and permissions

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E3-01A | Publish subject namespace contract / Architect + Backend | E0-05 | Versioned Device/Edge/Central subject patterns and ownership are documented. Unit: subject/parser tests. Contract review. No ambiguous wildcard ownership. |
| E3-02A | Propose NATS account and permission matrix / Security + Architect | E3-01A | Publish/subscribe boundaries and command/browser restrictions are explicit. Unit: matrix policy tests. Integration: positive and unauthorized subjects. Security reviewer approval. |
| E3-03A | Add reproducible JetStream local config / DevOps | E1-05 | Streams, consumers, health, persistence, and non-production credentials are documented and runnable. Integration: stream restart and replay. Compose/reliability check. |
| E3-04A | ADR Central/Edge gateway topology / Architect + DevOps | E3-03A | Gateway routes, route expectations, independent failure domains, and non-replication limitations are explicit. ADR: human approval. Architecture review. |
| E3-05A | ADR Device leaf connection plan / Architect + DevOps | E3-04A | Primary/alternate endpoints and independent network/power assumptions are explicit. ADR: human approval. Integration: partition and reconnect behavior. |
| E3-06A | Document JetStream placement and retention / Architect + DevOps | E3-04A | Stream ownership, consumers, retention, replication, and ACK policy are explicit. Reliability: restart/reconnect test. ADR review if placement changes. |
| E3-07A | Implement NATS connection health module / Backend | E3-03A | Rust connection has reconnect, bounded work, typed errors, cancellation safety, health status, and logs. Unit: retry/state tests. Integration: NATS outage/recovery. Clippy/format/workspace tests. |
| E3-09A | Automate permission boundary tests / Security + QA | E3-02A, E3-07A | Unauthorized publish/subscribe/command attempts fail while allowed subjects succeed. Integration: NATS permissions. Reliability: disconnect/reconnect. Security and QA independent evidence. |

**EPIC 3 exit:** Rust and browser connection models are secure; subject, stream, reconnect, and permission behavior has evidence.

## EPIC 4 - Telemetry vertical slice

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E4-01A | Finalize telemetry contract / Architect + Backend + Database | E0-05, E2-06A | Device/sensor IDs, sample time, event time, sequence, value, units, quality, and schema version are validated. Unit: serde/validation tests. Contract review. |
| E4-02A | Build deterministic telemetry simulator / Backend + QA | E4-01A | Configurable device/sensor count, rate, payload, and deterministic mode. Unit: configuration and payload tests. Integration: simulator emits valid NATS events. |
| E4-03A | Implement Device telemetry producer / Backend | E3-07A, E4-02A | Producer is bounded, reconnect-aware, and cancel-safe. Unit: batching/retry tests. Integration: NATS publish/reconnect. Backend review. |
| E4-04A | Implement Edge telemetry consumer / Backend | E3-07A, E4-01A | Consumer validates, deduplicates, batches, and exposes ingestion metrics. Unit: validation/dedup tests. Integration: NATS batch and replay. Reliability: poison event/backlog test. |
| E4-05A | Persist telemetry batches / Database + Backend | E2-08A, E4-04A | Inserts use the reviewed schema and retry transaction boundaries. Unit: batch policy. SQLx integration: success/failure/duplicate. E2E: simulator to database. |
| E4-06A | Implement latest-state projection / Backend + Database | E4-05A | Out-of-order/stale samples cannot replace newer state. Unit: ordering policy. Integration: sequence/timestamp race. Independent review. |
| E4-07A | Add historical telemetry API / Backend | E4-05A | Range queries support pagination/aggregation limits and resource authorization. Unit: query policy. Integration: SQLx/API authorization. E2E: tenant/device isolation. |
| E4-08A | Build telemetry dashboard slice / Frontend | E3-08A, E4-06A, E4-07A | shadcn/ui and Next.js feature boundaries show live/historical readings with loading/stale/offline/reconnect/error states. Component: each state. Playwright: live and reconnect flow. Accessibility/responsive check. |
| E4-09A | Automate telemetry end-to-end test / QA | E4-03A through E4-08A | Reproducible simulator-to-NATS-to-database-to-browser flow. Integration/E2E/reliability evidence is available in CI or a documented local environment. |

**EPIC 4 exit:** one simulated device reaches persisted Edge state and live/historical dashboard views.

## EPIC 5 - Identity and authorization

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E5-01A | Finalize identity and role model / Architect + Security | E2-01A | Organization/site/device scopes, roles, inheritance, revocation, and audit semantics are explicit. Unit/contract: scope policy. Threat-model review. |
| E5-02A | Implement Central authentication foundation / Backend | E2-08A, E5-01A | Password hashing, token/session lifecycle, account status, and audit events are safe. Unit: auth state. Integration/API: success, expiry, disabled account. Security review. |
| E5-03A | Implement Edge permission projection / Backend + Database | E2-02A, E5-01A | Permission updates are versioned, idempotent, and revoke/expire locally after synchronization. Unit: ordering/revocation. SQLx integration: replay/conflict. |
| E5-04A | Implement signed offline grant issuance / Backend + Security | E5-01A | Grant includes scope, subject, issuer, issue/expiry, grant ID, and key ID; rotation plan exists. Unit: grant construction/signature. Security review. |
| E5-05A | Implement Device grant verification / Backend + Security | E2-03A, E5-04A | Signature, issuer, expiry, scope, and account state are enforced. Unit: tamper/expiry tests. Integration: wrong scope, key, issuer. Security review. |
| E5-06A | Implement local login/session / Backend | E5-05A | Password verification, short-lived session, logout, expiry, and resource context are clear. Unit: session lifecycle. Integration/API authorization. Component/E2E only if UI is in scope. |
| E5-07A | Implement resource authorization middleware / Backend | E5-02A, E5-03A, E5-05A | Central/Edge/Device enforce resource-level ownership and scope. Unit: policy matrix. Integration: cross-resource denial. Authorization test suite. |
| E5-08A | Issue scoped browser NATS credentials / Backend + Security | E3-02A, E5-07A | Credentials are short-lived and subject-scoped; no shared admin credential exists; refresh/revocation is tested. Unit: lease/subject policy. Integration: permit/deny. Frontend E2E: refresh/disconnect. |
| E5-10A | Security-test offline boundaries / Security + QA | E5-03A through E5-08A | Expired, revoked-after-sync, tampered, wrong-resource, and disabled-account cases fail. Integration/E2E/reliability evidence and independent review. |

**EPIC 5 exit:** online and offline authorization boundaries pass resource-level and grant tests.

## EPIC 6 - Actuator commands

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E6-01A | Finalize command/result contracts / Architect + Backend | E0-05 | IDs, target, issuer, payload, expiry, idempotency, correlation, and result states are defined and reviewed. Unit: serde/validation. Contract review. |
| E6-02A | Implement command API / Backend | E5-07A, E6-01A | Authorized requests return `202`, reject invalid targets/payloads, and preserve ownership. Unit: thin-handler/domain policy. Integration: authorization and duplicate key. Independent safety review. |
| E6-03A | Implement atomic actuator reservation / Database + Backend | E2-04A, E6-02A | Same-actuator requests produce one winner and deterministic busy response; separate actuators execute concurrently. Unit: policy. Race SQLx integration. Safety review. |
| E6-04A | Implement Edge command outbox / Backend + Database | E2-05A, E3-06A, E6-03A | State and outbox commit atomically; publish retry is deduplicated and bounded. Unit: outbox state. Integration: restart/replay. Reliability: outage/recovery. |
| E6-05A | Implement Device command inbox / Backend + Security | E2-03A, E6-01A, E6-04A | Event ID, authorization context, target, expiry, interlocks, and duplicate delivery are enforced before execution. Unit: validation. Integration: replay/tamper/expiry. Security review. |
| E6-06A | Implement bounded actuator dispatcher / Backend | E6-05A | Per-actuator serialization and bounded cross-actuator concurrency are enforced with cancellation-safe workers. Unit: scheduling policy. Race/failure integration. Safety review. |
| E6-07A | Implement feedback listener reconciliation / Backend | E6-06A | A controlled listener consumes state-change feedback and handles sequence, lag, and restart. Unit: lag/state tests. Integration: feedback events. Safety review. |
| E6-08A | Correlate feedback to command / Backend + QA | E6-07A | Only later matching feedback confirms expected state; mismatches and unsolicited feedback remain indeterminate/unmatched. Unit: correlation. Race/failure integration. Safety review. |
| E6-09A | Implement timeout/indeterminate lifecycle / Backend | E6-08A | Timeout keeps reservation until reconciliation and blocks unsafe automatic retry. Unit: state machine. Integration: missing/mismatch feedback. Reliability: restart. |
| E6-10A | Implement Device result outbox and Edge projection / Backend + Database | E2-05A, E6-09A | Results survive Edge outage and replay idempotently. Unit: result projection. SQLx/NATS integration: replay and order. |
| E6-11A | Build actuator control states in dashboard / Frontend | E6-02A, E6-10A | shadcn/ui clearly separates actual, desired, and command status: busy/pending/confirmed/indeterminate/error. Component tests. Playwright success/failure/race UI. Responsive/accessibility. |
| E6-12A | Run command race and safety suite / QA | E6-03A through E6-11A | Same-actuator race, cross-actuator concurrency, no-op, mismatch, missing feedback, listener lag, and restart recovery pass. Independent QA/Safety review. |

**EPIC 6 exit:** commands are authorized, reserved once, delivered durably, serialized per actuator, and confirmed by feedback.

## EPIC 7 - Offline operation and synchronization

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E7-01A | Define synchronization ownership/conflict policy / Architect + Database | E0-05 | Every aggregate has an authoritative owner, version, conflict, and reconciliation policy. Unit: conflict policy tests. Architecture/Database review. |
| E7-02A | Implement Device durable outbox / Backend + Database | E2-05A, E2-08A | Important state/events commit durably with the outbox and survive process/network restart. Unit: commit boundaries. SQLx integration: crash/replay. Reliability review. |
| E7-03A | Implement Edge inbox/outbox / Backend + Database | E2-02A, E2-05A | Incoming events deduplicate and outgoing events commit transactionally. Unit: dedup/retry. Integration: replay, restart, and duplicate delivery. |
| E7-04A | Implement bounded retry/backoff/ACK / Backend | E7-02A, E7-03A | Retries are bounded with backoff, poison-event handling, metrics, and explicit ACK semantics. Unit: retry policy. Reliability: outage/partition/recovery. |
| E7-05A | Provide local LAN dashboard/API while disconnected / Backend + Frontend | E5-06A, E6-02A, E4-08A | Authorized local LAN clients view/control local devices while Edge/Central is unavailable. Unit: offline policy. Component/Playwright: disconnected state and local control. Integration: Edge outage. |
| E7-06A | Document split-horizon routing and local TLS / DevOps + Security | E1-06A, E5-08A | Local and external routes, CORS, certificates, trust, and browser credential behavior are explicit. ADR/Threat review. Integration: local DNS/TLS and CORS checks. |
| E7-07A | Implement reconnect reconciliation / Backend + Database | E7-04A | Replay is idempotent and ordering/conflict rules preserve ownership. Unit: reconciliation policy. Integration: duplicate/out-of-order/restart. Reliability evidence. |
| E7-08A | Run Edge/Central outage E2E / QA | E7-05A, E7-07A | Device control continues, data survives, local grant access works, and sync resumes. Integration/E2E/reliability: Toxiproxy or equivalent failure environment. Independent review. |

**EPIC 7 exit:** Device and Edge remain operational through configured outages and reconcile safely after recovery.

## EPIC 8 - Multi-edge coordination

| ID | Goal / owner | Dependencies | Acceptance criteria and tests |
|---|---|---|---|
| E8-01A | Deploy two isolated Edge prototype environments / DevOps | E1-05A, E3-04A | Separate configs, data stores, NATS environments, volumes, and reproducible startup exist. Compose/integration: clean startup. Architecture review. |
| E8-02A | Implement Central registry / Backend + Database | E2-08A, E5-01A | Organization, site, Edge, Device, ownership, and lifecycle changes are authoritative and auditable. Unit: registry/lifecycle. SQLx integration. Authorization test. |
| E8-03A | Implement cross-edge authorized routing / Backend + DevOps | E5-09A, E8-01A | Edge B routes authorized Edge A/Device requests without changing ownership; failures are explicit. Unit: route policy. Integration: allowed/denied routes. Security review. |
| E8-04A | Implement Central projections / Backend + Database | E7-07A, E8-02A | Versioned projections deduplicate events and retain per-site ownership. Unit: projection policy. SQLx/NATS integration and replay. Independent review. |
| E8-05A | Implement dashboard endpoint selection/reconnect / Frontend + DevOps | E3-08A, E7-06A | Healthy configured endpoints, credential refresh, retry, stale/reconnecting/resync states, and ownership-safe routing work. Component tests. Playwright: endpoint failure/recovery. |
| E8-06A | Test alternate-route Edge failure / QA + DevOps | E8-03A | Success requires an independent reachable route; otherwise clients receive explicit unreachable state without false HA. Toxiproxy/reliability and E2E evidence. |
| E8-07A | Document and test failure domains / Architect + QA | E8-01A through E8-06A | Process, host, storage, power, and network failure domains are distinguished and tested. Reliability report, threat review, and ADR updates. |

**EPIC 8 exit:** cross-edge access and recovery operate under explicit, tested network and ownership assumptions.

## Sprint sequencing recommendation

1. ADR and contract closure: E0-04A follow-ups, E2-01A, E3-01A, E3-02A.
2. First foundation slice: E2-02A/E2-03A, E2-05A, E3-03A, E3-07A.
3. Telemetry prerequisite: E2-06A/E2-08A, E4-01A/E4-02A, E4-03A/E4-04A.
4. Telemetry vertical slice: E4-05A through E4-09A.
5. Identity before commands: E5-01A through E5-08A, then E5-10A.
6. Command lifecycle: E6-01A through E6-12A.
7. Offline and multi-edge work: EPIC 7, then EPIC 8.

Do not start cross-edge routing or actuator dispatch before their authorization, persistence, NATS, race, and safety dependencies are complete.
