# Industrial IoT Platform — Tracker-Ready Backlog

**Status:** Backlog created from `industrial_iot_ai_agent_task_plan.md`  
**Repository state:** Initial baseline and local development foundation have been started; no database migrations or telemetry implementation exist.

## Progress

| Task | Status | Evidence |
|---|---|---|
| E0-01 — Inspect repository | Done | Repository inventory, architecture baseline, crates, dashboard, Dockerfiles, and CI are present. |
| E0-02 — Create root `AGENTS.md` | Done | `AGENTS.md` documents the fixed stack, authority invariants, workflow, testing, security, and definition of done. |
| E0-03 — Create architecture document | Done | `docs/architecture/README.md` documents server roles, authority boundaries, topology, synchronization, and pending decisions. |
| E0-04 — Create ADR process and initial ADRs | Partial | ADR records and the modular-monolith proposal exist; required human approval and unresolved topology, data, browser-NATS, and retention ADRs remain. |
| E0-05 — Define identifiers and event envelope | Partial | `shared-types` contains a versioned `EventEnvelope` JSON round-trip test; stable identifier rules, validation, authority examples, and contract review remain. |
| E1-01 — Create Rust workspace | Done | Central, Edge, Device, and shared crates are in the workspace; `cargo test --workspace` passes 7 unit tests. |
| E1-03 — Create Central, Edge, and Device entry points | Partial | Each role exposes `/health` and `/ready` with role-specific CORS, but clean configuration, observability, and server integration boundaries remain incomplete. |
| E1-04 — Create dashboard | Partial | Next.js App Router shell, Zustand, TanStack Query, shadcn/ui components, responsive styles, Vitest, and Playwright are present. The latest production build is blocked by a syntax/type error in `frontend/src/components/ui/button.tsx`; repair and rerun lint/test/build/E2E before closure. |
| E1-05 — Create Docker Compose stack | Done | PostgreSQL, JetStream NATS, all three server definitions, Dockerfiles, volumes, and health checks exist. CI builds the stack, waits for services, and verifies all three `/ready` endpoints. |
| E1-07 — Add CI pipeline | Partial | GitHub Actions includes Rust format/lint/test, SQLx migration apply/info, frontend shadcn/lint/unit/build, Playwright E2E, and Compose build/wait/readiness. Closure requires the current Next.js build blocker and a clean CI run to pass. |

## First prototype runtime proof

| Surface | Evidence | Status |
|---|---|---|
| Docker | CI builds and starts PostgreSQL, JetStream NATS, Central, Edge, and Device; Docker Desktop reports an available Linux engine locally. Compose includes health checks and named volumes. | Complete for infrastructure prototype; local container cleanup/reporting is reproducible through CI. |
| NATS | Compose starts `nats:2.11-alpine` with JetStream, persistence, and monitoring on port `8222`; no Rust application code currently connects to NATS. | Partial: infrastructure exists, but pub/sub, streams/consumers, and reconnect behavior are unimplemented. |
| Dashboard | Next.js App Router dashboard polls all three `/health` and `/ready` endpoints through TanStack Query and displays loading, error, offline, and retry states. | Partial: component test and Playwright specs are configured, but the latest `pnpm build` fails at `frontend/src/components/ui/button.tsx` and needs closure. |
| CORS | Central, Edge, and Device Actix apps allow only configured localhost dashboard origins for `GET` and have allowed-origin integration tests. | Complete for localhost prototype CORS behavior; production split-horizon/TLS CORS remains in EPIC 7. |

**Proof commands:**

```powershell
docker compose config --quiet
docker compose up --build --wait
curl.exe -fsS http://127.0.0.1:8080/health
curl.exe -fsS http://127.0.0.1:8081/health
curl.exe -fsS http://127.0.0.1:8082/health
curl.exe -fsS http://127.0.0.1:8222/healthz
cd frontend
pnpm lint
pnpm build
pnpm dev
```

Record actual output, container status, and dashboard screenshots only after the commands complete. Treat a dashboard endpoint check as runtime proof only when CORS headers are visible for a browser-origin request.

The tracker-ready next-sprint decomposition is maintained in [implementation-roadmap.md](implementation-roadmap.md), covering EPIC 2-8 with 0.5-2 day tasks.

## EPIC 0 — Repository discovery and architecture baseline

