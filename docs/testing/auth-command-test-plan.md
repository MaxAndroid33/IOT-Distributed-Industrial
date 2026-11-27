# Authentication, Offline, and Command Safety Test Plan

## Scope

This plan covers EPIC 5 identity/offline boundaries and EPIC 6 actuator command safety. It does not approve implementation and does not replace independent Security, Backend, Database, or Safety review.

The repository currently has:

- Central, Edge, and Device `/health` and `/ready` status tests.
- SQLx foundation migrations, including a one-active-command database index.
- Telemetry loading, error, and offline component tests.
- Login and read-only actuator preview routes with Vitest and Playwright foundation cases.
- Next.js dashboard and Playwright infrastructure.
- No offline grant verification or executable actuator command state machine implementation yet.

## Coverage Matrix

| Boundary/case | Required level | Expected result | Primary implementation owner | Independent reviewer |
|---|---|---|---|---|
| Expired offline grant | Unit + API/integration | Reject; no local command or session | Rust Backend/Security | Security + QA |
| Tampered offline grant | Unit + integration | Reject signature/payload mismatch | Rust Backend/Security | Security + QA |
| Wrong tenant/edge/device scope | Unit + integration | Resource-level denial | Rust Backend/Security | Security + QA |
| Revoked grant after synchronization | Unit + integration + restart | Locally revoked only after received sync; reject subsequently | Rust Backend/Database | Security + Reliability |
| Disabled account | API + session + grant | Deny both online and local use | Rust Backend/Security | Security + QA |
| Browser credential refresh/revocation | Component + Playwright + integration | Old/unauthorized subjects denied; stale UI becomes unauthorized | Frontend + Backend | Security + QA |
| Same-actuator race | SQLx integration + Rust unit | Exactly one reserved/executing winner; deterministic busy loser | Database + Rust Backend | Safety + QA |
| Cross-actuator concurrency | SQLx integration + unit | Different actuators may run concurrently within bounds | Database + Rust Backend | Safety |
| Mismatched feedback | Unit + integration | Do not report succeeded; state remains indeterminate/unmatched | Rust Backend | Safety + QA |
| Missing feedback | Unit + integration | Timeout makes command indeterminate; no automatic unsafe retry | Rust Backend | Safety + Reliability |
| Listener lag | Unit + integration | Out-of-order/late feedback reconciles without overwriting newer state | Rust Backend/Database | Safety + QA |
| Restart reconciliation | SQLx + NATS + process restart | Inbox/outbox replay is deduplicated and state converges once | Rust Backend/Database/DevOps | Safety + Reliability |

## Auth and Offline Boundaries

### Grant verification oracle

An offline grant is accepted only when all of the following are valid:

1. Signature verifies with a current issuer key.
2. Issuer and key ID are trusted.
3. Grant is in the validity window.
4. Grant tenant/site/device/resource scope matches the request.
5. Grant is not revoked by received local synchronization.
6. Account/device state remains allowed.

A denial must preserve no command side effect and must emit an auditable rejection or metric without logging secrets.

### Required cases

- Expired grant: reject before signature or resource work has side effects.
- Tampered payload or signature: reject deterministically.
- Wrong tenant: `tenant_id`, ownership, and projected resource checks must agree; cross-tenant access is denied.
- Wrong edge/device or actuator: reject scope mismatch without returning other resources.
- Revoked after sync: revoke is effective once synchronized locally and remains effective across process restart.
- Revocation not yet received: permit within the grant model only until synchronization proves otherwise; do not claim global immediate revocation.
- Login: empty, malformed, wrong-credential, successful, disabled-account, expired-session, logout, and refresh cases.
- Browser NATS: credentials are short-lived and subject-scoped; permit only declared subjects and deny wildcard/admin attempts.

## Command Safety Cases

A command success oracle requires later, sequence-valid physical feedback correlated to the command and actuator.

- Same actuator: concurrent requests create one winner and one deterministic busy response.
- Different actuators: reservation and bounded dispatch allow concurrency.
- Duplicate event/key: replay has no duplicate execution.
- Mismatched feedback: expected actuator or expected state differs; do not mark succeeded.
- Missing feedback: timeout moves to indeterminate and preserves reconciliation requirement.
- Listener lag: old feedback cannot replace a newer state or confirm an older command incorrectly.
- Restart: reserved/executing commands and pending outbox/inbox records survive process restart and replay once.
- Mismatched/unmatched feedback: remains indeterminate or unmatched with no unsafe automatic retry.

