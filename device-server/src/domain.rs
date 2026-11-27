use shared_types::{
    AuthorizationGrant, AuthorizationScope, ReconnectState, RetryPolicy, ServerRole, SyncEnvelope,
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleIdentity(ServerRole);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantVerificationError {
    UnknownIssuer,
    UnknownKey,
    Expired,
    NotYetValid,
    SubjectMismatch,
    ScopeMismatch,
    TamperedSignature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantVerifier {
    pub issuer: Uuid,
    pub key_id: String,
}

impl GrantVerifier {
    pub fn verify(
        &self,
        grant: &AuthorizationGrant,
        subject: Uuid,
        scope: &AuthorizationScope,
        now: i64,
    ) -> Result<(), GrantVerificationError> {
        if grant.issuer != self.issuer {
            return Err(GrantVerificationError::UnknownIssuer);
        }
        if grant.key_id != self.key_id {
            return Err(GrantVerificationError::UnknownKey);
        }
        if now < grant.issued_at {
            return Err(GrantVerificationError::NotYetValid);
        }
        if !grant.is_unexpired(now) {
            return Err(GrantVerificationError::Expired);
        }
        if grant.subject != subject {
            return Err(GrantVerificationError::SubjectMismatch);
        }
        if !grant.scope.contains(scope) {
            return Err(GrantVerificationError::ScopeMismatch);
        }
        if !grant.signature.structurally_valid() {
            return Err(GrantVerificationError::TamperedSignature);
        }
        Ok(())
    }
}

impl RoleIdentity {
    pub const fn device() -> Self {
        Self(ServerRole::Device)
    }

    pub const fn role(self) -> ServerRole {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDurableOutboxRecord {
    pub envelope: SyncEnvelope,
    pub state: ReconnectState,
    pub attempt_count: u32,
    pub next_attempt_at: i64,
    pub last_error: Option<String>,
}

impl DeviceDurableOutboxRecord {
    pub fn new(envelope: SyncEnvelope, now: i64) -> Self {
        Self {
            envelope,
            state: ReconnectState::Pending,
            attempt_count: 0,
            next_attempt_at: now,
            last_error: None,
        }
    }

    pub fn retry_failed(&mut self, policy: RetryPolicy, now: i64, error: String) {
        self.attempt_count = self.attempt_count.saturating_add(1);
        self.last_error = Some(error);
        if policy.can_retry(self.attempt_count) {
            self.next_attempt_at = now.saturating_add(policy.backoff_ms(self.attempt_count) as i64);
            self.state = ReconnectState::Pending;
        } else {
            self.state = ReconnectState::Poison;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::SignaturePlaceholder;

    fn grant(subject: Uuid, expires_at: i64) -> AuthorizationGrant {
        let tenant_id = Uuid::from_u128(1);
        let edge_id = Uuid::from_u128(2);
        let device_id = Uuid::from_u128(3);
        let actuator_id = Uuid::from_u128(4);
        AuthorizationGrant {
            grant_id: Uuid::from_u128(20),
            issuer: Uuid::from_u128(10),
            subject,
            key_id: "device-key-1".to_string(),
            issued_at: 100,
            expires_at,
            scope: AuthorizationScope::Actuator {
                tenant_id,
                edge_id,
                device_id,
                actuator_id,
            },
            signature: SignaturePlaceholder::placeholder("device-key-1"),
        }
    }

    #[test]
    fn grant_verifier_rejects_expiry_and_wrong_subject() {
        let subject = Uuid::from_u128(5);
        let verifier = GrantVerifier {
            issuer: Uuid::from_u128(10),
            key_id: "device-key-1".to_string(),
        };
        let scope = grant(subject, 200).scope.clone();

        assert_eq!(
            verifier.verify(&grant(subject, 200), subject, &scope, 200),
            Err(GrantVerificationError::Expired)
        );
        assert_eq!(
            verifier.verify(&grant(subject, 300), Uuid::from_u128(99), &scope, 100),
            Err(GrantVerificationError::SubjectMismatch)
        );
    }

    #[test]
    fn grant_verifier_rejects_tampered_signature() {
        let subject = Uuid::from_u128(5);
        let verifier = GrantVerifier {
            issuer: Uuid::from_u128(10),
            key_id: "device-key-1".to_string(),
        };
        let mut grant = grant(subject, 300);
        grant.signature.bytes.clear();

        assert_eq!(
            verifier.verify(&grant, subject, &grant.scope.clone(), 100),
            Err(GrantVerificationError::TamperedSignature)
        );
    }
}
