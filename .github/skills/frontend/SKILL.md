---
name: frontend
description: "Use for Next.js dashboard implementation, API integration, Zustand, TanStack Query, scoped NATS WebSockets, reconnect behavior, and browser tests."
---

# Frontend Workflow

1. Review API and event contracts before UI implementation.
2. Separate actual state, desired state, and command status.
3. Handle loading, stale, disconnected, unauthorized, reconnecting, and resync states.
4. Never embed unrestricted NATS credentials or bypass backend authorization.
5. Refresh short-lived subject-scoped credentials.
6. Use pnpm for dependency installation, package scripts, lockfile updates, and CI/cache configuration.
7. Run `pnpm lint`, `pnpm build`, and relevant tests.
