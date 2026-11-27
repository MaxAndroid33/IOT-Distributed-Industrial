# Offline Grant and Revocation Review

## Status

- Review date: 2026-11-27
- Scope: signed offline authorization grants used at Edge/Device while Central or network synchronization is unavailable
- Classification: design review and implementation requirements
- A domain-level grant shape and placeholder verifier exist, but no cryptographic signature, key management, grant persistence, or runtime enforcement is implemented

## Current implementation assessment

The code defines an `AuthorizationGrant`, issuer, key ID, subject, scope, issue/expiry timestamps, and a `SignaturePlaceholder`. This is insufficient for security:

- `SignaturePlaceholder` uses algorithm `placeholder-v1` and bytes derived from `unsigned:<key_id>`.
- Central grant issuance creates this placeholder instead of creating a cryptographic signature.
- Device verification considers this placeholder structurally valid when it is non-empty.
- A grant is not persisted in the role migrations and is not enforced by an HTTP or NATS command endpoint.
- Edge grant projection can revoke a grant only in process memory; it has no durable synchronization or key trust contract.

Until replaced, this code must be considered an authorization-state unit test, not an authentication mechanism.

## Required grant contract

The implementation of E5-04A and E5-05A should define these fields explicitly:

- `grant_id`: unique identifier for auditing and targeted revocation
- `issuer`: stable Central identity or trust domain
- `key_id`: identifying the exact verification key
- `subject`: identity or principal represented by the grant
- `tenant_id`: mandatory tenant scope
- `resource_scope`: concrete sites, edges, devices, and/or actuators, not broad role labels
- `authorized_actions`: exact actions, preferably independent resource-action tuples
- `issued_at`: canonical issuance time
- `expires_at`: short, human-approved maximum offline lifetime
- `not_before`: optional activation time
- `not_used_before` is not necessary unless a separate nonce/cache protocol requires it
- `account_status_version` or `principal_state_version`: version used to detect synchronized revocation state
- `grant_version` and `schema_version`: deterministic parsing and migration rules
- Canonical payload and cryptographic signature over the complete signed payload

No grant field should be inferred from an untrusted NATS subject or HTTP header.

## Signature and key rotation

### Required semantics

1. Central issues the grant using an active signing key selected from an approved trust model.
2. Device verifies the canonical bytes and signature before any authorization decision.
3. Verification checks the issuer allowlist, key ID, key status, issue time, expiry, tenant, subject, resource scope, action, and account/grant state.
4. A signature must fail closed on unknown key IDs, unsupported algorithms, malformed values, duplicate fields, or ambiguous encodings.
5. Rotation adds a new active key while retaining old public verification keys only for the approved overlap window.
6. Signing-key compromise activates key retirement and revocation propagation rather than merely removing a key from issuance configuration.

### Evidence required

- Valid grant accepted only within scope and lifetime
- Tampered signature or payload denied
- Wrong issuer, key ID, tenant, subject, resource, or action denied
- Future-dated and expired grant denied according to a tested clock policy
- Unknown and retired keys denied
- Rotation overlap, retirement, replay, and key compromise scenarios covered

## Expiry semantics

The approved policy must distinguish:

- **Token/session lifetime:** short browser or interactive login lifetime
- **Grant lifetime:** maximum offline authorization lifetime
- **Revocation synchronization interval:** maximum time before a revocation can reach a disconnected principal
- **Clock tolerance:** bounded and explicit; it must not extend an already expired grant

Recommended design property: offline grant lifetime is a human-approved bound that limits the effect of successful key or account compromise. The expiration check must occur locally and be based on a trustworthy local clock. Clock rollback, clock jumps, and future-dated grants must be rejected or reconciled under an approved policy.

A successful grant check is not a substitute for current account status at Edge or Central. During an outage, the local cache becomes the controlling policy until synchronization resumes.

## Revocation semantics

### Online revocation

An active Central/Edge session or grant should be revoked by a versioned policy update or revocation record. The revocation must be:

- Tenant-scoped
- Targetable by grant ID, subject, scope, account, key ID, or authority as selected by the approved policy
- Idempotent under replay
- Propagated transactionally with outbox/inbox synchronization
- Audited without logging secrets or grant contents

The least acceptable semantic is account or grant status known to the local verifier. A separate revocation cache must use monotonic/versioned updates and must not accept stale higher-to-lower state transitions.

### Offline revocation limitation

A previously issued grant cannot be revoked immediately on a fully disconnected Device. Local revocation becomes effective only after the revocation reaches the local verifier and the local cache persists it.

The system must explicitly report:

- `valid locally` based on signature and cached state
- `revoked locally` after received and persisted synchronization
- `unknown/unreachable` when Central revocation cannot be confirmed
- `expired` independently of current network state

Offline access must not claim real-time revocation. The threat model must budget for the grant lifetime and the offline revocation synchronization window.

### Reconnect behavior

- Apply revocation and account-state updates durably before allowing affected new commands.
- Reconcile out-of-order grant revocation and permission projections using versioned state.
- Preserve an existing indeterminate command while reconciling it; do not convert uncertainty into automatic success or retry.
- Block grant renewals while issuer, key, account, or policy state is invalid.

## Browser credential review

Browser credentials are not offline grants.

The browser credential requirement is:

- Short-lived
- Issued after resource-level authentication and authorization
- Bound to one subject tenant/resource scope
- Bound to the exact NATS publish/subscribe subjects needed
- Without shared admin credentials or wildcard subject access
- Renewed through an authenticated refresh or reauthorization flow
- Revoked or expired on logout, disabled account, scope change, or policy change
- Transmitted only over HTTPS/TLS for deployed environments
- Never logged, persisted in application logs, or shipped as a shared build-time secret

