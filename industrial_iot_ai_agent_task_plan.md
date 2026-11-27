# Industrial IoT Platform --- AI Agent Task Plan

**Document version:** 1.0\
**Date:** 2026-11-27\
**Purpose:** Give the AI project team a structured backlog, task
ownership model, dependencies, and acceptance criteria. Agents should
turn this plan into GitHub Issues or the repository's task tracker
before substantial implementation.

------------------------------------------------------------------------

## 1. Mission and delivery strategy

Build a distributed industrial IoT platform with three operational
layers:

1.  **Central Server** --- organization, global identity and access,
    site and edge registry, global coordination, analytics.
2.  **Edge/Site Server** --- site operations, local user/permission
    projections, device fleet management, telemetry aggregation, local
    dashboard access.
3.  **Device Server** --- autonomous sensor acquisition, physical
    actuator control, local persistence, local authentication and
    offline operation.

A Device Server belongs to one designated Edge/Site Server. An
authorized user may access a device through another Edge when routing
and permissions allow, but device ownership does not silently move.

### Fixed technology decisions

-   Rust, Tokio, Actix Web, `async-nats`
-   NATS, JetStream and NATS WebSockets for browser real-time messaging
-   PostgreSQL and SQLx
-   TimescaleDB for time-series workloads when validated by benchmarks
-   Next.js, TypeScript, Zustand, TanStack Query and shadcn/ui
-   Docker Compose and Ansible
-   NGINX or HAProxy for reverse proxying
-   Prometheus, Grafana, Loki and OpenTelemetry
-   k6 for load tests; Toxiproxy for network-failure tests

Do not introduce Redis, MongoDB, Axum, Tauri, or a microservice for
every module without an approved Architecture Decision Record (ADR).

### Frontend architecture and design standards

- Use shadcn/ui primitives and Tailwind for the application design system.
- Use App Router server components by default; isolate client state and
  browser APIs in explicitly marked client components.
- Separate route UI, feature modules, server API adapters, Zustand stores,
  TanStack Query hooks, and reusable shadcn/ui components.
- Preserve loading, empty, error, stale, reconnecting, and offline states.
- Keep actual physical state separate from desired state and command status.
- Browser credentials must remain short-lived and subject-scoped.
- Follow Next.js, shadcn/ui, and Tailwind accessibility and responsive patterns.

### Rust architecture and clean-code standards

- Organize Rust code by server role and bounded modules: domain, application,
  infrastructure, shared contracts, and tests.
- Prefer small pure functions, explicit result types, typed errors, dependency
  injection, and cancellation-safe Tokio workers.
- Keep Actix handlers thin; domain and command decisions belong in application
  services and domain types, not HTTP or hardware adapters.
- Preserve at-least-once delivery, idempotency, bounded queues, and physical
  feedback reconciliation.
- Every implementation task requires focused unit tests and relevant integration,
  authorization, failure, and race tests.

### Initial scale targets

-   500+ Device Servers
-   Approximately 10 telemetry messages per second per Device Server
-   Initial aggregate target: at least 5,000 messages/second
-   100+ concurrent dashboard users

The team must record actual message size, measurements per message,
retention requirements and query patterns before making storage-capacity
claims.

------------------------------------------------------------------------

## 2. Non-negotiable architecture invariants

Every implementation task must preserve these rules:

1.  Device Server is authoritative for physical state and actuator
    execution.
2.  Edge and Central store projections; they do not directly manipulate
    hardware.
3.  Device Server continues local control and telemetry collection when
    Edge or Central is unavailable.
4.  Edge continues local operation when Central is unavailable.
5.  Offline access uses locally cached, signed, unexpired authorization
    grants. A disconnected server cannot know about a revocation it has
    not received.
6.  Every actuator has at most one active command at a time. Different
    actuators may execute concurrently.
7.  A command is not successful merely because it was dispatched.
    Physical feedback must confirm the expected state.
8.  If command outcome is uncertain, mark it indeterminate and reconcile
    before releasing its reservation.
9.  Outbox/inbox and idempotent processing provide reliable
    at-least-once synchronization; do not claim exactly-once delivery.
10. NATS gateways do not automatically replicate JetStream streams.
    Stream placement and replication must be explicitly designed.
11. A disconnected NATS leaf connection does not itself guarantee
    buffering. Use local persistence/outbox and, where appropriate,
    local JetStream.
12. NATS WebSockets replace the custom browser WebSocket forwarding
    gateway, not Actix HTTP APIs or backend authorization.
13. Browser clients must never receive shared or unrestricted NATS
    credentials.
14. Alternate NATS URLs do not create an alternate physical network
    path. Document actual network and power failure domains.
15. All important architectural changes require an ADR and human
    approval.

------------------------------------------------------------------------

## 3. Agent roles and ownership

