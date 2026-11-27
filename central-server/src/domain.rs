use shared_types::{AuthorizationGrant, AuthorizationScope, ServerRole, SignaturePlaceholder};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleIdentity(ServerRole);

impl RoleIdentity {
    pub const fn central() -> Self {
        Self(ServerRole::Central)
    }

    pub const fn role(self) -> ServerRole {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSession {
    pub session_id: Uuid,
    pub subject: Uuid,
    pub tenant_id: Uuid,
    pub issued_at: i64,
    pub expires_at: i64,
}

impl AuthSession {
    pub fn is_active(&self, now: i64) -> bool {
        now >= self.issued_at && now < self.expires_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CentralGrantIssuer {
    pub issuer: Uuid,
    pub key_id: String,
}

impl CentralGrantIssuer {
    pub fn issue(
        &self,
        subject: Uuid,
        tenant_id: Uuid,
        scope: AuthorizationScope,
        issued_at: i64,
        expires_at: i64,
    ) -> AuthorizationGrant {
        AuthorizationGrant {
            grant_id: Uuid::new_v4(),
            issuer: self.issuer,
            subject,
            key_id: self.key_id.clone(),
            issued_at,
            expires_at,
            scope: if scope.tenant_id() == tenant_id {
                scope
            } else {
                AuthorizationScope::Tenant { tenant_id }
            },
            signature: SignaturePlaceholder::placeholder(&self.key_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn central_session_expires() {
        let session = AuthSession {
            session_id: Uuid::from_u128(1),
            subject: Uuid::from_u128(2),
            tenant_id: Uuid::from_u128(3),
            issued_at: 100,
            expires_at: 200,
        };

        assert!(session.is_active(199));
        assert!(!session.is_active(200));
    }

    #[test]
    fn issued_grant_has_identity_and_scope() {
        let issuer = CentralGrantIssuer {
            issuer: Uuid::from_u128(10),
            key_id: "central-key-1".to_string(),
        };
        let tenant_id = Uuid::from_u128(1);
        let grant = issuer.issue(
            Uuid::from_u128(2),
            tenant_id,
            AuthorizationScope::Tenant { tenant_id },
            100,
            200,
        );

        assert_eq!(grant.issuer, issuer.issuer);
        assert_eq!(grant.key_id, issuer.key_id);
        assert_eq!(grant.issued_at, 100);
        assert_eq!(grant.expires_at, 200);
    }
}
