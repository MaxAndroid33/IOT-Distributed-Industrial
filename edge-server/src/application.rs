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
pub struct CommandApiPolicy;

impl CommandApiPolicy {
    pub fn evaluate(
        &self,
        command: &ActuatorCommand,
        edge_id: uuid::Uuid,
        granted_scope: &AuthorizationScope,
        now: i64,
    ) -> CommandApiDecision {
        if command.edge_id != edge_id
            || !matches!(
                granted_scope,
                AuthorizationScope::Tenant { .. }
                    | AuthorizationScope::Edge { .. }
                    | AuthorizationScope::Device { .. }
                    | AuthorizationScope::Actuator { .. }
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

    fn command() -> ActuatorCommand {
        let tenant_id = Uuid::from_u128(1);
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
    fn edge_policy_checks_owned_edge_and_scope() {
        let policy = CommandApiPolicy;
        let command = command();
        let granted = AuthorizationScope::Actuator {
            tenant_id: command.tenant_id,
            edge_id: command.edge_id,
            device_id: command.device_id,
            actuator_id: command.actuator_id,
        };

        assert_eq!(
            policy.evaluate(&command, command.edge_id, &granted, 100),
            CommandApiDecision::Accepted
        );

        let wrong_edge = Uuid::from_u128(99);
        assert_eq!(
            policy.evaluate(&command, wrong_edge, &granted, 100),
            CommandApiDecision::Forbidden
        );
    }
}
