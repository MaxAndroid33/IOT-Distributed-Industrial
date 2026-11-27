# Incident Response Runbook

## Scope

Use this runbook for local or controlled incidents. Do not access production secrets or unauthorized production systems.

## Triage

1. Declare incident start and affected tenant/site/edge/device scope.
2. Preserve timestamps, git commit, image digests, service logs, health/readiness state, and container status.
3. Check Central, Edge, and Device independently. Do not infer health from Central alone.
4. Check PostgreSQL, NATS JetStream, network paths, disk, CPU, memory, and recent certificate/configuration changes.
5. Stop further rollout or destructive cleanup.

## Key incidents

### Service unavailable

- Query `/health` and `/ready`.
- Check dependency health and restart counts.
- Drain/release traffic only to ready instances.
- If readiness is blocked, inspect structured logs with correlation and replay identifiers.

### Partition or reconnect

- Confirm Edge and Device continue local operation.
- Measure outbox/inbox backlog and slow consumers.
- Reconcile only through idempotent event IDs.
- Preserve physical state; an uncertain command outcome is indeterminate until feedback reconciles it.

### Duplicate delivery or side effects

- Capture duplicate event IDs and outcome counts.
- Preserve logs and database rows.
- Do not rerun the side effect without an idempotency key and reconciliation review.

### Data loss or corruption

- Stop writes where safe, preserve backups/snapshots, and open the incident record.
- Follow `backup-restore.md`; use forward repair before destructive rollback.
- Quantify affected telemetry, commands, grants, and projections.

### Certificate or authorization failure

- Check certificate chain, expiry, SAN, trust bundle, and resource-level authorization scope.
- Revoke or rotate only through the authorized secret and certificate system.
- Preserve offline grant expiry and revocation synchronization evidence.

## Communication and evidence

Record:

- UTC detection, containment, recovery, and closure.
- Stable resource identifiers and failure domains.
- Exact commands/actions with outputs reduced of secrets.
- Backlog, duplicate, data-loss, latency, and restart counts.
- Rollback or restore snapshots and migration versions.
- Independent review findings and residual risks.

Never publish passwords, private keys, bearer tokens, browser credentials, or production endpoints.

## Closure

Close only after readiness and reconciliation checks pass. Attach a signed or independently reviewed evidence summary and list every remaining risk and follow-up owner.
