use std::collections::HashMap;

use shared_types::{
    ActuatorCommand, AuthorizationScope, HealthResponse, ReadyResponse, ReconnectState,
    RetryPolicy, SyncAckStatus, SyncAcknowledgement, SyncEnvelope,
};

use crate::domain::{EdgeInboxRecord, EdgeOutboxRecord, RoleIdentity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncEnqueueDecision {
    Enqueued,
    Duplicate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeSyncService {
    policy: RetryPolicy,
    inbox: HashMap<(uuid::Uuid, uuid::Uuid), EdgeInboxRecord>,
    outbox: HashMap<(uuid::Uuid, String), EdgeOutboxRecord>,
}

impl EdgeSyncService {
    pub fn new(policy: RetryPolicy) -> Self {
        Self {
            policy,
            inbox: HashMap::new(),
            outbox: HashMap::new(),
        }
    }

    pub fn enqueue_outbox(&mut self, envelope: SyncEnvelope, now: i64) -> SyncEnqueueDecision {
        let key = (envelope.tenant_id, envelope.idempotency_key.clone());
        if self.outbox.contains_key(&key) {
            return SyncEnqueueDecision::Duplicate;
        }
        self.outbox
            .insert(key, EdgeOutboxRecord::new(envelope, now));
        SyncEnqueueDecision::Enqueued
    }

    pub fn receive_inbox(&mut self, envelope: SyncEnvelope) -> SyncAcknowledgement {
        let key = (envelope.tenant_id, envelope.event_id);
        if let Some(existing) = self.inbox.get(&key) {
            return SyncAcknowledgement {
                event_id: envelope.event_id,
                idempotency_key: envelope.idempotency_key,
                status: if existing.state == ReconnectState::Poison {
                    SyncAckStatus::Poison
                } else {
                    SyncAckStatus::Replay
                },
                received_sequence: envelope.sequence,
                detail: Some("duplicate event already received".to_string()),
            };
        }

        let state = if envelope.validate() {
            ReconnectState::Pending
        } else {
            ReconnectState::Poison
        };
        self.inbox.insert(
            key,
            EdgeInboxRecord {
                envelope: envelope.clone(),
                state,
                attempt_count: 0,
                last_error: if state == ReconnectState::Poison {
                    Some("invalid synchronization envelope".to_string())
                } else {
                    None
                },
            },
        );

        SyncAcknowledgement {
            event_id: envelope.event_id,
            idempotency_key: envelope.idempotency_key,
            status: if state == ReconnectState::Poison {
                SyncAckStatus::Poison
            } else {
                SyncAckStatus::Pending
            },
            received_sequence: envelope.sequence,
            detail: None,
        }
    }

    pub fn ack_inbox(&mut self, tenant_id: uuid::Uuid, event_id: uuid::Uuid) {
        if let Some(record) = self.inbox.get_mut(&(tenant_id, event_id)) {
            record.state = ReconnectState::Acked;
        }
    }

    pub fn ack_outbox(&mut self, tenant_id: uuid::Uuid, dedup_key: &str) {
        if let Some(record) = self.outbox.get_mut(&(tenant_id, dedup_key.to_string())) {
            record.state = ReconnectState::Acked;
            record.last_error = None;
        }
    }

    pub fn fail_outbox(&mut self, tenant_id: uuid::Uuid, dedup_key: &str, now: i64, error: &str) {
        if let Some(record) = self.outbox.get_mut(&(tenant_id, dedup_key.to_string())) {
            record.retry_failed(self.policy, now, error.to_string());
        }
    }

    pub fn due_outbox(&self, now: i64) -> Vec<SyncEnvelope> {
        self.outbox
            .values()
            .filter(|record| {
                record.state == ReconnectState::Pending && record.next_attempt_at <= now
            })
            .map(|record| record.envelope.clone())
            .collect()
    }

    pub fn outbox_state(&self, tenant_id: uuid::Uuid, dedup_key: &str) -> Option<ReconnectState> {
        self.outbox
            .get(&(tenant_id, dedup_key.to_string()))
            .map(|record| record.state)
    }

    pub fn replay_outbox(&mut self, tenant_id: uuid::Uuid, dedup_key: &str) {
        if let Some(record) = self.outbox.get_mut(&(tenant_id, dedup_key.to_string())) {
            if record.state == ReconnectState::Acked {
                record.state = ReconnectState::Replay;
            }
        }
    }
}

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
    use shared_types::ServerRole;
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

    fn sync_envelope() -> SyncEnvelope {
        SyncEnvelope {
            event_id: Uuid::from_u128(100),
            idempotency_key: "tenant-1:event-100".to_string(),
            source_role: ServerRole::Device,
            source_id: "device-1".to_string(),
            tenant_id: Uuid::from_u128(1),
            aggregate_type: "telemetry".to_string(),
            aggregate_id: Uuid::from_u128(2),
            sequence: 7,
            occurred_at: 1_700_000_000,
            payload: serde_json::json!({"value": 42}),
        }
    }

    #[test]
    fn edge_inbox_deduplicates_and_replays_duplicate() {
        let mut sync = EdgeSyncService::new(RetryPolicy::bounded());
        let envelope = sync_envelope();

        let first = sync.receive_inbox(envelope.clone());
        let duplicate = sync.receive_inbox(envelope);

        assert_eq!(first.status, SyncAckStatus::Pending);
        assert_eq!(duplicate.status, SyncAckStatus::Replay);
    }

    #[test]
    fn edge_outbox_ack_retry_and_poison_states_are_explicit() {
        let mut sync = EdgeSyncService::new(RetryPolicy {
            max_attempts: 2,
            base_backoff_ms: 10,
            max_backoff_ms: 20,
        });
        let envelope = sync_envelope();
        let tenant_id = envelope.tenant_id;

        assert_eq!(
            sync.enqueue_outbox(envelope, 100),
            SyncEnqueueDecision::Enqueued
        );
        sync.fail_outbox(tenant_id, "tenant-1:event-100", 100, "offline");
        assert_eq!(
            sync.outbox_state(tenant_id, "tenant-1:event-100"),
            Some(ReconnectState::Pending)
        );
        sync.fail_outbox(tenant_id, "tenant-1:event-100", 120, "still offline");
        assert_eq!(
            sync.outbox_state(tenant_id, "tenant-1:event-100"),
            Some(ReconnectState::Poison)
        );

        sync.ack_outbox(tenant_id, "tenant-1:event-100");
        assert_eq!(
            sync.outbox_state(tenant_id, "tenant-1:event-100"),
            Some(ReconnectState::Acked)
        );
    }

    #[test]
    fn edge_outbox_replay_preserves_dedup_key() {
        let mut sync = EdgeSyncService::new(RetryPolicy::bounded());
        let envelope = sync_envelope();
        let tenant_id = envelope.tenant_id;
        sync.enqueue_outbox(envelope, 100);
        sync.ack_outbox(tenant_id, "tenant-1:event-100");
        sync.replay_outbox(tenant_id, "tenant-1:event-100");

        assert_eq!(
            sync.outbox_state(tenant_id, "tenant-1:event-100"),
            Some(ReconnectState::Replay)
        );
    }
}