Use one coordinating agent and specialist agents. Agents may be
subagents of the selected coding agent.

  -----------------------------------------------------------------------
  Role                    Primary responsibility  Must not do
                                                  independently
  ----------------------- ----------------------- -----------------------
  Project Architect /     Break down work,        Change frozen
  Tech Lead               maintain contracts,     architecture without
                          approve integration     ADR approval
                          plan, track             
                          dependencies            

  Rust Backend Agent      Actix APIs,             Change shared contracts
                          domain/application      without coordination
                          code, Tokio workers,    
                          NATS integration        

  Database Agent          Schema design, SQL      Apply destructive or
                          migrations, indexes,    production migrations
                          retention, query        
                          performance             

  Frontend Agent          Next.js UI, API         Bypass backend
                          integration, NATS       authorization
                          browser connection,     
                          client state            

  DevOps Agent            Compose, deployment     Deploy to production
                          configuration, CI,      without approval
                          monitoring, backup      
                          automation              

  QA / Reliability Agent  Unit, integration, E2E, Approve its own
                          load, outage and        implementation as the
                          recovery testing        only reviewer

  Security Reviewer       Threat models,          Access production
                          permissions, credential secrets or make
                          handling, offline auth  unapproved
                          review                  security-policy changes
  -----------------------------------------------------------------------

### File ownership and coordination

-   The Architect owns `docs/architecture/`, `docs/decisions/`, shared
    contracts and task decomposition.
-   Database Agent owns migration proposals and `docs/database/`.
-   Backend Agent owns Rust application code and Rust crate tests.
-   Frontend Agent owns `frontend/` and browser tests.
-   DevOps Agent owns `infrastructure/` and CI configuration.
-   QA Agent owns test plans, test harnesses and reliability reports.
-   Security Reviewer reviews security-sensitive changes and records
    findings.

When two agents need the same file, the Architect assigns one
implementer and the other reviewer. Do not allow simultaneous edits to
shared contracts or migrations.

------------------------------------------------------------------------

## 4. Task workflow

The Architect must convert every work package below into small,
trackable tasks before implementation.

### Required workflow

1.  Inspect the repository and current state.
2.  Identify existing work; do not create duplicate tasks.
3.  Create epics for the phases in this plan.
4.  Create individual tasks with owners, dependencies, acceptance
    criteria and test evidence.
5.  Label tasks by phase, component, risk and agent role.
6.  Implement only tasks whose dependencies are complete.
7.  Open a pull request for each coherent change.
8.  Run required automated checks and obtain independent review.
9.  Update documentation and mark the task complete only with evidence.

### Suggested task size

-   Prefer tasks that can be implemented and reviewed in 0.5--2 working
    days.
-   Split tasks larger than 3 working days.
-   Each task should deliver one testable outcome.
-   Avoid tasks such as "build the whole backend" or "finish
    authentication."

### Task status

`Backlog` → `Ready` → `In Progress` → `Review` → `Done`

Use `Blocked` when a dependency, decision or external input is missing.
Record the blocker and the person/agent who can resolve it.

------------------------------------------------------------------------

## 5. Required task template

Every issue/task must use this template:

``` markdown
## Goal
One concrete outcome.

## Context
Relevant architecture and existing implementation.

## Scope
- Included work
- Explicitly excluded work

## Owner
One implementation agent.

## Reviewers
Independent reviewer(s).

## Dependencies
Issue IDs or "None".

## Files / modules likely affected
List expected areas; update if implementation discovers more.

## Acceptance criteria
- [ ] Observable behavior 1
- [ ] Observable behavior 2
- [ ] Failure behavior is defined
- [ ] Authorization and ownership rules are preserved
- [ ] Documentation is updated

## Tests and evidence
Exact commands, test cases, screenshots, logs or benchmark results.

## Risks / open questions
List unresolved decisions. Do not silently guess.

## Definition of done
Implementation, tests, review, docs and migration notes are complete.
```

### Recommended labels

-   `phase:0` through `phase:8`
-   `component:architecture`, `component:backend`, `component:frontend`,
    `component:database`, `component:nats`, `component:infra`,
    `component:security`, `component:testing`
-   `agent:architect`, `agent:backend`, `agent:database`,
    `agent:frontend`, `agent:devops`, `agent:qa`, `agent:security`
-   `priority:P0`, `priority:P1`, `priority:P2`
-   `risk:high`, `risk:medium`, `risk:low`
-   `type:feature`, `type:bug`, `type:docs`, `type:spike`, `type:adr`

------------------------------------------------------------------------

# 6. Epics and task backlog

## EPIC 0 --- Repository discovery and architecture baseline

**Goal:** Establish a reviewed source of truth before major coding.

### Tasks

-   **E0-01 --- Inspect repository and report current state**
    -   Owner: Architect
    -   Acceptance: inventory existing apps, crates, dependencies,
        tests, CI and documentation; identify reusable code and gaps.
    -   Dependency: None.
