use shared_types::{
    AuthorizationGrant, AuthorizationScope, ReconnectState, RetryPolicy, ServerRole, SyncEnvelope,
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleIdentity(ServerRole);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrantProjection {
    grants: std::collections::HashMap<Uuid, AuthorizationGrant>,
}

impl GrantProjection {
    pub fn project(&mut self, grant: AuthorizationGrant) {
        self.grants.insert(grant.grant_id, grant);
    }

    pub fn revoke(&mut self, grant_id: Uuid) {
        self.grants.remove(&grant_id);
    }

    pub fn grant(&self, grant_id: Uuid) -> Option<&AuthorizationGrant> {
        self.grants.get(&grant_id)
    }

    pub fn is_active(
        &self,
        grant_id: Uuid,
        subject: Uuid,
        scope: &AuthorizationScope,
        now: i64,
    ) -> bool {
        self.grants.get(&grant_id).is_some_and(|grant| {
            grant.subject == subject && grant.is_unexpired(now) && grant.scope.contains(scope)
        })
    }
}

impl RoleIdentity {
    pub const fn edge() -> Self {
        Self(ServerRole::Edge)
    }

    pub const fn role(self) -> ServerRole {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeInboxRecord {
    pub envelope: SyncEnvelope,
    pub state: ReconnectState,
    pub attempt_count: u32,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeOutboxRecord {
    pub envelope: SyncEnvelope,
    pub state: ReconnectState,
    pub attempt_count: u32,
    pub next_attempt_at: i64,
    pub last_error: Option<String>,
}

impl EdgeOutboxRecord {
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
            let backoff = policy.backoff_ms(self.attempt_count);
            self.next_attempt_at = now.saturating_add(backoff as i64);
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
        AuthorizationGrant {
            grant_id: Uuid::from_u128(20),
            issuer: Uuid::from_u128(10),
            subject,
            key_id: "edge-key-1".to_string(),
            issued_at: 100,
            expires_at,
            scope: AuthorizationScope::Tenant { tenant_id },
            signature: SignaturePlaceholder::placeholder("edge-key-1"),
        }
    }

    #[test]
    fn projection_tracks_expiry_and_subject() {
        let subject = Uuid::from_u128(2);
        let tenant_id = Uuid::from_u128(1);
        let mut projection = GrantProjection::default();
        projection.project(grant(subject, 200));

        assert!(projection.is_active(
            Uuid::from_u128(20),
            subject,
            &AuthorizationScope::Tenant { tenant_id },
            199
        ));
        assert!(!projection.is_active(
            Uuid::from_u128(20),
            subject,
            &AuthorizationScope::Tenant { tenant_id },
            200
        ),);
    }

    #[test]
    fn revocation_removes_projected_grant() {
        let subject = Uuid::from_u128(2);
        let mut projection = GrantProjection::default();
        projection.project(grant(subject, 300));
        projection.revoke(Uuid::from_u128(20));
        assert!(projection.grant(Uuid::from_u128(20)).is_none());
    }
}
