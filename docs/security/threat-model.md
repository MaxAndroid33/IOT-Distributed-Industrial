# Security Threat Model

## Status

- Review date: 2026-11-27
- Scope: Central, Edge, Device, PostgreSQL, NATS, browser access, and implementation-roadmap EPIC 5-8
- Method: static design and migration review; no runtime exploitation, production deployment, or production-secret access
- Result: prototype foundations exist, but authentication, authorization, grant verification, NATS permissions, and actuator command enforcement are not implemented

## Trust boundaries

| Boundary | Trusted side | Untrusted or less-trusted side | Required control |
|---|---|---|---|
| Browser to Central/Edge | Central/Edge session and resource policy | Browser scripts, LAN users, cross-origin callers | Short-lived authenticated sessions, resource-level authorization, TLS, strict CORS |
| Central to Edge | Central-issued policy and ownership registry | Edge compromise, replayed or altered events | Tenant/ownership validation, signed policy/grant material, inbox/outbox deduplication |
| Edge to Device | Device physical authority | Edge compromise, stale projections, cross-edge routing | Authorization context, target/issuer/expiry validation, signed grants, idempotency |
| Device to actuator | Device command domain | Network commands, malformed payloads, stale or duplicate events | One reservation per actuator, payload validation, physical feedback, reconciliation |
| NATS client to broker | Permission-scoped role credentials | Any other client, browser, compromised service | Account/user isolation, exact publish/subscribe subjects, JetStream stream ACLs |
| API to SQLx/PostgreSQL | Authenticated application | Tenant input, SQL injection, compromised application identity | Tenant predicates on every lookup and mutation; composite ownership keys |
| Disconnected operation | Local caches and grants | Stale revocation state, local compromise, expired credentials | Locally enforced expiry/signature/scope; explicit revocation limitations |

## Assets

- Tenant, site, Edge, device, actuator, identity, grant, and command records
- Signing keys and NATS/PostgreSQL credentials
- Actuator physical state and command outcomes
- Telemetry integrity and event ordering
- Browser sessions and subject-scoped NATS leases
- Availability of Central, Edge, and Device during partition

## Findings

### Critical: Offline grants use a placeholder signature, not cryptographic authentication

**Evidence**
- `AuthorizationGrant.signature` contains `SignaturePlaceholder` with algorithm `placeholder-v1` and an `unsigned:<key_id>` byte string ([shared-types/src/lib.rs](../../shared-types/src/lib.rs)).
- Central's `CentralGrantIssuer` creates this placeholder for every grant ([central-server/src/domain.rs](../../central-server/src/domain.rs)).
- Device's `GrantVerifier` accepts a grant whenever the placeholder bytes are non-empty; it does not verify issuer trust or a cryptographic signature ([device-server/src/domain.rs](../../device-server/src/domain.rs)).

**Recommendation**
- Block offline-control deployment until a real asymmetric or approved symmetric signature scheme, canonical serialization, issuer/key trust, and replay rules replace the placeholder.
- Keep the signing private key outside Device and browser processes and verify with pinned or controlled public verification material.
- Add tamper tests that alter every signed field, not only the placeholder byte vector.

**Residual risk**
- Any client or process able to construct a grant-shaped object can currently satisfy this verifier structurally. This is not an offline authentication control.

### High: Authentication and resource authorization are incomplete

**Evidence**
- Central, Edge, and Device entry points expose only `/health` and `/ready` and install CORS middleware; there is no authentication middleware or user/session data in the role entry points ([central-server/src/main.rs](../../central-server/src/main.rs), [edge-server/src/main.rs](../../edge-server/src/main.rs), [device-server/src/main.rs](../../device-server/src/main.rs)).
- The status and CORS implementations allow only localhost origins for GET prototype traffic ([central-server/src/infrastructure.rs](../../central-server/src/infrastructure.rs)); they do not establish a resource authorization model.
- Unit-level Central, Edge, and Device command/grant policies exist, but they are not wired to HTTP/NATS inputs or SQLx persistence ([central-server/src/application.rs](../../central-server/src/application.rs), [edge-server/src/application.rs](../../edge-server/src/application.rs), [device-server/src/application.rs](../../device-server/src/application.rs)).
- EPIC 5 requires authentication, permission projection, grant verification, and resource middleware ([implementation-roadmap.md](../implementation-roadmap.md)); these remain end-to-end incomplete.

