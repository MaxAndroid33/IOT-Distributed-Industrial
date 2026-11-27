# Certificate Rotation Runbook

## Scope

Certificates cover local TLS, NATS access, reverse proxies, OTLP endpoints, database transport, and browser routes. This repository has no production certificates.

## Preparation

- Inventory issuer, subject/SAN, algorithm, expiry, key owner, trust store, restart dependencies, and rollback trust.
- Create a dual-trust or staged-certificate window if the platform or devices cannot hot reload.
- Verify offline authorization grants are still local, signed, unexpired, and independently authorized. Certificate renewal must not be treated as authorization renewal.
- Test split-horizon routes and tenant/edge/device ownership with the candidate chain.
- Keep private keys in an approved secret manager. Never place private keys or tokens in Git or logs.

## Rotation

1. Issue or renew a certificate outside this repository.
2. Deploy the new CA/trust and certificate according to the owning component's compatibility order.
3. Start with non-authoritative or alternate routing if available.
4. Verify TLS chains, expiry, hostname/SAN, browser route, NATS subject access, PostgreSQL transport, and OTLP transport.
5. Remove the old certificate only after the overlap/rollback window expires and all consumers have observed the new trust.
6. Rotate keys or credentials if private key exposure is suspected; do not reuse the key pair.

## Failure modes

- Trust mismatch: restore the previous trust bundle and pause routing.
- Host/SAN mismatch: stop rollout and issue a corrected certificate.
- NATS or database reconnect failure: verify client trust and subject/identity scope before cycling services.
- Device or Edge offline state: ensure cached grants remain effective only until local expiry/synchronization, then reconcile access after recovery.

## Evidence

Record issuer, serial fingerprint, not-before/not-after, SAN category, deployment image/config digest, trust-store hash, affected endpoints, and independent review. Do not print or store private key material.
