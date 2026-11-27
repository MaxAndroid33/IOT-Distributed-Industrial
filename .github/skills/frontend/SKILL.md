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
8. Use shadcn/ui primitives and Tailwind for shared UI patterns; do not create parallel design systems.
9. Default to Next.js App Router server components and isolate browser state in client components.
10. Organize code into route, feature, API-adapter, state, and reusable-component boundaries.
11. Test user flows, loading/error/offline states, reconnect behavior, and authorization boundaries.
12. Use Playwright for browser E2E coverage and Vitest or the repo's Next.js test conventions for component tests.