Browser WebSocket access must add NATS account permissions as a second boundary; possession of a browser session alone must not imply NATS publication rights.

## NATS subject binding

Every grant or browser lease should map to an approved namespace. The namespace and permission matrix are not implemented and require E3-01A/E3-02A plus contract/ADR approval.

At minimum, the subject model must prevent:

- Publish outside the principal's tenant and owned Edge/Device scope
- Subscribe to another tenant's telemetry or command result subjects
- Browser publication to Device command subjects unless explicitly authorized and subject-scoped
- Wildcards that permit tenant or cross-edge prefix ambiguity
- Central or Edge impersonation as a Device source

NATS authentication complements, but does not replace, API and Device-side resource authorization.

## Command authorization

A Device receipt must verify all applicable grant/context fields before execution:

- Tenant and device match
- Device is the addressed owner
- Actuator belongs to the device and is not retired
- Principal or issued context is allowed to perform the action
- Payload is valid and within an approved safety envelope
- Command has not expired
- Command ID is idempotent and replay state is known
- One active command already exists on the actuator: reject or return deterministic busy
- Physical preconditions/interlocks pass

Success requires matching physical feedback. A timeout or mismatched feedback creates an indeterminate state requiring reconciliation. No automatic retry is permitted in that state.

## Secret handling

### Approved

- Keep signing private keys in an approved HSM/KMS/secret mechanism with environment-specific access control.
- Keep public verification keys or trust roots available locally at Device/Edge boundaries.
- Inject database, NATS, and service credentials at runtime through a human-approved secret mechanism.
- Redact credentials, bearer tokens, private-key material, and grant bytes from logs and diagnostic payloads.
- Use separate environment-specific keys, credentials, and subject namespaces.
- Rotate credentials after exposure and retain audit evidence without secret values.

### Prohibited

- Committing private keys, production tokens, passwords, or database URLs
- Reusing the local `industrial-dev-only` PostgreSQL password outside isolated development
- Using a shared NATS admin credential for browser or role clients
- Printing secrets during migration validation or troubleshooting
- Logging a signed grant or browser credential to support debugging

## Schema and implementation gaps

Current evidence does not provide grant-specific storage or verification:

- Central migration contains tenant/Edge/Device registry and outbox/inbox foundations, but no user, permission, grant, or signing-key tables.
- Device migration contains identity and `public_key_fingerprint`, but no grant key status, grant record, revocation cache, or verification metadata.
- Edge migration contains projected identity and fleet state, but no cached permission/grant version contract.
- Runtime role services expose status endpoints only; no auth/session/grant middleware exists.

These are implementation dependencies for E5-01A through E5-10A, not evidence of a usable grant system.

## Finding severity

- **Critical: placeholder signatures are not cryptographic verification.** Do not deploy offline command APIs or trust the placeholder in a control path.
- **High: missing grant issuer, storage, verification, and revocation contracts.** Do not deploy command APIs or offline control until E5-04A/E5-05A and tests are complete.
- **High: revocation cannot be real-time while disconnected.** Accept as a residual limitation with short offline lifetimes and observable synchronization lag.
- **High: browser and NATS credential scope are unresolved.** Require E3-02A and E5-08A evidence before browser command or telemetry access.
- **Medium: key management and secret deployment are unspecified.** Require an approved deployment secret model before shared or production-like environments.

## Open decisions requiring ADR/human approval

- Grant signing algorithm and canonical payload encoding
- Issuer and key trust hierarchy
- Maximum offline grant lifetime and clock-skew tolerance
- Key rotation overlap and old-key retirement window
- Revocation granularity and synchronization interval
- Browser credential lifetime and refresh behavior
- Device/Edge/NATS subject binding and cross-edge ownership routing
- Local LAN trust, TLS certificates, and split-horizon credential issuance
- Whether local password login is permitted at Device/Edge and how it differs from Central-issued offline credentials

## Recommended test matrix

| Test | Expected result |
|---|---|
| Valid grant in tenant, scope, lifetime | Allowed at authorized resource/action only |
| Tampered signature or payload | Denied |
| Wrong issuer/key/tenant/resource/action | Denied |
| Expired, future-dated, or malformed grant | Denied or reconciliation-required under approved clock policy |
| Grant replay | Idempotent processing; no duplicate actuator action |
| Revocation received while online | Denied after persisted synchronization |
| Revocation sent during partition | Remains unknown to disconnected verifier until received |
| Reconnect with stale, out-of-order revocation | Monotonic version rules preserve latest effective state |
| Browser credential expiry and refresh | Old credential denied; refresh issues only approved subject scope |
| Unauthorized NATS subject publish/subscribe | Denied by broker permissions and application policy |
| Duplicate or expired command | Deterministic busy or rejection; no unsafe execution |
| Missing/mismatched feedback | Indeterminate; reconciliation required; no blind retry |
| Key rotation overlap and retirement | Old key accepted only inside overlap; retired key denied |

## Acceptance gate

EPIC 5 and offline command work should remain blocked until:

1. E5-01A, E5-04A, E5-05A, E5-07A, E5-08A, and E5-10A have acceptance evidence.
2. The grant and key ADR is approved by a human decider.
3. Independent Security Reviewer approval covers the final format and test matrix.
4. NATS permission and browser subject matrices are tested in disposable environments.
5. No production secrets or credentials are introduced by the implementation.