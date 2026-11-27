# EPIC 9 Independent Security Review

**Review date:** 2026-11-27  
**Scope:** current foundation through the EPIC 2-8 implementation surfaces  
**Method:** static design, migration, Compose, Dockerfile, CI, MCP, frontend, and Rust implementation review  
**Reviewer role:** independent Security Reviewer  
**Production approval:** **BLOCKED**

This review did not access production systems or production secrets. It found no evidence that the current foundation is suitable for production deployment or physical actuator control.

## Executive Decision

The foundation has useful tenant, lifecycle, inbox/outbox, and one-active-command constraints, but it does not yet have a usable production security boundary.

The following are **blocking findings**:

1. Offline grants use placeholder signatures and are not cryptographically authenticated.
2. Real authentication, resource authorization, NATS permissions/browser leases, and command transports are not implemented end to end.
3. TLS and certificate trust are not implemented for HTTP, NATS, PostgreSQL, or browser access.
4. The runtime command path has not been wired with authorization, payload validation, interlocks, feedback correlation, and reconciliation.

EPIC 9 therefore remains **not approved for production**. A prototype may be used only in an isolated development or disposable test environment with non-sensitive data and simulated actuators.

## Findings by Severity

### Critical

#### EPIC9-S1: Placeholder offline grant crypto blocks production approval

**Evidence**

- `SignaturePlaceholder` uses `placeholder-v1` and `unsigned:<key_id>` data rather than a cryptographic signature in [shared-types/src/lib.rs](../../shared-types/src/lib.rs).
- Central's grant issuer creates only this placeholder in [central-server/src/domain.rs](../../central-server/src/domain.rs).
- Device verification accepts structurally valid placeholder bytes and does not verify issuer trust or a cryptographic signature in [device-server/src/domain.rs](../../device-server/src/domain.rs).

**Risk**

A grant-shaped object can satisfy the current verifier without possessing a trusted private signing key. This invalidates offline command authorization and grant revocation claims.

**Required closure**

- Replace placeholder signing and verification with an approved canonical signing contract, asymmetric or approved symmetric signature scheme, issuer/key trust, key rotation, expiry, scope, replay, and revocation semantics.
- Add tamper, wrong issuer, wrong key, wrong tenant/resource/action, expiry, key rotation, replay, and revocation tests.
- Obtain independent Security Reviewer and human approval of the grant/key ADR.

**Status:** Production blocker.

#### EPIC9-S2: Real auth, NATS, and command transports are missing

**Evidence**

- The three role entry points expose only health and readiness routes and do not install authentication or resource authorization middleware.
- The frontend login is explicitly simulated and stores no session or grant in [frontend/src/app/login/login-feature.tsx](../../frontend/src/app/login/login-feature.tsx).
- Telemetry explicitly reports that API/NATS is absent in [frontend/src/app/telemetry/telemetry-feature.tsx](../../frontend/src/app/telemetry/telemetry-feature.tsx).
- Compose starts NATS JetStream without accounts, users, TLS, WebSockets, or subject permissions in [compose.yaml](../../compose.yaml).
- Rust telemetry modules contain bounded producer/consumer foundations, but no role credential, subject permission, browser lease, or command transport implementation is wired into the services.
- The actuator and offline dashboard surfaces are simulated, as shown by [frontend/src/app/offline/offline-feature.tsx](../../frontend/src/app/offline/offline-feature.tsx).

**Risk**

There is no authenticated principal, subject-scoped browser credential, broker permission boundary, or end-to-end command authorization path. Network reachability could accidentally become authorization.

**Required closure**

- Implement Central authentication and resource-level middleware.
- Implement subject namespace and NATS account/permission matrix for Central, Edge, Device, and browser roles.
- Issue short-lived, exact-subject browser NATS credentials; prohibit shared admin credentials and wildcard command publication.
- Wire authenticated command API, Edge outbox, Device inbox, dispatcher, feedback reconciliation, result projection, and idempotent replay.
- Test unauthorized API, cross-tenant, cross-edge, cross-subject, browser, replay, and expiry attempts.

**Status:** Production blocker. This finding includes the real NATS and real command transport dependencies requested for this review.

#### EPIC9-S3: TLS and transport trust are absent

**Evidence**

- Compose publishes HTTP service ports and PostgreSQL/NATS ports directly on the host.
- NATS uses plaintext `4222` and an unauthenticated monitoring endpoint on `8222`.
- Actix CORS is limited to `http://localhost:3000` and `http://127.0.0.1:3000` in the role infrastructure modules.
- No NGINX/HAProxy TLS configuration, certificate files, trust roots, or certificate rotation runbook exists in the reviewed foundation.

**Risk**

Credentials, telemetry, commands, and grant material can be exposed or modified in transit; browser-origin controls are placeholder-only rather than deployed TLS trust.

**Required closure**

- Implement TLS for browser/API, NATS, PostgreSQL, and management traffic, using approved certificates and trust roots.
- Replace development CORS origins with configuration-backed origins after split-horizon routing and browser credential handling are approved.
- Add certificate renewal, rotation, failure, and revocation evidence.

