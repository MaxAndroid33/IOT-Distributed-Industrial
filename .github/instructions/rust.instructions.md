---
applyTo: "**/*.rs"
description: "Rust implementation rules for the Industrial IoT platform"
---

- Follow the architecture invariants in `AGENTS.md`.
- Preserve server-role data authority and use SQLx and async-nats.
- Keep actor/workers bounded and cancellation-safe.
- Implement idempotent at-least-once synchronization.
- Use physical feedback for actuator command success.
- Run rustfmt and clippy; add expected and failure tests.
