# Rollback Runbook

## Scope

Rollback is a controlled recovery procedure, not permission to deploy to production.

## Decision points

Start rollback for:

- `/ready` remains failing after startup or dependency recovery.
- Crashes or restarts exceed the approved failure threshold.
- Migrations are incompatible with the previous binary.
- Backlog grows without drain or replay stalls.
- Duplicate or missing command/telemetry outcomes are observed.
- Security, certificate, or authorization behavior regresses.

Do not roll back a physical command state without reconciling feedback. An uncertain outcome remains indeterminate until reconciled.

## Procedure

1. Stop traffic expansion and preserve logs, image IDs, migration versions, and timestamps.
2. Route traffic away from unhealthy instances.
3. Restore application configuration and image digests for the last known good release.
4. Reconcile remaining outbox/inbox work before starting old binaries if the schema has changed.
5. Apply a migration downgrade only when its migration file and independent review approve it.
6. Restore database state only when schema or data rollback cannot be performed safely, following `backup-restore.md`.
7. Verify `/health`, `/ready`, NATS, PostgreSQL, replay, and command reconciliation.
8. Add the rollback evidence to the incident record and EPIC 7/8/9 evidence bundle.

## Data preservation

Prefer forward repair for data that is ambiguous. Preserve a pre-rollback snapshot or copy and keep correlation IDs for every reconciled event. Never delete replay state to hide backlog growth.