### E0-02 — Create root `AGENTS.md`

**Goal:** Establish repository-wide engineering rules derived from the architecture plan.

**Owner:** Project Architect  
**Reviewers:** Security, Rust Backend  
**Dependencies:** E0-01  
**Priority:** P0  
**Labels:** `phase:0`, `component:architecture`, `risk:high`, `agent:architect`

**Acceptance criteria**
- [ ] Architecture invariants and fixed stack are documented.
- [ ] Central, Edge, and Device ownership boundaries are explicit.
- [ ] Coding, testing, migration, security, and review workflows are included.
- [ ] Independent review is complete.

### E0-03 — Create architecture document

**Goal:** Define the Central, Edge, and Device responsibilities and deployment topology.

**Owner:** Project Architect  
**Reviewers:** Backend, Database, DevOps, Security  
**Dependencies:** E0-01  
**Priority:** P0  
**Labels:** `phase:0`, `component:architecture`, `risk:high`, `agent:architect`

**Acceptance criteria**
- [ ] Server-role responsibilities and data authorities are documented.
- [ ] Failure boundaries and routing topology are documented.
- [ ] Offline behavior and synchronization ownership are defined.
- [ ] Architecture document is reviewed.

### E0-04 — Create ADR process and initial ADRs

**Goal:** Record foundational architecture decisions and require human approval for changes.

**Owner:** Project Architect  
**Reviewers:** Backend, Database, DevOps, Security  
**Dependencies:** E0-03  
**Priority:** P0  
**Labels:** `phase:0`, `type:adr`, `component:architecture`, `risk:high`, `agent:architect`

**Acceptance criteria**
- [ ] ADR template and approval workflow exist.
- [ ] Modular monolith, NATS topology, database ownership, browser NATS access, and retention assumptions have ADRs or explicit pending proposals.
- [ ] Fixed stack and architectural invariant changes are blocked without approval.

### E0-05 — Define shared identifiers and event envelope

**Goal:** Define stable identifiers and versioned event metadata shared across layers.

**Owner:** Project Architect  
**Reviewers:** Rust Backend, Database  
**Dependencies:** E0-03  
**Priority:** P0  
**Labels:** `phase:0`, `component:architecture`, `risk:high`, `agent:architect`

**Acceptance criteria**
- [ ] UUID strategy and organization/site/device identifiers are documented.
- [ ] Event ID, schema version, source, aggregate ID, sequence, timestamps, and correlation ID are defined.
- [ ] Authority and ownership rules are included.
- [ ] Contract examples and validation rules exist.

### E0-06 — Create initial risk register

**Goal:** Document high-risk partition, split-brain, clock, and loss scenarios with mitigations.

**Owner:** QA  
**Reviewers:** Security, Project Architect  
**Dependencies:** E0-03  
**Priority:** P1  
**Labels:** `phase:0`, `component:security`, `risk:high`, `agent:qa`

**Acceptance criteria**
- [ ] Network partitions, split-brain, revocation delay, duplicates, clock drift, data loss, and resource exhaustion are listed.
- [ ] Each risk has likelihood, impact, mitigation, owner, and open status.

## EPIC 1 — Monorepo and local development

### E1-01 — Create Rust workspace

**Goal:** Establish a buildable Rust workspace with documented quality commands.

**Owner:** Rust Backend  
**Reviewers:** Project Architect  
**Dependencies:** E0-02  
**Priority:** P0  
**Labels:** `phase:1`, `component:backend`, `risk:medium`, `agent:backend`

**Acceptance criteria**
- [ ] Workspace builds and tests pass.
- [ ] Format and lint commands are documented.
- [ ] Crate boundaries avoid duplicated domain implementation.

### E1-04 — Create Next.js dashboard shell

**Goal:** Establish a buildable dashboard with documented environment conventions.

**Owner:** Frontend  
**Reviewers:** Project Architect, Security  
**Dependencies:** E0-02  
**Priority:** P0  
**Labels:** `phase:1`, `component:frontend`, `risk:medium`, `agent:frontend`

**Acceptance criteria**
- [ ] Application builds and starts.
- [ ] Lint and test commands run locally and in CI.
- [ ] Environment configuration excludes committed credentials.

### E1-05 — Create Docker Compose development stack

**Goal:** Reproducibly start PostgreSQL and NATS for local development.

