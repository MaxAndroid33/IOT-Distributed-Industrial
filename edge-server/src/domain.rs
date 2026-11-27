use shared_types::{AuthorizationGrant, AuthorizationScope, ServerRole};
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
