---
applyTo: "frontend/**/*.{ts,tsx,js,jsx,css}"
description: "Next.js dashboard implementation rules"
---

- Keep actual state separate from desired state and command status.
- Never embed unrestricted NATS credentials.
- Handle reconnect, stale, loading, offline, and authorization states.
- Use pnpm for dependency installation and package scripts.
- Maintain `pnpm-lock.yaml` and avoid committing `package-lock.json`.
- Run `pnpm lint`, `pnpm build`, and relevant tests.
- Use shadcn/ui and Tailwind as the shared design system.
- Use App Router server components by default and isolate browser state in client components.
- Keep route, feature, API-adapter, Zustand, TanStack Query, and reusable component boundaries explicit.
- Add component tests and Playwright coverage for user flows and failure states.
