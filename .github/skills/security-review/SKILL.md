---
name: security-review
description: "Use for threat modeling and security review of authentication, authorization, NATS permissions, offline grants, secrets, TLS, tenant isolation, and command safety."
---

# Security Review Workflow

1. Map trust boundaries and resource ownership across Central, Edge, and Device.
2. Trace identity, grant, session, API, and NATS authorization paths.
3. Test expiry, tampering, revocation, wrong-resource access, key rotation, and credential leakage.
4. Review command authorization and physical safety boundaries.
5. Never access production secrets or apply security-policy changes unilaterally.
6. Report severity, evidence, affected files, mitigation, and residual risk.
