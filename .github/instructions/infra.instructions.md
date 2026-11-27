---
applyTo: "{infrastructure,.github,infrastructure/**,.vscode}/**/*.{yml,yaml,json,toml,md,sh,ps1}"
description: "Infrastructure and CI safety rules"
---

- Use safe example values; never commit secrets.
- Add health checks and explicit failure behavior.
- Document startup, recovery, backup, restore, certificate rotation, and rollback.
- Never deploy to production or access production secrets in agent workflows.