**Recommendation**
- Complete E5-01A before authorization implementation and define subjects, actions, tenant/site/device/actuator resources, role inheritance, account status, and audit events.
- Require an authenticated principal and tenant context for every protected route.
- Authorize the concrete resource and action; never rely on a role claim alone or an untrusted tenant header.
- Fail closed in all cross-resource and cross-edge denial cases.

**Residual risk**
- Until EPIC 5 exists, no command or resource API should be treated as deployable outside a disposable prototype.

### High: Tenant isolation exists in database constraints but is not yet enforced by application queries

**Evidence**
- Central, Edge, and Device migrations scope tenant-owned records and deduplication keys by `tenant_id` ([central-server/migrations/202611270001_central_registry.up.sql](../../central-server/migrations/202611270001_central_registry.up.sql), [edge-server/migrations/202611270001_edge_foundation.up.sql](../../edge-server/migrations/202611270001_edge_foundation.up.sql), [device-server/migrations/202611270001_device_foundation.up.sql](../../device-server/migrations/202611270001_device_foundation.up.sql)).
- Composite foreign keys keep child resources in the tenant of their parent, and active-command indexes include tenant and device scope.
- Database constraints cannot prove that application code supplies the authenticated tenant in every lookup or mutation.

**Recommendation**
- Centralize typed tenant/resource identifiers and require tenant ID in every SQLx `WHERE` and mutation predicate.
- Add cross-tenant positive/negative integration tests for every API and synchronization boundary.
- Do not accept tenant ID from an unauthenticated header or query parameter.

**Residual risk**
- Constraints prevent some structural cross-tenant writes but cannot prevent reads or mutations where the tenant predicate is omitted.

### High: Offline grant issuance and verification are unresolved

**Evidence**
- The architecture requires cached, signed, unexpired grants, and EPIC 5 defines grant construction and verification ([docs/architecture/README.md](../architecture/README.md), [implementation-roadmap.md](../implementation-roadmap.md)).
- Device identity has only `public_key_fingerprint` and lifecycle timestamps; the current schema does not define grant storage or verification state ([device-server/migrations/202611270001_device_foundation.up.sql](../../device-server/migrations/202611270001_device_foundation.up.sql)).
- Central migrations do not yet include grant-key or grant-record tables.

**Recommendation**
- Implement issuer allowlists, key IDs, signature verification, exact resource scope, canonical serialization, issue/expiry timestamps, clock-skew limits, grant ID, and revocation/synchronization handling only after E5-04A/E5-05A are designed.
- Store enough public-key and revocation metadata locally to make denial decisions determinable; never trust a grant merely because it was signed by an older key.

**Residual risk**
- A partitioned Device may continue to trust an otherwise valid grant for the entire offline grace period unless revocation is synchronized and enforced; this is a documented limitation, not a remotely enforced guarantee.

### High: NATS currently has no permission boundary

**Evidence**
- Compose runs JetStream NATS with client and monitoring ports but no account, user, NATS WebSocket, or permission configuration ([compose.yaml](../../compose.yaml)).
- Telemetry producer/consumer modules exist, but no subject namespace or role credential matrix is implemented ([device-server/src/infrastructure/telemetry.rs](../../device-server/src/infrastructure/telemetry.rs), [edge-server/src/infrastructure/telemetry.rs](../../edge-server/src/infrastructure/telemetry.rs)).
- EPIC 3 explicitly marks subject and permission work as pending ([implementation-roadmap.md](../implementation-roadmap.md)).

**Recommendation**
- Require separate, least-privilege identities for Central, Edge, Device, and browser classes.
- Approve exact subject namespaces and wildcard rules before implementation; deny wildcard publish/subscribe where resource ownership is tenant/device-specific.
- Add positive and unauthorized subject tests to E3-09A and apply a subject scope in addition to API authorization.

**Residual risk**
- Until permissions are configured, network reachability or NATS credentials can become an implicit authorization boundary.

### High: Actuator command safety is constrained in storage but not end-to-end enforced

**Evidence**
- Device and Edge migrations enforce one active command per `(tenant_id, device_id, actuator_key)` and require physical feedback before `succeeded` ([device-server/migrations/202611270001_device_foundation.up.sql](../../device-server/migrations/202611270001_device_foundation.up.sql), [edge-server/migrations/202611270001_edge_foundation.up.sql](../../edge-server/migrations/202611270001_edge_foundation.up.sql)).
- Domain unit policies preserve device ownership, grant scope, one-active reservation, and indeterminate timeout behavior ([device-server/src/application.rs](../../device-server/src/application.rs)).
- No runtime command API, dispatcher, feedback listener, payload validator, persistence-integrated inbox/outbox, or complete authorization context is wired to role entry points.
- EPIC 6 makes safety review mandatory for reservation, dispatch, feedback, timeout, and replay behavior ([implementation-roadmap.md](../implementation-roadmap.md)).

