# Industrial IoT Platform — Agent Instructions

## Mission

Build and maintain a distributed industrial IoT platform with Central, Edge/Site, and Device server roles.

## Fixed stack

- Rust, Tokio, Actix Web, `async-nats`
- NATS, JetStream, NATS WebSockets
- PostgreSQL and SQLx
- TimescaleDB only after benchmark evidence and ADR approval
- Next.js, TypeScript, Zustand, TanStack Query
- Docker Compose and Ansible
- NGINX or HAProxy
- Prometheus, Grafana, Loki, OpenTelemetry
- k6 and Toxiproxy

Do not introduce Redis, MongoDB, Axum, Tauri, or a microservice for every module without an approved ADR.

## Architecture invariants

1. Device Server is authoritative for physical state and actuator execution.
2. Edge and Central store projections; they do not directly manipulate hardware.
3. Device continues local control and telemetry collection when disconnected.
4. Edge continues local operation when disconnected from Central.
5. Offline access uses locally cached, signed, unexpired authorization grants.
6. One active command maximum per actuator; different actuators may execute concurrently.
7. Command success requires physical feedback.
8. Uncertain outcomes are indeterminate until reconciled.
9. Outbox/inbox and idempotent processing provide at-least-once synchronization.
10. NATS gateways do not automatically replicate JetStream streams.
11. Browser clients receive short-lived, subject-scoped credentials and never shared admin credentials.
12. Important architectural changes require an ADR and human approval.

## Repository workflow

- Inspect existing work before creating tasks or implementation.
- Keep shared contracts and migrations under Architect coordination.
- Assign one implementer and independent reviewer.
- Implement only tasks with completed dependencies.
- Prefer 0.5–2 day tasks and split work larger than three days.
- Use the required issue template in `docs/tracker-ready-backlog.md`.
- Never silently change the fixed stack or architecture invariants.
- Never deploy to production or access production secrets.

## Data and authorization rules

- Tenant, site, edge, device, and event identifiers must be stable and documented.
- Preserve resource ownership and authorization scope across cross-edge routing.
- Local revocation is effective only after received synchronization.
- API authorization must be resource-level, not only role-level.
- Never log secrets, private keys, credentials, or authorization tokens.

## Change requirements

- Database migrations must be reversible or have a documented downgrade/restore strategy.
- Physical command changes require safety tests and independent review.
- Shared event and NATS contract changes require contract review.
- Update architecture, database, runbook, and test documentation with implementation.

## Definition of done

- Acceptance criteria pass.
- Relevant unit, integration, failure, and authorization tests pass.
- Independent review is complete.
- CI checks pass.
- Remaining risks are documented.
- Documentation and migration notes are complete.