**Status:** Production blocker.

### High

#### EPIC9-S4: Tenant isolation is schema-enforced but not application-enforced

**Evidence**

- Composite foreign keys and tenant-scoped migration constraints exist in Central, Edge, and Device migrations.
- Central, Edge, and Device application entry points expose no resource authorization middleware and no authenticated tenant principal.
- Grant and command domain policies exist as units, but SQLx-persisted and HTTP/NATS resource lookups are not wired with an authenticated tenant predicate.

**Risk**

Structural constraints can block some cross-tenant writes, but an omitted application predicate or misrouted cross-edge request could expose or mutate another tenant's data or command projection.

**Required closure**

- Require typed tenant, Edge, Device, actuator, and principal context for every protected operation.
- Include tenant and ownership in every SQLx lookup and mutation predicate.
- Add positive and negative cross-tenant, cross-edge, and cross-resource integration tests before command or historical telemetry APIs are enabled.

**Status:** High residual risk and production blocker until real authorization exists.

#### EPIC9-S5: Prototype credentials and monitoring exposure are unsafe for shared environments

**Evidence**

- PostgreSQL exposes `5432` with the public fallback `industrial-dev-only` in [compose.yaml](../../compose.yaml) and [.env.example](../../.env.example).
- NATS monitoring is published on `8222`; Grafana enables anonymous Viewer access in Compose and the observability documentation.
- CI defines isolated `industrial-ci-only` credentials, but no deployment secret mechanism or runtime secret injection is implemented.

**Risk**

The development password is public, database and broker listeners are host-reachable, and observability endpoints may disclose topology or operational data.

**Required closure**

- Never reuse prototype credentials outside disposable environments.
- Remove host publication or restrict management ports to trusted networks.
- Disable anonymous Grafana access outside a local disposable profile; require authenticated least-privilege operators.
- Use an approved runtime secret mechanism for PostgreSQL, NATS, signing keys, and sessions.
- Rotate credentials after any exposure and redact tokens, grants, private keys, and database URLs from logs.

**Status:** High residual risk.

#### EPIC9-S6: Actuator command lifecycle is domain-only and not safe as deployed behavior

**Evidence**

- SQL migrations include partial active-command constraints and feedback-oriented result fields.
- Device unit code includes reservations and result state, but no runtime command API, authorized inbox, bounded dispatcher, feedback listener, or transport is active.
- No end-to-end replay, feedback mismatch, timeout, restart, or physical interlock test is present as a deployed command path.

**Risk**

Database uniqueness does not authenticate a request or validate actuator payload, physical preconditions, target ownership, command expiry, or matching feedback. An implementation could accept unsafe or stale command behavior.

**Required closure**

- Complete command contract, authorization, transport, Device inbox, atomic reservation, dispatcher, feedback correlation, timeout/indeterminate, and result outbox work.
- Require matching physical feedback for success and block automatic retry of indeterminate outcomes.
- Run independent safety and race review with same-actuator, cross-actuator, replay, restart, missing feedback, mismatch, and payload-envelope evidence.

**Status:** Production blocker.

#### EPIC9-S7: Container and supply-chain hardening is incomplete

**Evidence**

- The Central, Edge, and Device images use floating `rust:1.92` and `debian:bookworm-slim` tags rather than immutable image digests.
- Runtime containers do not set a non-root `USER`, read-only filesystem, dropped capabilities, or resource/security options.
- Runtime images install `curl` and `ca-certificates`, while no SBOM, provenance, vulnerability scan, or image-signature gate is present in CI.
- Compose services do not set read-only filesystems or `no-new-privileges`.

**Risk**

Image changes can alter the runtime unexpectedly, package vulnerabilities are not gated, and compromise could gain root or broad container privileges.

**Required closure**

- Select reviewed, immutable base-image digests and document the patch/renewal policy.
- Run as a dedicated non-root UID; minimize packages and use a distroless or minimal runtime where compatible.
- Generate provenance/SBOM, scan images and dependencies, and gate critical findings.
- Apply read-only root filesystems and dropped capabilities where Compose and hardware dependencies allow.

**Status:** High residual risk.

### Medium

#### EPIC9-S8: CI permissions are conservative but supply-chain and security evidence are incomplete

**Evidence**

- [CI](../../.github/workflows/ci.yml) sets top-level `permissions: contents: read`, with no broad write permission at repository scope.
- Third-party GitHub Actions are referenced by mutable version tags rather than immutable commit SHAs.
- CI tests Rust, migrations, frontend, E2E, and Compose startup, but does not include secret scanning, dependency/container scanning, NATS permission tests, grant tamper tests, or command safety tests.
- CI migration credentials are CI-only literals and are isolated to disposable runner services.

**Risk**

A compromised action or an untested security dependency could enter the release path, and current CI would not detect several production security failures.

**Required closure**