-   **E0-02 --- Create root `AGENTS.md`**
    -   Owner: Architect
    -   Acceptance: contains architecture invariants, fixed stack,
        coding workflow, security rules and test expectations.
    -   Dependency: E0-01.
-   **E0-03 --- Create architecture document**
    -   Owner: Architect
    -   Acceptance: Central, Edge and Device responsibilities;
        ownership; failure boundaries; deployment topology; data
        authority.
    -   Dependency: E0-01.
-   **E0-04 --- Create ADR process and initial ADRs**
    -   Owner: Architect
    -   Acceptance: document decisions for modular monolith, NATS
        topology, database separation, browser NATS access and telemetry
        retention assumptions.
    -   Dependency: E0-03.
-   **E0-05 --- Define shared identifiers and event envelope**
    -   Owner: Architect + Backend + Database
    -   Acceptance: UUID strategy, tenant/site/device identifiers, event
        ID, schema version, source, aggregate ID, sequence, occurrence
        timestamp and correlation ID documented.
    -   Dependency: E0-03.
-   **E0-06 --- Create initial risk register**
    -   Owner: QA + Security + Architect
    -   Acceptance: network partitions, split-brain, revocation delay,
        duplicate events, clock drift, data loss and resource exhaustion
        documented with mitigations.
    -   Dependency: E0-03.

**Exit criteria:** reviewed architecture baseline, root instructions,
ADR process and shared terminology exist.

------------------------------------------------------------------------

## EPIC 1 --- Monorepo, build system and local development environment

**Goal:** A reproducible developer environment for all three server
roles and the dashboard.

### Tasks

-   **E1-01 --- Create Rust workspace**
    -   Owner: Backend
    -   Acceptance: workspace builds; lint and format commands are
        documented; no duplicated domain implementation.
    -   Dependency: E0-02.
-   **E1-02 --- Create initial shared Rust crate boundaries**
    -   Owner: Backend + Architect
    -   Acceptance: define minimal crates for domain, application,
        infrastructure, database, messaging, auth, synchronization and
        common types. Avoid empty abstractions with no use.
    -   Dependency: E1-01, E0-05.
-   **E1-03 --- Create Central, Edge and Device app entry points**
    -   Owner: Backend
    -   Acceptance: each starts with role-specific configuration and
        health/readiness endpoints.
    -   Dependency: E1-02.
-   **E1-04 --- Create Next.js TypeScript dashboard**
    -   Owner: Frontend
    -   Acceptance: app builds, lint runs, environment configuration is
        documented.
    -   Dependency: E0-02.
-   **E1-05 --- Create Docker Compose development stack**
    -   Owner: DevOps
    -   Acceptance: local PostgreSQL and NATS start with persistent
        development volumes, health checks and documented ports.
    -   Dependency: E0-03.
-   **E1-06 --- Add configuration and secrets conventions**
    -   Owner: DevOps + Security
    -   Acceptance: environment-specific config, secret injection
        guidance, no committed credentials, safe example files.
    -   Dependency: E1-05.
-   **E1-07 --- Add CI pipeline**
    -   Owner: DevOps
    -   Acceptance: Rust format/lint/test, frontend lint/build/test,
        migration checks and security/dependency checks run on pull
        requests.
    -   Dependency: E1-01, E1-04.
-   **E1-08 --- Add local developer documentation**
    -   Owner: DevOps
    -   Acceptance: clean checkout can be built and started using
        documented commands.
    -   Dependency: E1-05, E1-07.

**Exit criteria:** a new developer can clone, configure, build and run
the basic stack.

------------------------------------------------------------------------

## EPIC 2 --- Database foundation and data ownership

**Goal:** Define and implement the first safe schemas and migrations.

### Tasks

-   **E2-01 --- Define Central relational schema**
    -   Owner: Database
    -   Scope: organizations, users, roles, permissions, sites, edge
        registry, device registry, ownership and grants.
    -   Acceptance: keys, constraints, tenant scoping, indexes and
        lifecycle rules documented.
    -   Dependency: E0-05.
-   **E2-02 --- Define Edge relational schema**
    -   Owner: Database
    -   Scope: local user/permission projections, device registry
        projection, presence, latest state, command projection, audit,
        inbox/outbox.
    -   Acceptance: clearly distinguishes Edge projections from Device
        authority.
    -   Dependency: E2-01.
-   **E2-03 --- Define Device relational schema**
    -   Owner: Database
    -   Scope: local identity/grants, sensor and actuator registry,
        configuration, actual state, authoritative command execution,
        hardware events, inbox/outbox.
    -   Acceptance: local operation does not depend on Edge database
        availability.
    -   Dependency: E2-01.
