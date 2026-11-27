use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ServerRole {
    Central,
    Edge,
    Device,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthResponse {
    pub role: ServerRole,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadyResponse {
    pub role: ServerRole,
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventEnvelope {
    pub event_id: Uuid,
    pub schema_version: u32,
    pub source: String,
    pub aggregate_id: Uuid,
    pub sequence: u64,
    pub occurred_at: i64,
    pub correlation_id: Uuid,
    pub payload_type: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TelemetryQuality {
    Good,
    Uncertain,
    Bad,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetrySample {
    pub device_id: Uuid,
    pub sensor_id: Uuid,
    pub sample_time: i64,
    pub sequence: u64,
    pub value: f64,
    pub unit: String,
    pub quality: TelemetryQuality,
    pub schema_version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetryEnvelope {
    pub event_id: Uuid,
    pub schema_version: u32,
    pub source: String,
    pub aggregate_id: Uuid,
    pub sequence: u64,
    pub occurred_at: i64,
    pub correlation_id: Uuid,
    pub payload: TelemetrySample,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalRole {
    Operator,
    Service,
    Central,
    Edge,
    Device,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthorizationScope {
    Tenant {
        tenant_id: Uuid,
    },
    Edge {
        tenant_id: Uuid,
        edge_id: Uuid,
    },
    Device {
        tenant_id: Uuid,
        edge_id: Uuid,
        device_id: Uuid,
    },
    Actuator {
        tenant_id: Uuid,
        edge_id: Uuid,
        device_id: Uuid,
        actuator_id: Uuid,
    },
}

impl AuthorizationScope {
    pub fn tenant_id(&self) -> Uuid {
        match *self {
            Self::Tenant { tenant_id }
            | Self::Edge { tenant_id, .. }
            | Self::Device { tenant_id, .. }
            | Self::Actuator { tenant_id, .. } => tenant_id,
        }
    }

    pub fn contains(&self, requested: &AuthorizationScope) -> bool {
        match (self, requested) {
            (
                Self::Tenant { tenant_id: granted },
                Self::Tenant {
                    tenant_id: requested,
                },
            ) => granted == requested,
            (Self::Tenant { tenant_id: granted }, scope) => granted == &scope.tenant_id(),
            (
                Self::Edge {
                    tenant_id: granted_tenant,
                    edge_id: granted_edge,
                },
                Self::Edge {
                    tenant_id: requested_tenant,
                    edge_id: requested_edge,
                },
            ) => granted_tenant == requested_tenant && granted_edge == requested_edge,
            (
                Self::Edge {
                    tenant_id: granted_tenant,
                    edge_id: granted_edge,
                },
                scope @ (Self::Device { .. } | Self::Actuator { .. }),
            ) => {
                granted_tenant == &scope.tenant_id()
                    && match scope {
                        AuthorizationScope::Device { edge_id, .. }
                        | AuthorizationScope::Actuator { edge_id, .. } => granted_edge == edge_id,
                        AuthorizationScope::Tenant { .. } | AuthorizationScope::Edge { .. } => {
                            false
                        }
                    }
            }
            (
                Self::Device {
                    tenant_id: granted_tenant,
                    edge_id: granted_edge,
                    device_id: granted_device,
                },
                Self::Device {
                    tenant_id: requested_tenant,
                    edge_id: requested_edge,
                    device_id: requested_device,
                },
            ) => {
                granted_tenant == requested_tenant
                    && granted_edge == requested_edge
                    && granted_device == requested_device
            }
            (
                Self::Device {
                    tenant_id: granted_tenant,
                    edge_id: granted_edge,
                    device_id: granted_device,
                },
                Self::Actuator {
                    tenant_id: requested_tenant,
                    edge_id: requested_edge,
                    device_id: requested_device,
                    ..
                },
            ) => {
                granted_tenant == requested_tenant
                    && granted_edge == requested_edge
                    && granted_device == requested_device
            }
            (
                Self::Actuator {
                    tenant_id: granted_tenant,
                    edge_id: granted_edge,
                    device_id: granted_device,
                    actuator_id: granted_actuator,
                },
                Self::Actuator {
                    tenant_id: requested_tenant,
                    edge_id: requested_edge,
                    device_id: requested_device,
                    actuator_id: requested_actuator,
                },
            ) => {
                granted_tenant == requested_tenant
                    && granted_edge == requested_edge
                    && granted_device == requested_device
                    && granted_actuator == requested_actuator
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrincipalIdentity {
    pub subject: Uuid,
    pub role: PrincipalRole,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignaturePlaceholder {
    pub algorithm: String,
    pub bytes: Vec<u8>,
}

impl SignaturePlaceholder {
    pub fn placeholder(key_id: &str) -> Self {
        Self {
            algorithm: "placeholder-v1".to_string(),
            bytes: format!("unsigned:{}", key_id).into_bytes(),
        }
    }

    pub fn structurally_valid(&self) -> bool {
        self.algorithm == "placeholder-v1" && !self.bytes.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthorizationGrant {
    pub grant_id: Uuid,
    pub issuer: Uuid,
    pub subject: Uuid,
    pub key_id: String,
    pub issued_at: i64,
    pub expires_at: i64,
    pub scope: AuthorizationScope,
    pub signature: SignaturePlaceholder,
}

impl AuthorizationGrant {
    pub fn is_unexpired(&self, now: i64) -> bool {
        now < self.expires_at
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CommandState {
    Accepted,
    Dispatched,
    Confirmed,
    Indeterminate,
    Failed,
    Busy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActuatorCommand {
    pub command_id: Uuid,
    pub tenant_id: Uuid,
    pub edge_id: Uuid,
    pub device_id: Uuid,
    pub actuator_id: Uuid,
    pub issuer: Uuid,
    pub payload: serde_json::Value,
    pub expires_at: i64,
    pub idempotency_key: String,
    pub correlation_id: Uuid,
}

impl ActuatorCommand {
    pub fn target_scope(&self) -> AuthorizationScope {
        AuthorizationScope::Actuator {
            tenant_id: self.tenant_id,
            edge_id: self.edge_id,
            device_id: self.device_id,
            actuator_id: self.actuator_id,
        }
    }

    pub fn is_unexpired(&self, now: i64) -> bool {
        now < self.expires_at
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommandResult {
    pub command_id: Uuid,
    pub correlation_id: Uuid,
    pub state: CommandState,
    pub occurred_at: i64,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReservationState {
    Available,
    Reserved,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_envelope_round_trips_through_json() {
        let event = EventEnvelope {
            event_id: Uuid::nil(),
            schema_version: 1,
            source: "test-device".to_string(),
            aggregate_id: Uuid::nil(),
            sequence: 1,
            occurred_at: 0,
            correlation_id: Uuid::nil(),
            payload_type: "test.v1".to_string(),
        };

        let json = serde_json::to_string(&event).unwrap();
        let decoded: EventEnvelope = serde_json::from_str(&json).unwrap();
        assert_eq!(event, decoded);
    }

    #[test]
    fn telemetry_envelope_round_trips_through_json() {
        let envelope = TelemetryEnvelope {
            event_id: Uuid::from_u128(1),
            schema_version: 1,
            source: "device-1".to_string(),
            aggregate_id: Uuid::from_u128(2),
            sequence: 7,
            occurred_at: 1_700_000_000_000,
            correlation_id: Uuid::from_u128(3),
            payload: TelemetrySample {
                device_id: Uuid::from_u128(2),
                sensor_id: Uuid::from_u128(4),
                sample_time: 1_699_999_999_000,
                sequence: 7,
                value: 42.5,
                unit: "C".to_string(),
                quality: TelemetryQuality::Good,
                schema_version: 1,
            },
        };

        let json = serde_json::to_string(&envelope).unwrap();
        let decoded: TelemetryEnvelope = serde_json::from_str(&json).unwrap();
        assert_eq!(envelope, decoded);
    }

    #[test]
    fn authorization_scope_round_trips_and_contains_resource() {
        let tenant_id = Uuid::from_u128(1);
        let edge_id = Uuid::from_u128(2);
        let device_id = Uuid::from_u128(3);
        let actuator_id = Uuid::from_u128(4);
        let scope = AuthorizationScope::Actuator {
            tenant_id,
            edge_id,
            device_id,
            actuator_id,
        };

        let json = serde_json::to_string(&scope).unwrap();
        let decoded: AuthorizationScope = serde_json::from_str(&json).unwrap();
        assert_eq!(scope, decoded);

        let granted = AuthorizationScope::Actuator {
            tenant_id,
            edge_id,
            device_id,
            actuator_id,
        };
        assert!(granted.contains(&scope));
    }

    #[test]
    fn actuator_command_round_trips_through_json() {
        let command = ActuatorCommand {
            command_id: Uuid::from_u128(10),
            tenant_id: Uuid::from_u128(1),
            edge_id: Uuid::from_u128(2),
            device_id: Uuid::from_u128(3),
            actuator_id: Uuid::from_u128(4),
            issuer: Uuid::from_u128(5),
            payload: serde_json::json!({"setpoint": 42}),
            expires_at: 1_700_000_060,
            idempotency_key: "idem-1".to_string(),
            correlation_id: Uuid::from_u128(6),
        };

        let json = serde_json::to_string(&command).unwrap();
        let decoded: ActuatorCommand = serde_json::from_str(&json).unwrap();
        assert_eq!(command, decoded);
    }
}