- Pin third-party actions and container tools to reviewed immutable versions/digests or approved digest policy.
- Add secret/dependency/container scanning and fail on approved severity thresholds.
- Add NATS permission, grant crypto, tenant isolation, command safety, TLS, and cross-edge authorization tests as prerequisites for EPIC 9 exit.
- Preserve raw test evidence and create a signed independent-review record.

**Status:** Medium residual risk.

#### EPIC9-S9: MCP configuration is least-privilege-oriented but not execution-verified

**Evidence**

- [MCP configuration](../../.vscode/mcp.json) prompts for secrets rather than committing them.
- The PostgreSQL input is described as read-only, but no runtime role or tool allowlist is enforced by this repository.
- The GitHub token is a personal access token with permissions not restricted in configuration.

**Risk**

A broad personal token or database role could exceed the intended MCP scope. Local MCP prompts are operational credentials and must be handled carefully.

**Required closure**

- Use organization-managed fine-grained, short-lived tokens for GitHub operations.
- Use a read-only database role limited to disposable validation databases.
- Deny write tools and production hosts by policy; verify effective MCP permissions before use.
- Never print or place credentials in commands, logs, evidence bundles, or source files.

**Status:** Medium residual risk.

#### EPIC9-S10: Browser and observability configuration require production profile separation

**Evidence**

- Grafana anonymous Viewer access is enabled in the observability profile.
- The frontend dashboard scripts and preview routes describe simulated data and explicitly send no credentials.
- No browser session, refresh, logout, subject credential, endpoint failover, or CORS policy is implemented.

**Risk**

A local observability profile or preview frontend could be mistaken for authenticated dashboard functionality, or deployed with permissive defaults.

**Required closure**

- Separate prototype and production profiles; forbid anonymous access in production.
- Implement browser authentication, refresh/revocation, exact NATS leases, logout, stale/offline states, endpoint selection, and TLS before E8 dashboard exposure.
- Ensure preview labels cannot be reused in production routes.

**Status:** Medium residual risk.

## Control Matrix

| Area | Current evidence | EPIC 9 decision |
|---|---|---|
| Offline crypto | Placeholder signature only | Blocked |
| Authentication | No runtime middleware or session transport | Blocked |
| Resource authorization | Domain unit policies and database constraints | Blocked for runtime/API/NATS |
| Tenant isolation | Composite constraints exist; application predicates absent | Incomplete |
| NATS permissions | No account/user/WebSocket/subject ACL configuration | Blocked |
| Browser credentials | Login and dashboard are simulated | Blocked |
| Command authorization | Unit reservation policies; no runtime command path | Blocked |
| Command safety | Database uniqueness and domain states; no feedback transport | Blocked |
| TLS | No deployed TLS/certificate trust | Blocked |
| Secrets | Public prototype password only; no production secret mechanism | Blocked |
| Base images | Floating tags, root runtime, no image scan/SBOM gate | High residual risk |
| CI permissions | Read-only repository token; incomplete security test gates | Residual risk |
| MCP | Secret prompts; effective least privilege not enforced in repo | Residual risk |
| Production boundary | No deployment/recovery security gate | Blocked |

## EPIC 9 Release Gate

Production approval requires all of the following:

- Real, signed offline grants; issuer/key trust; rotation; expiry; scope; and revocation tests pass.
- Central/Edge/Device authentication and resource authorization are implemented and tested.
- NATS account, subject, WebSocket, JetStream, browser lease, and tenant boundary tests pass.
- Command API, inbox, reservation, dispatcher, feedback, timeout, reconciliation, and replay tests pass independent safety review.
- TLS is active for browser/API, NATS, PostgreSQL, and management endpoints.
- No development passwords, shared admin credentials, private keys, bearer tokens, or production URLs are committed or logged.
- Cross-tenant and cross-edge negative tests pass in disposable environments.
- Containers run with reviewed immutable bases, non-root principals, least privilege, SBOM/provenance, and vulnerability gates.
- CI includes secret/dependency/container scanning and security test gates with pinned action versions or approved immutable digests.
- E9-05 to E9-07 evidence includes measured failure and recovery behavior without false reachability claims.
- E9-09 deployment, rollback, backup/restore, certificate rotation, and incident runbooks are independently reviewed.

## Residual Limitations Accepted by This Review

The following risks are not accepted for production but may remain explicitly documented for disposable prototype use:

- Offline revocation is limited by grant lifetime and synchronization delay.
- A lost or stale grant/revocation update cannot be reconciled instantly while disconnected.
- Simulated dashboard users and actuator states do not prove a security boundary.
- Current NATS and HTTP configuration is an isolated development topology, not a production trust domain.
- K6 and observability profiles do not validate authorization or command correctness; public preview routes and readiness endpoints are not release evidence.

## Final Decision

**EPIC 9 security gate: FAIL / Production approval: BLOCKED.**

The foundation may continue in prototype and reliability testing only after it remains isolated from real actuators, production data, production secrets, and external tenants. Placeholder crypto and real NATS/auth/command transports must be replaced and tested before a human or independent reviewer can approve production deployment.
