# Upgrade Runbook

## Scope

Use for application, migration, PostgreSQL, NATS, and observability upgrades. Production access and deployment require separate authorization.

## Before upgrade

- Read release notes and database migration downgrade/restore strategy.
- Freeze schema-breaking changes; confirm old and new binaries meet the compatibility window.
- Capture git commit, Compose image digests, migration version, database dump or snapshot ID, NATS stream metadata, and configuration hash.
- Verify a recent backup with a separate restore test.
- Confirm capacity for one extra instance or reduced workload during rollback.
- Confirm any physical-command change passed safety and independent review.

## Upgrade sequence

1. Upgrade local or controlled dependencies in a disposable environment.
2. Run migrations forward and stop on any error:

```powershell
sqlx migrate run --source central-server/migrations
sqlx migrate run --source edge-server/migrations
sqlx migrate run --source device-server/migrations
sqlx migrate info --source central-server/migrations
sqlx migrate info --source edge-server/migrations
sqlx migrate info --source device-server/migrations
```

Run against the matching role database only. Never point a role at another role's database.

3. Deploy one instance or site.
4. Wait for `/ready`, then evaluate logs and metrics.
5. Continue only if outbox/inbox backlog and duplicate side-effect counts remain bounded.
6. Repeat by failure domain. Do not upgrade Central and Edge while a required compatibility path is unknown.

## Post-upgrade checks

- Health and readiness for Central, Edge, and Device.
- NATS consumers and JetStream storage/backlog.
- PostgreSQL latency, lock wait, migrations, and error logs.
- Container restarts, CPU, memory, disk, and network errors.
- Replay and reconciliation evidence.
- No secret or credential appears in logs or evidence bundles.

## Stop conditions

Stop and enter rollback when readiness fails, restarts increase, data-loss or duplicate indicators appear, migrations cannot be explained, or physical feedback diverges from command state.