-   **E2-04 --- Design command reservation constraints**
    -   Owner: Database + Backend
    -   Acceptance: partial unique index or equivalent transactional
        mechanism permits only one active command per actuator;
        concurrency race test included.
    -   Dependency: E2-03.
-   **E2-05 --- Design transactional outbox and inbox**
    -   Owner: Database + Backend
    -   Acceptance: event ID deduplication, retry metadata, processing
        state and transactional update patterns documented.
    -   Dependency: E0-05, E2-01.
-   **E2-06 --- Design telemetry schema and partition strategy**
    -   Owner: Database
    -   Acceptance: timestamp, device/sensor identifiers, measurement
        representation, quality metadata, partitioning, indexes and
        retention assumptions documented.
    -   Dependency: E0-03.
-   **E2-07 --- Benchmark TimescaleDB suitability**
    -   Owner: Database + QA
    -   Acceptance: benchmark uses representative message sizes and
        sensor counts; compare ingestion, storage, compression and
        dashboard query latency against target.
    -   Dependency: E2-06, telemetry vertical slice.
-   **E2-08 --- Implement versioned SQLx migrations**
    -   Owner: Database
    -   Acceptance: clean database migration and documented upgrade path
        work; rollback strategy documented where feasible.
    -   Dependency: E2-01 through E2-06.
-   **E2-09 --- Define backup and restore**
    -   Owner: DevOps + Database
    -   Acceptance: backup schedule, retention, restore test and
        recovery objectives documented.
    -   Dependency: E2-08.

**Exit criteria:** schemas reviewed, migrations reproducible, critical
constraints tested, backup/restore procedure demonstrated.

------------------------------------------------------------------------

## EPIC 3 --- NATS topology, permissions and contracts

**Goal:** Secure and test messaging between layers and browser clients.

### Tasks

-   **E3-01 --- Document subject namespace and schema versioning**
    -   Owner: Architect + Backend
    -   Acceptance: subject patterns and event payload envelope
        documented; no ambiguous subject ownership.
    -   Dependency: E0-05.
-   **E3-02 --- Define NATS account and permission model**
    -   Owner: Security + Backend
    -   Acceptance: per-device/edge isolation, publish/subscribe rules,
        command restrictions and browser restrictions documented.
    -   Dependency: E3-01.
-   **E3-03 --- Configure local NATS with JetStream**
    -   Owner: DevOps
    -   Acceptance: reproducible config, health checks, stream and
        consumer examples, persistence volume.
    -   Dependency: E1-05.
-   **E3-04 --- Define Central/Edge gateway topology**
    -   Owner: Architect + DevOps
    -   Acceptance: gateway connectivity, route expectations, failure
        domains and limitations documented.
    -   Dependency: E3-03.
-   **E3-05 --- Define Device leaf connection strategy**
    -   Owner: DevOps + Backend
    -   Acceptance: primary and optional alternate endpoints documented;
        no claim of reachability without independent network path.
    -   Dependency: E3-04.
-   **E3-06 --- Define JetStream stream placement and replication**
    -   Owner: DevOps + Architect
    -   Acceptance: stream ownership, replication, retention, consumer
        policy and cross-cluster synchronization are explicit; gateways
        are not treated as stream replication.
    -   Dependency: E3-04.
-   **E3-07 --- Implement Rust NATS connection and health module**
    -   Owner: Backend
    -   Acceptance: reconnect behavior, bounded work, health status and
        observability tested.
    -   Dependency: E3-03.
-   **E3-08 --- Implement NATS WebSocket browser connection**
    -   Owner: Frontend + Backend
    -   Acceptance: browser connects using scoped credentials,
        subscribes only to permitted subjects, reconnects and refreshes
        credentials.
    -   Dependency: E3-02, E3-03, authentication foundation.
-   **E3-09 --- Test NATS permission boundaries**
    -   Owner: Security + QA
    -   Acceptance: unauthorized publish/subscribe attempts fail in
        automated tests.
    -   Dependency: E3-02, E3-08.

**Exit criteria:** Rust services and browser can connect securely;
permissions and failure behavior are tested.

------------------------------------------------------------------------

## EPIC 4 --- First end-to-end telemetry vertical slice

**Goal:** Simulated device telemetry appears in the Edge dashboard and
is persisted.

### Tasks

-   **E4-01 --- Define telemetry event contract**
    -   Owner: Architect + Backend + Database
    -   Acceptance: device ID, sensor ID, event/sample time, sequence,
        value(s), units, quality and schema version defined.
    -   Dependency: E0-05, E2-06.
-   **E4-02 --- Build device simulator**
    -   Owner: Backend
    -   Acceptance: configurable number of devices/sensors, sampling
        rate, payload size and deterministic test mode.
    -   Dependency: E4-01.
-   **E4-03 --- Implement Device telemetry producer**
    -   Owner: Backend
    -   Acceptance: publishes valid telemetry at configured rate;
        bounded memory and reconnect behavior tested.
    -   Dependency: E3-07, E4-02.
