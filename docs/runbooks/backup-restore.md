# Backup and Restore Runbook

## Scope

This runbook defines backup categories and restore verification. It does not authorize production access or require production secrets.

## Assets

Back up with documented ownership and retention:

- PostgreSQL databases: Central, Edge, and Device role data.
- NATS JetStream streams and consumer state.
- Configuration and immutable image digests.
- Migration version metadata and schema snapshots.
- Certificates and authorization grants only through the approved secret/key system.
- Grafana/Loki state if those systems hold operational evidence, subject to retention policy.

Named Compose volumes are local development examples only:

- `postgres-data`
- `nats-data`

## Local backup examples

```powershell
docker compose exec -T postgres pg_dump -U industrial -d industrial_iot --format=custom > industrial-iot.dump
docker compose exec -T nats tar -C /data -czf - . > nats-data.tgz
```

Use the non-production password/identity in a disposable environment. Never place a dump or backup containing secrets into Git.

## Restore verification

1. Restore PostgreSQL into a separate disposable database or volume.
2. Re-run migration metadata and role-specific constraints.
3. Restore NATS JetStream state only into a similarly isolated environment.
4. Start Edge/Device and verify offline replay, idempotency, and reconciliation.
5. Compare replayed event counts, side-effect counts, command states, and read model counts.
6. Record restore start/end, data set, image digest, migration version, passed checks, and residual risk.

A backup is not verified until restore recovery has been tested. A successful restore must not claim no data loss beyond the measured consistency checks.

## Point-in-time and retention

Document PostgreSQL and NATS retention separately. Record backup scope and its maximum recoverable interval. Verify that storage failure, disk loss, and host loss do not share the same unreviewed failure domain.