## UI Test Strategy

The login preview at `frontend/src/app/login/login-feature.tsx` and read-only actuator preview at `frontend/src/app/actuators/actuators-feature.tsx` exist. They are simulated UI foundations, not authentication or hardware-control implementations.

Existing reproducible component coverage is:

- `frontend/src/app/login/login-feature.test.tsx`: required-field validation, loading preview, and denied passcode rendering.
- `frontend/src/app/actuators/actuators-feature.test.tsx`: actual/desired/status separation and Available/Busy/Pending/Confirmed/Indeterminate/Failed state rendering.
- `frontend/e2e/dashboard.spec.ts`: browser login validation and read-only actuator-state rendering.
- `frontend/src/app/telemetry/telemetry-feature.test.tsx` and the telemetry Playwright case: loading/error/offline or historical preview coverage.

The login and actuator previews must not be reported as real auth or command safety evidence. Production UI cases require real sessions/grants and command feedback data, isolated fixtures, and subject-scoped browser credentials.

## Rust Skeleton Placement

`device-server/tests/auth_command_safety.rs` contains ignored Rust test skeleton names for:

- `expired_offline_grant_rejected`
- `tampered_offline_grant_rejected`
- `wrong_tenant_resource_denied`
- `same_actuator_race_has_one_winner`
- `mismatched_feedback_remains_indeterminate`
- `missing_feedback_remains_indeterminate`
- `listener_lag_does_not_confirm_old_feedback`
- `restart_reconciliation_replays_pending_records_once`

Database race and restart cases should use disposable PostgreSQL/SQLx state, not unit-only mocks. NATS cases require a local JetStream instance and contract fixtures.

## Reproducible Commands

Run from the repository root unless noted.

```powershell
# Rust workspace and focused Rust baseline
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p device_server --test auth_command_safety -- --ignored

# Database foundation/migration validation
pwsh -NoProfile -File infrastructure/validate-migrations.ps1
```

The ignored Rust command proves only that skeleton implementations compile; it must not be reported as passing safety behavior until each skeleton is replaced with assertions and dependencies.

```powershell
# Frontend component tests
pnpm --dir frontend test
pnpm --dir frontend lint
pnpm --dir frontend build

# Playwright desktop browser suite
pnpm --dir frontend test:e2e
```

Run the existing preview suites:

```powershell
pnpm --dir frontend test -- src/app/login/login-feature.test.tsx src/app/actuators/actuators-feature.test.tsx
pnpm --dir frontend exec playwright test e2e/dashboard.spec.ts
```

For Docker-backed integration and failure evidence:

```powershell
docker compose up --build --wait
docker compose ps
docker compose down -v
```

Record migration database names, command IDs, test timestamps, and failure injection settings as evidence. Never record passwords, private keys, tokens, or unrestricted credentials.

## Independent Review Requirements

Do not mark EPIC 5 or EPIC 6 complete from this plan or these test skeletons. The implementation requires separate review by:

1. **Security:** identity model, grant parsing, signature/key rotation, revocation timing, tenant isolation, browser credential subjects, and secret handling.
2. **Database:** constraints, transaction boundaries, replay/deduplication, migration rollback, and race behavior.
3. **Rust Backend:** state transitions, cancellation safety, bounded workers, typed errors, and outbox/inbox semantics.
4. **Safety/QA:** physical feedback oracle, timeout behavior, mismatch handling, listener lag, restart, and race evidence.
5. **Frontend:** actual/desired/status separation, authorization states, reconnect/resync behavior, accessibility, and responsive rendering.

## Exit Evidence

For EPIC 5 exit:

- Every auth/offline matrix row has passing unit, integration, or E2E evidence.
- Cross-tenant, tamper, expiry, revocation, and disabled-account cases are denied.
- Browser credentials are subject-scoped and short-lived.
- Security and QA reviewers provide independent findings.

For EPIC 6 exit:

- Same-actuator race, cross-actuator concurrency, mismatch, missing feedback, lag, and restart evidence pass.
- Success is impossible without matching physical feedback.
- Indeterminate outcomes survive restart and remain reconciliation-required.
- Database, Safety, Backend, and QA reviewers provide independent findings.