-   **E4-04 --- Implement Edge telemetry consumer**
    -   Owner: Backend
    -   Acceptance: validates, deduplicates where applicable, processes
        bounded batches and exposes ingestion metrics.
    -   Dependency: E3-07, E4-01.
-   **E4-05 --- Implement telemetry batch persistence**
    -   Owner: Database + Backend
    -   Acceptance: batch inserts, partition/index strategy and failure
        retry behavior tested.
    -   Dependency: E2-06, E2-08, E4-04.
-   **E4-06 --- Implement latest-state projection**
    -   Owner: Backend + Database
    -   Acceptance: stale/out-of-order samples cannot overwrite newer
        latest state; source sequence/time policy documented.
    -   Dependency: E4-05.
-   **E4-07 --- Implement historical telemetry API**
    -   Owner: Backend
    -   Acceptance: authenticated range queries, pagination/aggregation
        limits and tenant/device authorization.
    -   Dependency: E4-05.
-   **E4-08 --- Implement live telemetry dashboard**
    -   Owner: Frontend
    -   Acceptance: live readings update through NATS WebSockets;
        historical data loads through API; reconnect resynchronizes
        current state.
    -   Dependency: E3-08, E4-06, E4-07.
-   **E4-09 --- Add telemetry integration tests**
    -   Owner: QA
    -   Acceptance: simulator-to-database-to-browser flow runs in CI or
        a reproducible integration environment.
    -   Dependency: E4-03 through E4-08.

**Exit criteria:** one simulated Device Server sends telemetry; Edge
persists it; dashboard shows live and historical readings.

------------------------------------------------------------------------

## EPIC 5 --- Identity, authorization and offline access

**Goal:** Secure user access across Central, Edge and Device.

### Tasks

-   **E5-01 --- Define identity and role model**
    -   Owner: Architect + Security
    -   Acceptance: organization/site/device scopes, role model,
        permission inheritance and revocation semantics documented.
    -   Dependency: E2-01.
-   **E5-02 --- Implement Central authentication and user management**
    -   Owner: Backend
    -   Acceptance: secure password hashing, sessions/tokens, account
        status and audit events.
    -   Dependency: E2-01, E2-08.
-   **E5-03 --- Implement Edge user and permission projection sync**
    -   Owner: Backend + Database
    -   Acceptance: versioned, idempotent updates; revoked/expired
        grants handled; no local privilege escalation.
    -   Dependency: E2-02, E5-01.
-   **E5-04 --- Implement signed offline grant issuance**
    -   Owner: Backend + Security
    -   Acceptance: signed scope, subject, issuer, issue time, expiry,
        grant ID and key ID; key rotation plan documented.
    -   Dependency: E5-01.
-   **E5-05 --- Implement Device offline grant verification**
    -   Owner: Backend + Security
    -   Acceptance: verifies signature, expiry, issuer, scope and
        account state; cannot extend grant locally.
    -   Dependency: E2-03, E5-04.
-   **E5-06 --- Implement local login and session management**
    -   Owner: Backend
    -   Acceptance: password hash verification, short-lived local
        session, logout and expiry behavior.
    -   Dependency: E5-05.
-   **E5-07 --- Implement device/resource authorization middleware**
    -   Owner: Backend
    -   Acceptance: API operations enforce resource-level permissions at
        each layer.
    -   Dependency: E5-02, E5-03, E5-05.
-   **E5-08 --- Implement scoped NATS credential/token issuance**
    -   Owner: Backend + Security
    -   Acceptance: browser credentials are short-lived and
        subject-scoped; no shared admin credentials; refresh and
        revocation behavior tested.
    -   Dependency: E3-02, E5-07.
-   **E5-09 --- Implement cross-edge authorization checks**
    -   Owner: Backend + Security
    -   Acceptance: Edge B can request authorized access to Edge A-owned
        device without changing ownership; unauthorized access fails.
    -   Dependency: E5-07, E6-04.
-   **E5-10 --- Security test authentication and offline boundaries**
    -   Owner: Security + QA
    -   Acceptance: expired grants, revoked grants after
        synchronization, tampered grants, disabled accounts and
        wrong-resource access are tested.
    -   Dependency: E5-04 through E5-09.

**Exit criteria:** authorized users can work online and within grant
limits offline; cross-edge access is permission-controlled.

------------------------------------------------------------------------

## EPIC 6 --- Actuator command and physical feedback lifecycle

**Goal:** Safely issue and reconcile actuator commands.

### Tasks

-   **E6-01 --- Define command and result contracts**
    -   Owner: Architect + Backend
    -   Acceptance: command ID, device/actuator IDs, issuer, payload,
        expiry, idempotency key, correlation ID and result states
        defined.
    -   Dependency: E0-05.
