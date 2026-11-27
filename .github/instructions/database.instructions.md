---
applyTo: "**/{migrations,sql,database}/**/*.{sql,md}"
description: "Database migration and schema rules"
---

- Document authority, tenant scope, lifecycle, constraints, indexes, retention, and rollback.
- Do not run destructive migrations.
- Test concurrency and migration behavior.
- Treat TimescaleDB as benchmark-gated.