**Owner:** DevOps  
**Reviewers:** Database, Security  
**Dependencies:** E0-03  
**Priority:** P0  
**Labels:** `phase:1`, `component:infra`, `risk:medium`, `agent:devops`

**Acceptance criteria**
- [ ] PostgreSQL and NATS start with health checks.
- [ ] Persistent development volumes are configured.
- [ ] Ports and startup commands are documented.
- [ ] No credentials are committed.

### E1-07 — Add CI pipeline

**Goal:** Automatically verify Rust, frontend, migrations, and security checks.

**Owner:** DevOps  
**Reviewers:** Backend, Frontend, Database, Security  
**Dependencies:** E1-01, E1-04  
**Priority:** P0  
**Labels:** `phase:1`, `component:infra`, `risk:medium`, `agent:devops`

**Acceptance criteria**
- [ ] Pull requests run format, lint, test, build, migration-check, dependency, and security jobs as applicable.
- [ ] CI is reproducible from a clean checkout.

## EPIC 2 and 3 foundation tasks

### E2-01/E2-02/E2-03 — Draft Central, Edge, and Device schemas

**Owner:** Database  
**Reviewers:** Project Architect, Backend, Security  
**Dependencies:** E0-05  
**Priority:** P0  
**Labels:** `phase:2`, `component:database`, `risk:high`, `agent:database`

**Acceptance criteria**
- [ ] Central, Edge, and Device data ownership is explicit.
- [ ] Keys, tenant scoping, constraints, indexes, and lifecycle rules are documented.
- [ ] Edge and Central remain projections rather than physical authority.
- [ ] Local Device operation does not depend on Edge database availability.

### E3-01/E3-02 — Define NATS subjects and permissions

**Owner:** Project Architect and Security  
**Reviewers:** Backend, DevOps  
**Dependencies:** E0-05  
**Priority:** P0  
**Labels:** `phase:3`, `component:nats`, `risk:high`, `agent:architect`

**Acceptance criteria**
- [ ] Subject namespace and event schema versioning are documented.
- [ ] Device, Edge, Central, and browser publish/subscribe boundaries are explicit.
- [ ] Browser credentials cannot receive shared or unrestricted access.
- [ ] Permission tests are defined.

## Dependency order

```text
E0-01 (Done)
  ├── E0-02 ──> E1-01 ──┐
  │                     ├── E1-07
  │              E1-04 ─┘
  └── E0-03 ──> E0-04
       └──────> E0-05 ──> E2-01/02/03
                  └─────> E3-01/02
       └──────> E0-06
  └── E1-05
```

## Recommended first sprint

1. E0-02 — Root `AGENTS.md`
2. E0-03 — Architecture baseline
3. E0-05 — Shared identifiers and event envelope
4. E0-04 — ADR process and initial proposals
5. E1-01 — Rust workspace
6. E1-04 — Dashboard shell
7. E1-05 — Docker Compose stack
8. E1-07 — CI pipeline
9. E2-01/02/03 — Initial schema drafts
10. E3-01/02 — NATS subjects and permissions

## Blockers and decisions

- **Blocker:** The dashboard production build currently fails in `frontend/src/components/ui/button.tsx`; frontend build and CI closure are blocked until that syntax/type issue is repaired.
- **Blocker:** No live Rust `async-nats` implementation exists, so NATS pub/sub, JetStream, and reconnect behavior remain blocked behind EPIC 3.
- **Blocker:** Database foundation migrations exist, but reviewed Central/Edge/Device ownership, constraints, and outbox/inbox implementation must be completed before EPIC 2 is marked Done.
- **Blocker:** No `async-nats` connection, JetStream stream, or browser credential/NATS WebSocket implementation exists.
- **Blocker:** Frontend has no component test or Playwright setup, and the package `test` script is a placeholder.
- **Decision:** Finalize whether `TimescaleDB` is included after benchmark evidence rather than as an initial assumption.
- **Decision:** Human approval is required for the Central/Edge/Device modular boundary, NATS topology, database ownership, browser NATS access, and retention assumptions.
- **Decision:** Confirm whether external issue-tracker creation is wanted; no tracker integration is currently configured.

## Explicit exclusions

- No application implementation in this planning batch.
- No production deployment or production-secret access.
- No destructive database operations.
- No authentication, actuator commands, HA, or multi-edge implementation before foundation tasks complete.