-   **E6-02 --- Implement command API and authorization**
    -   Owner: Backend
    -   Acceptance: authenticated request validates ownership,
        permission, target and payload; returns `202 Accepted` for
        accepted asynchronous commands.
    -   Dependency: E5-07, E6-01.
-   **E6-03 --- Implement atomic actuator reservation**
    -   Owner: Database + Backend
    -   Acceptance: concurrent same-actuator requests produce one
        accepted reservation and deterministic busy responses; different
        actuators can proceed concurrently.
    -   Dependency: E2-04, E6-02.
-   **E6-04 --- Implement Edge command outbox and delivery**
    -   Owner: Backend
    -   Acceptance: command and outbox commit atomically; publish
        retries safely; delivery is deduplicated.
    -   Dependency: E2-05, E3-06, E6-03.
-   **E6-05 --- Implement Device command inbox and validation**
    -   Owner: Backend + Security
    -   Acceptance: validates event ID, signature/authorization context,
        target, expiry, interlocks and duplicate delivery before
        execution.
    -   Dependency: E2-03, E6-01, E6-04.
-   **E6-06 --- Implement bounded hardware command dispatcher**
    -   Owner: Backend
    -   Acceptance: bounded queues, per-actuator serialization and
        independent concurrency across actuators.
    -   Dependency: E6-05.
-   **E6-07 --- Integrate existing Tokio broadcast hardware feedback**
    -   Owner: Backend
    -   Acceptance: one controlled listener consumes state-change
        events; sequence/order and `Lagged` recovery behavior are
        handled.
    -   Dependency: E6-06.
-   **E6-08 --- Implement command/feedback correlation**
    -   Owner: Backend + QA
    -   Acceptance: capture dispatch baseline sequence; only later
        matching feedback can confirm expected state; unsolicited or
        mismatched feedback does not falsely complete a command.
    -   Dependency: E6-07.
-   **E6-09 --- Implement timeout and indeterminate reconciliation**
    -   Owner: Backend
    -   Acceptance: uncertain outcomes retain actuator reservation until
        state reconciliation; no unsafe automatic retry.
    -   Dependency: E6-08.
-   **E6-10 --- Implement Device result outbox and Edge projection**
    -   Owner: Backend + Database
    -   Acceptance: result survives Edge outage, is replayed
        idempotently and updates Edge projection.
    -   Dependency: E2-05, E6-09.
-   **E6-11 --- Implement actuator dashboard controls**
    -   Owner: Frontend
    -   Acceptance: displays actual state separately from desired state
        and command status; busy, pending, confirmed and indeterminate
        states are clear.
    -   Dependency: E6-02, E6-10.
-   **E6-12 --- Test command races and hardware failure cases**
    -   Owner: QA
    -   Acceptance: same-actuator race, different-actuator concurrency,
        no-op command, mismatch feedback, missing feedback, listener lag
        and restart recovery are tested.
    -   Dependency: E6-03 through E6-11.

**Exit criteria:** command lifecycle is durable, serialized per actuator
and confirmed by physical feedback.

------------------------------------------------------------------------

## EPIC 7 --- Offline operation and synchronization

**Goal:** Preserve local autonomy and reconcile data after outages.

### Tasks

-   **E7-01 --- Define sync event ownership and conflict policy**
    -   Owner: Architect + Database
    -   Acceptance: authoritative owner for every aggregate, versioning
        and conflict policy documented.
    -   Dependency: E0-03, E0-05.
-   **E7-02 --- Implement Device durable local outbox**
    -   Owner: Backend + Database
    -   Acceptance: important events commit with local state and survive
        process/network restart.
    -   Dependency: E2-05, E2-08.
-   **E7-03 --- Implement Edge inbox/outbox**
    -   Owner: Backend + Database
    -   Acceptance: deduplicates incoming events and persists outgoing
        events transactionally.
    -   Dependency: E2-02, E2-05.
-   **E7-04 --- Implement retry, backoff and acknowledgement**
    -   Owner: Backend
    -   Acceptance: bounded retries, backoff, poison-event handling,
        observability and explicit ACK semantics.
    -   Dependency: E7-02, E7-03.
-   **E7-05 --- Implement local dashboard/API on Device**
    -   Owner: Backend + Frontend
    -   Acceptance: local LAN client can authenticate and view/control
        authorized local devices while Edge is unavailable.
    -   Dependency: E5-06, E6-02, E4-08.
-   **E7-06 --- Implement split-horizon routing and local TLS plan**
    -   Owner: DevOps + Security
    -   Acceptance: same application domain can route site-local clients
        to local Edge and external clients to Central; local HTTPS
        certificate/trust and CORS behavior documented.
    -   Dependency: E1-06, E5-08.
