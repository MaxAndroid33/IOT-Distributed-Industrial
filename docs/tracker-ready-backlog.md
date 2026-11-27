# Industrial IoT Platform — Tracker-Ready Backlog

**Status:** Backlog created from `industrial_iot_ai_agent_task_plan.md`  
**Repository state:** Initial baseline and local development foundation have been started; no database migrations or telemetry implementation exist.

## Progress

| Task | Status | Evidence |
|---|---|---|
| E0-01 — Inspect repository | Done | Only tracked implementation artifact is the task plan; no source or infrastructure files exist. |
| E0-02 — Create root `AGENTS.md` | Done | `AGENTS.md` added with stack, invariants, workflow, and definition of done. |
| E0-03 — Create architecture document | Done | `docs/architecture/README.md` documents roles, authority, topology, synchronization, and pending decisions. |
| E0-05 — Define identifiers and event envelope | Partial | Initial `EventEnvelope` type exists; full identifiers and contract validation remain. |
| E0-04 — Create ADR process and initial ADRs | Partial | ADR process and modular-monolith proposal exist; human approval and remaining ADRs remain. |
| E1-01 — Create Rust workspace | Done | Central, Edge, Device, and shared crates compile and test successfully. |
| E1-04 — Create dashboard | Done | Next.js TypeScript dashboard installs, lints, and builds successfully. |
| E1-05 — Create Docker Compose stack | Partial | PostgreSQL, NATS, server definitions, and Dockerfiles exist; runtime startup remains to validate. |
| E1-07 — Add CI pipeline | Done | GitHub Actions runs Rust, frontend, and Compose checks. |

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

- **Blocker:** No repository implementation exists; E0-02 and E0-03 are the true starting dependencies.
- **Decision:** Finalize whether `TimescaleDB` is included after benchmark evidence rather than as an initial assumption.
- **Decision:** Approve the Central/Edge/Device modular boundary and NATS topology through ADRs.
- **Decision:** Confirm whether external issue-tracker creation is wanted; no tracker integration is currently configured.

## Explicit exclusions

- No application implementation in this planning batch.
- No production deployment or production-secret access.
- No destructive database operations.
- No authentication, actuator commands, HA, or multi-edge implementation before foundation tasks complete.