**Recommendation**
- Do not dispatch any command until issuer, tenant, device, actuator, ownership, scope, payload, expiry, and idempotency are validated.
- Preserve failed, cancelled, and indeterminate states; never automatically retry an indeterminate outcome.
- Require matching later physical feedback for success and add interlock/precondition checks at the Device boundary.

**Residual risk**
- Database constraints prevent some duplicate active reservations but do not validate authorization or the physical consequences of payload values.

### Medium: Browser CORS and split-horizon routing are prototype-only

**Evidence**
- CORS allows only `localhost:3000` and `127.0.0.1:3000` for GET traffic.
- Local/external routes, certificates, trust roots, DNS, and browser credential behavior remain pending in EPIC 7 and require an ADR.

**Recommendation**
- Replace localhost-only CORS with a configuration-backed allowlist after TLS and split-horizon routing are approved.
- Validate `Origin`, secure cookies or bearer handling, subject-scoped credentials, and refresh behavior at both LAN and external endpoints.

**Residual risk**
- A permissive production CORS or credential configuration could bypass browser origin controls or expose subject privileges.

### Medium: Prototype secrets and exposed monitoring endpoints are not production controls

**Evidence**
- Compose exposes PostgreSQL and NATS monitoring on host ports and supplies a development-only PostgreSQL password fallback ([compose.yaml](../../compose.yaml), [.env.example](../../.env.example)).
- Repository guidance says these values are disposable and must not be reused in production ([README.md](../../README.md)).
- No production secret mechanism or key-management implementation is present.

**Recommendation**
- Keep prototype credentials isolated, rotate after any accidental exposure, and never commit real credentials or private keys.
- Bind management interfaces to trusted networks and use deployment secrets or a human-approved secret manager for real deployments.
- Never log bearer tokens, grant bytes, private keys, database URLs, or NATS credentials.

**Residual risk**
- The documented prototype password is public and unsuitable for any shared or reachable environment.

## Threat scenarios

| Scenario | Primary impact | Existing/required control |
|---|---|---|
| Cross-tenant command or telemetry read | Confidentiality and unauthorized operation | Tenant predicates, composite ownership, resource authorization |
| Forged or replayed offline grant | Unauthorized offline actuation | Canonical signed grant, issuer/key allowlist, expiry, scope, account/revocation sync |
| Browser receives overbroad NATS subject | Tenant/device data disclosure or command publication | Short-lived subject-scoped credential; exact NATS account permissions |
| Stolen Edge credential publishes to another tenant | Cross-edge spoofing | Tenant/Edge/device subject binding and source validation |
| Duplicate actuator command | Unsafe repeated physical action | Idempotency plus one-active reservation and Device-side interlocks |
| Indeterminate command followed by blind retry | Physical mismatch or unintended state | Reconciliation state, feedback correlation, no unsafe automatic retry |
| Lost revocation update during partition | Stale authorization at Edge/Device | Expiry plus explicit offline revocation lag and cache invalidation after reconnect |
| Secret logged or committed | Service and tenant-wide compromise | Redaction, secret-scanning, no secret-bearing URLs/log fields |

## Open decisions requiring ADR/human approval

1. Offline grant format, issuer trust, key ID semantics, signature algorithm, maximum offline validity, clock-skew policy, and revocation synchronization.
2. NATS account, subject namespace, gateway/leaf topology, and browser credential lease model.
3. Central/Edge/Device database separation and synchronization conflict ownership.
4. Split-horizon DNS/TLS/CORS and LAN versus external browser trust.
5. Cross-edge routing authorization and ownership-preserving tenant scope.
6. Actuator command payload classes, interlocks, timeout, and reconciliation authority.
7. Password/session algorithm and lifecycle, including logout and disabled-account semantics.

## Required security evidence

- Resource-level authorization matrix and cross-tenant/cross-edge denial tests
- Grant tamper, expiry, wrong issuer/key, wrong scope, revocation, replay, and key-rotation tests
- NATS positive/negative subject publish-subscribe tests and browser credential expiry/refresh tests
- Same-actuator race, cross-actuator concurrency, missing/mismatched feedback, timeout, restart, and replay tests
- Offline outage and reconnect reconciliation with explicit revocation lag
- Migration upgrade/down and destructive restore evidence in disposable environments