-   **E7-07 --- Implement reconnect reconciliation**
    -   Owner: Backend + Database
    -   Acceptance: replay is idempotent, ordering/version conflicts are
        handled, and ownership rules remain intact.
    -   Dependency: E7-04.
-   **E7-08 --- Test Edge and Central outages**
    -   Owner: QA
    -   Acceptance: Device control continues, local data is retained,
        local access works within grants, and synchronization resumes
        after recovery.
    -   Dependency: E7-05, E7-07.

**Exit criteria:** demonstrate offline autonomy and safe eventual
synchronization.

------------------------------------------------------------------------

## EPIC 8 --- Multi-edge, central coordination and availability

**Goal:** Operate multiple sites while respecting ownership and real
network boundaries.

### Tasks

-   **E8-01 --- Deploy two independent Edge environments**
    -   Owner: DevOps
    -   Acceptance: separate configs, NATS clusters and databases;
        reproducible deployment.
    -   Dependency: E1-05, E3-04.
-   **E8-02 --- Implement Central site/edge/device registry**
    -   Owner: Backend + Database
    -   Acceptance: authoritative ownership and lifecycle registry;
        auditable changes.
    -   Dependency: E2-01, E5-01.
-   **E8-03 --- Implement cross-edge request routing**
    -   Owner: Backend + DevOps
    -   Acceptance: Edge B can route authorized request to Edge A/device
        using configured routes; failure behavior is explicit.
    -   Dependency: E5-09, E8-01.
-   **E8-04 --- Implement Central projections and analytics ingestion**
    -   Owner: Backend + Database
    -   Acceptance: versioned projections, duplicate handling and
        per-site data ownership rules.
    -   Dependency: E7-07, E8-02.
-   **E8-05 --- Implement browser/server reconnect and endpoint
    selection**
    -   Owner: Frontend + DevOps
    -   Acceptance: detects connection loss, retries healthy configured
        endpoint, refreshes credentials and resynchronizes view state.
    -   Dependency: E3-08, E7-06.
-   **E8-06 --- Test Edge A failure with alternate network route**
    -   Owner: QA + DevOps
    -   Acceptance: remote access succeeds only where independent
        device/network route exists; otherwise system clearly reports
        unreachable while local autonomy remains.
    -   Dependency: E8-03.
-   **E8-07 --- Document and test failure domains**
    -   Owner: Architect + QA
    -   Acceptance: process, host, storage, power and network failures
        distinguished; no unsupported HA claims.
    -   Dependency: E8-01 through E8-06.

**Exit criteria:** cross-edge access and recovery work under explicitly
tested network conditions.

------------------------------------------------------------------------

## EPIC 9 --- Performance, reliability and production readiness

**Goal:** Validate system capacity and operational safety.

### Tasks

-   **E9-01 --- Define telemetry benchmark workload**
    -   Owner: QA + Database
    -   Acceptance: sample count, payload bytes, number of sensors per
        message, write rate, query mix and retention specified.
    -   Dependency: E4-01.
-   **E9-02 --- Load test 5,000+ messages/second**
    -   Owner: QA
    -   Acceptance: sustained test report includes throughput, latency
        percentiles, CPU, memory, DB write latency, NATS pending/backlog
        and dropped messages.
    -   Dependency: E4-09, E9-01.
-   **E9-03 --- Load test 100+ concurrent dashboard users**
    -   Owner: QA + Frontend
    -   Acceptance: report browser connection count, message fan-out,
        API latency and reconnect behavior.
    -   Dependency: E4-08.
-   **E9-04 --- Test 500+ simulated Device Servers**
    -   Owner: QA + DevOps
    -   Acceptance: connection count, reconnect storms, resource use and
        message throughput measured.
    -   Dependency: E4-02, E3-07.
-   **E9-05 --- Test database and NATS failure**
    -   Owner: QA + DevOps
    -   Acceptance: restart, node loss, storage pressure and recovery
        behavior tested; data loss boundaries documented.
    -   Dependency: E2-09, E3-06.
-   **E9-06 --- Test network partitions with Toxiproxy**
    -   Owner: QA
    -   Acceptance: Edge/Central/Device link interruptions, latency,
        packet loss and recovery tested.
    -   Dependency: E7-08, E8-07.
-   **E9-07 --- Add production observability**
    -   Owner: DevOps
    -   Acceptance: metrics, structured logs, traces, dashboards and
        alerts cover APIs, NATS, database, sync backlog and command
        lifecycle.
    -   Dependency: E1-07, E3-07.
-   **E9-08 --- Security review and threat model**
    -   Owner: Security
    -   Acceptance: review authentication, NATS permissions, command
        authorization, secrets, TLS, tenant isolation and offline risk.
    -   Dependency: E5-10, E6-12, E8-07.
-   **E9-09 --- Production deployment and recovery runbooks**
    -   Owner: DevOps + Architect
    -   Acceptance: deployment, upgrade, rollback, backup restore,
        certificate rotation and incident runbooks tested.
    -   Dependency: E9-05, E9-07, E9-08.

