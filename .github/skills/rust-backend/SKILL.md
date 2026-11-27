---
name: rust-backend
description: "Use for Rust implementation and review across Actix, Tokio, SQLx, async-nats, Central/Edge/Device server roles, bounded workers, and outbox/inbox workflows."
---

# Rust Backend Workflow

1. Read `AGENTS.md`, architecture, task, and relevant contracts.
2. Confirm the owning server role and data authority.
3. Prefer minimal crate boundaries and existing abstractions.
4. Preserve at-least-once delivery and idempotent processing.
5. Implement bounded cancellation-safe concurrency.
6. Add focused unit/integration tests and observability.
7. Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` when the workspace exists.
8. Report exact evidence and independent-review needs.
