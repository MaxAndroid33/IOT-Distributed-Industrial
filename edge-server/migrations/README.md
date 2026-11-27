# Edge SQLx migrations

The Edge server owns local identity, projected fleet state, command projections,
synchronization outbox/inbox, telemetry samples, and latest sensor-state projections.

Apply migration directories only to a local database or an explicitly authorized database.

```powershell
$env:DATABASE_URL = 'postgres://industrial:industrial-dev-only@localhost:5432/industrial_iot'
sqlx migrate run --source edge-server/migrations
sqlx migrate info --source edge-server/migrations
```

The telemetry migration (`202611270002_edge_telemetry`) is reversible. It adds
`edge_telemetry_samples` and `edge_latest_sensor_state` with tenant-scoped event
and device/sensor/sequence deduplication, range indexes, and a composite latest-state
primary key. It does not use TimescaleDB or table partitioning.

Migration `202611270004_edge_sync_foundation` adds explicit ACK, retry, poison,
version, and conflict columns to Edge inbox/outbox records. It is reversible and does
not claim exactly-once delivery; inbox/outbox deduplication remains at-least-once.

Validate the forward migration against a disposable database, then revert only
that migration against the disposable database:

```powershell
sqlx migrate revert --source edge-server/migrations
```

Do not edit an already-applied SQLx migration. Production rollback requires a
backup or restore plan and human approval.
