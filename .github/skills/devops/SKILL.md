---
name: devops
description: "Use for Docker Compose, Ansible, CI, reverse proxies, secrets conventions, observability, backups, recovery, and operational runbooks."
---

# DevOps Workflow

1. Review architecture failure domains and runtime dependencies.
2. Prefer least-privilege, health-checked local configuration.
3. Never commit credentials or print production secrets.
4. Add CI jobs for format, lint, tests, migrations, builds, dependencies, and security checks.
5. Document startup, upgrade, rollback, backup, restore, and certificate rotation.
6. Validate clean checkout startup and recovery locally.
