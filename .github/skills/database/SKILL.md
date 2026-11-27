---
name: database
description: "Use for PostgreSQL and SQLx migration design, Central/Edge/Device schemas, constraints, outbox/inbox, retention, partitioning, backups, and benchmark evidence."
---

# Database Workflow

1. Establish the authoritative owner and projection role for every aggregate.
2. Define stable keys, tenant scope, constraints, indexes, lifecycle, and retention.
3. Keep migration proposals isolated and reviewed by the Architect and implementer.
4. Test concurrency constraints and rollback or restore implications.
5. Do not adopt TimescaleDB or partitions solely by preference; use benchmark evidence.
6. Document exact migration and validation commands.
