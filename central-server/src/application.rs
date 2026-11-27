use shared_types::{ActuatorCommand, AuthorizationScope, HealthResponse, ReadyResponse};

use crate::domain::RoleIdentity;

#[derive(Debug, Clone, Copy)]
pub struct StatusService {
    role: RoleIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandApiDecision {
    Accepted,
    Forbidden,
    InvalidTarget,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandApiPolicy {
    pub tenant_id: uuid::Uuid,
}

impl CommandApiPolicy {
    pub fn evaluate(
        &self,
        command: &ActuatorCommand,
        granted_scope: &AuthorizationScope,
        now: i64,
    ) -> CommandApiDecision {
        if command.tenant_id != self.tenant_id
            || !matches!(
                granted_scope,
                AuthorizationScope::Tenant { tenant_id } if *tenant_id == self.tenant_id
            )
        {
            return CommandApiDecision::Forbidden;
        }
        if !command.is_unexpired(now) {
            return CommandApiDecision::Expired;
        }
        if !granted_scope.contains(&command.target_scope()) {
            return CommandApiDecision::InvalidTarget;
        }
        CommandApiDecision::Accepted
    }
}

impl StatusService {
    pub const fn new(role: RoleIdentity) -> Self {
        Self { role }
    }

    pub fn health(&self) -> HealthResponse {
        HealthResponse {
            role: self.role.role(),
            status: "ok".to_string(),
        }
    }

    pub fn ready(&self) -> ReadyResponse {
        ReadyResponse {
            role: self.role.role(),
            ready: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn command(tenant_id: Uuid) -> ActuatorCommand {
        ActuatorCommand {
            command_id: Uuid::from_u128(10),
            tenant_id,
            edge_id: Uuid::from_u128(2),
            device_id: Uuid::from_u128(3),
            actuator_id: Uuid::from_u128(4),
            issuer: Uuid::from_u128(5),
            payload: serde_json::json!({"state": "on"}),
            expires_at: 200,
            idempotency_key: "idem-1".to_string(),
            correlation_id: Uuid::from_u128(6),
        }
    }

    #[test]
    fn command_policy_preserves_tenant_ownership() {
        let tenant_id = Uuid::from_u128(1);
        let policy = CommandApiPolicy { tenant_id };
        let granted = AuthorizationScope::Tenant { tenant_id };

        assert_eq!(
            policy.evaluate(&command(tenant_id), &granted, 100),
            CommandApiDecision::Accepted
        );
        assert_eq!(
            policy.evaluate(&command(Uuid::from_u128(99)), &granted, 100),
            CommandApiDecision::Forbidden
        );
    }

    #[test]
    fn command_policy_rejects_expiry_and_wrong_target() {
        let tenant_id = Uuid::from_u128(1);
        let policy = CommandApiPolicy { tenant_id };
        let granted = AuthorizationScope::Tenant { tenant_id };
        assert_eq!(
            policy.evaluate(&command(tenant_id), &granted, 200),
            CommandApiDecision::Expired
        );

        let wrong_target = AuthorizationScope::Actuator {
            tenant_id,
            edge_id: Uuid::from_u128(2),
            device_id: Uuid::from_u128(3),
            actuator_id: Uuid::from_u128(99),
        };
        assert_eq!(
            policy.evaluate(&command(tenant_id), &wrong_target, 100),
            CommandApiDecision::Forbidden
        );
    }
}