**Exit criteria:** performance evidence, failure-test evidence, security
review and operational runbooks are accepted.

------------------------------------------------------------------------

# 7. Dependency order

The main dependency chain is:

``` text
EPIC 0: Architecture and contracts
          |
          v
EPIC 1: Repository and infrastructure
          |
          +-------------------+
          |                   |
          v                   v
EPIC 2: Database          EPIC 3: NATS
          |                   |
          +---------+---------+
                    |
                    v
          EPIC 4: Telemetry slice
                    |
                    v
          EPIC 5: Authentication
                    |
             +------+------+
             |             |
             v             v
      EPIC 6: Commands  EPIC 7: Offline sync
             |             |
             +------+------+
                    |
                    v
          EPIC 8: Multi-edge
                    |
                    v
          EPIC 9: Performance and production
```

Some work can run in parallel after contracts are stable:

-   Database schema design and NATS configuration.
-   Frontend dashboard shell and backend telemetry ingestion.
-   CI setup and documentation.
-   Security threat modeling and test strategy.

Do not parallelize tasks that are changing the same contracts, migration
files or shared interfaces.

------------------------------------------------------------------------

# 8. Definition of done --- project-wide

A task is not complete until:

-   [ ] Acceptance criteria are met.
-   [ ] Automated tests cover expected behavior.
-   [ ] Relevant failure cases are tested.
-   [ ] Authorization and ownership rules are preserved.
-   [ ] Database migrations are included and reviewed when required.
-   [ ] Logs, metrics and errors are useful and do not leak secrets.
-   [ ] Documentation and contracts are updated.
-   [ ] Independent review is complete.
-   [ ] CI checks pass.
-   [ ] Remaining risks and limitations are recorded.

A phase is not complete just because its code has been written. The
phase exit criteria must be demonstrated.

------------------------------------------------------------------------

# 9. First task batch --- create these issues now

The Architect should create these initial tasks first, in this order:

1.  E0-01 --- Inspect repository and report current state.
2.  E0-02 --- Create root `AGENTS.md`.
3.  E0-03 --- Create architecture document.
4.  E0-05 --- Define shared identifiers and event envelope.
5.  E0-04 --- Create ADR process and initial ADRs.
6.  E1-01 --- Create Rust workspace.
7.  E1-04 --- Create Next.js TypeScript dashboard.
8.  E1-05 --- Create Docker Compose development stack.
9.  E1-07 --- Add CI pipeline.
10. E2-01/E2-02/E2-03 --- Draft Central, Edge and Device database
    schemas.
11. E3-01/E3-02 --- Define NATS subjects and permissions.

The Architect must inspect the repository before creating these tasks
and must link dependencies rather than creating duplicate or
already-completed work.

------------------------------------------------------------------------

# 10. Prompt for the coordinating AI agent

Use this as the first task for the main agent:

> You are the Project Architect and Technical Lead for this Industrial
> IoT Platform.
>
> Read this task plan and the repository's `AGENTS.md` if it exists.
> First inspect the repository and identify existing implementation,
> documentation, tests and infrastructure.
>
> Your immediate assignment is backlog creation and planning, not full
> application implementation.
>
> 1.  Convert every applicable task in this document into a GitHub Issue
>     or the configured project task tracker.
> 2.  Create epics for EPIC 0 through EPIC 9.
> 3.  Add owner, reviewers, phase, component, priority, dependencies,
>     acceptance criteria and test evidence to each issue.
> 4.  Split tasks that are too large into reviewable units.
> 5.  Mark tasks already completed or partially implemented accurately;
>     do not duplicate them.
> 6.  Identify missing decisions as ADR proposals or blocked tasks.
> 7.  Create a dependency graph and recommend the first sprint.
> 8.  Assign specialist agents only after task boundaries and shared
>     contracts are clear.
> 9.  Do not deploy to production, access production secrets, or perform
>     destructive operations.
> 10. Report the created issue links, dependency blockers, proposed
>     first sprint and any changes you recommend to this plan.
>
> Do not silently change the fixed technology stack or architecture
> invariants. Obtain human approval for architectural changes.

------------------------------------------------------------------------

## 11. First sprint success criteria

The first sprint should be considered successful when:

-   A clean checkout builds.
-   Rust workspace and Next.js app exist.
-   PostgreSQL and NATS start through Docker Compose.
-   Central, Edge and Device applications start with health endpoints.
-   Initial migrations run.
-   Shared event envelope and NATS subject conventions are documented.
-   CI checks run on pull requests.
-   The first telemetry vertical-slice tasks are ready for
    implementation.

**Do not start with the entire authentication system, all actuator logic
or production high availability. First prove the foundation and the
telemetry path.**
