# Database Ownership and Migrations

## Authority

- `central-server/migrations`: Central owns the tenant registry, site and Edge registry, device registry, ownership, and coordination outbox/inbox.
- `edge-server/migrations`: Edge owns local identity, projected fleet state, command projections, and synchronization outbox/inbox. Edge projections do not execute physical commands.
- `device-server/migrations`: Device owns local identity, physical state, actuator state, command reservation, and synchronization outbox/inbox.

The role-owned migrations are implementation foundations. A deployment should use separate role databases or, for local development only, role migrations in separate schemas of the same PostgreSQL cluster. Central and Edge never directly mutate physical state.

## Stable identifiers and tenant scope

Every stable business identifier is represented by:

- `id UUID`: globally usable key for the aggregate;
- `stable_key TEXT`: tenant-meaningful, externally stable identifier;
- `tenant_id UUID`: mandatory tenant scope for tenant-owned rows.

Composite foreign keys and composite unique constraints keep a child in the same tenant as its parent. API and SQLx queries must include `tenant_id` in resource lookups and mutation predicates. Tenant identifiers must never be inferred from an untrusted request header without authentication and authorization policy checks.

Outbox deduplication is scoped by `(tenant_id, dedup_key)`. Inbox deduplication is scoped by `(tenant_id, event_id)`. Delivery remains at-least-once; an inbox row does not imply exactly-once delivery.

## Command reservation

The Device and Edge command tables permit only one active command per `(tenant_id, device_id, actuator_key)` through partial unique indexes for statuses `reserved` and `executing`. Success requires physical feedback. An `indeterminate` outcome requires reconciliation.

## Local migration commands

Compose exposes PostgreSQL 17 at `localhost:5432` with database `industrial_iot`, user `industrial`, and the development-only default password `industrial-dev-only`.

Start the local database only:

```powershell
docker compose up -d postgres
```

Set a disposable local URL:

```powershell
$env:DATABASE_URL = 'postgres://industrial:industrial-dev-only@localhost:5432/industrial_iot'
```

Install the SQLx CLI if needed:

```powershell
cargo install sqlx-cli --no-default-features --features postgres
```

Run each role migration against its own database in a real deployment. In local development, apply the role directories sequentially to the shared database:

```powershell
sqlx migrate run --source central-server/migrations
sqlx migrate run --source edge-server/migrations
sqlx migrate run --source device-server/migrations
```

Check migration state:

```powershell
sqlx migrate info --source central-server/migrations
sqlx migrate info --source edge-server/migrations
sqlx migrate info --source device-server/migrations
```

To reverse the newest migration in the relevant local database:

```powershell
sqlx migrate revert --source central-server/migrations
sqlx migrate revert --source edge-server/migrations
sqlx migrate revert --source device-server/migrations
```

## EPIC 5-6 identity and command foundations

- Central migration `202611270002_central_identity_authorization` owns users, roles, permissions, role and user assignments, short-lived sessions, and signed offline grants.
- Edge migration `202611270003_edge_permission_command_authorization` adds versioned permission projections and command authorization/idempotency fields; Edge command projections and outbox remain projections and never execute hardware.
- Device migration `202611270002_device_identity_command_authorization` adds cached offline grants, local sessions, command correlation/idempotency fields, and reconciled command results. Device commands, reservations, inbox, outbox, physical feedback, and partial active-command uniqueness remain Device-owned.

Validation runs all role migrations and constraint assertions against disposable PostgreSQL databases:

```powershell
pwsh -NoProfile -File infrastructure/validate-migrations.ps1
```

The assertions cover expired grant rejection and duplicate active permission, Edge command, and Device command rejection. No migration introduces TimescaleDB or partitioning.

These down migrations remove role-owned tables but do not drop the shared database or server volume.

## EPIC 7-8 sync and multi-edge foundations

- Device migration `202611270003_device_sync_foundation` extends Device outbox/inbox with unique tenant-scoped `event_id` values, ACK state, delivery attempt and retry metadata, poison state/timestamps, aggregate/source versions, and conflict state. Existing `202611270003_device_sync_state` remains the separate sync-state/ACK compatibility migration.
- Edge migration `202611270004_edge_sync_foundation` adds the same replay, retry, poison, ACK, version, and conflict fields to Edge outbox/inbox. Existing `202611270004_edge_sync_state` remains the separate sync-state compatibility migration.
- Central migration `202611270003_central_multi_edge_registry` extends the site and Edge registries with lifecycle/status and registry versions, adds tenant-scoped site-to-Edge membership, and adds versioned cross-Edge routes with endpoint metadata, priority, health/status, source event IDs, and conflict state.
- All new event IDs and route/source event IDs are unique within tenant scope. Down migrations reverse only the role-owned migration tables and columns; they do not drop PostgreSQL databases or volumes.

Validate the complete forward and reverse migration set against disposable databases:

```powershell
pwsh -NoProfile -File infrastructure/validate-migrations.ps1
```

Constraint suites cover duplicate active commands and permissions plus EPIC 7-8 duplicate event IDs, tenant-scoped route uniqueness, and poison/retry lifecycle state.

## Rollback and restore

- Forward migrations are additive and use `RESTRICT` foreign keys for tenant ownership records.
- Down migrations drop only their role-owned tables and indexes, in dependency order.
- Before changing an applied migration, use a database backup or disposable database. Do not edit an already-applied SQLx migration checksum.
- For a destructive reset of local prototype data only, the operator can remove the `postgres-data` named volume with `docker compose down -v`. This is not permitted for production and is not a migration rollback strategy.
- Production rollback requires a prior backup, restore runbook, and human approval. The repository does not provide production credentials or deployment automation.

## Validation scope

Validation must use disposable local PostgreSQL. Required evidence is:

1. Docker and PostgreSQL versions and container health.
2. Applied migration versions and migration table checksums.
3. Tenant-scope, ownership, deduplication, and active-command constraint checks.
4. Clean down/revert evidence for each role migration.

TimescaleDB, table partitioning, and cross-role replication are not introduced here. They require benchmarks and ADR approval.
