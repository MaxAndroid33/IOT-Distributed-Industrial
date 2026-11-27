use std::collections::HashMap;

use shared_types::{
    ActuatorCommand, AuthorizationScope, CommandResult, CommandState, HealthResponse,
    ReadyResponse, ReconnectState, RetryPolicy, SyncEnvelope,
};
use uuid::Uuid;

use crate::domain::{DeviceDurableOutboxRecord, RoleIdentity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncEnqueueDecision {
    Enqueued,
    Duplicate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDurableOutbox {
    policy: RetryPolicy,
    records: HashMap<(Uuid, String), DeviceDurableOutboxRecord>,
}

impl DeviceDurableOutbox {
    pub fn new(policy: RetryPolicy) -> Self {
        Self {
            policy,
            records: HashMap::new(),
        }
    }

    pub fn enqueue(&mut self, envelope: SyncEnvelope, now: i64) -> SyncEnqueueDecision {
        let key = (envelope.tenant_id, envelope.idempotency_key.clone());
        if self.records.contains_key(&key) {
            return SyncEnqueueDecision::Duplicate;
        }
        self.records
            .insert(key, DeviceDurableOutboxRecord::new(envelope, now));
        SyncEnqueueDecision::Enqueued
    }

    pub fn fail(&mut self, tenant_id: Uuid, dedup_key: &str, now: i64, error: &str) {
        if let Some(record) = self.records.get_mut(&(tenant_id, dedup_key.to_string())) {
            record.retry_failed(self.policy, now, error.to_string());
        }
    }

    pub fn ack(&mut self, tenant_id: Uuid, dedup_key: &str) {
        if let Some(record) = self.records.get_mut(&(tenant_id, dedup_key.to_string())) {
            record.state = ReconnectState::Acked;
            record.last_error = None;
        }
    }

    pub fn replay(&mut self, tenant_id: Uuid, dedup_key: &str) {
        if let Some(record) = self.records.get_mut(&(tenant_id, dedup_key.to_string())) {
            record.state = ReconnectState::Replay;
        }
    }

    pub fn due(&self, now: i64) -> Vec<SyncEnvelope> {
        self.records
            .values()
            .filter(|record| {
                record.state == ReconnectState::Pending && record.next_attempt_at <= now
            })
            .map(|record| record.envelope.clone())
            .collect()
    }

    pub fn state(&self, tenant_id: Uuid, dedup_key: &str) -> Option<ReconnectState> {
        self.records
            .get(&(tenant_id, dedup_key.to_string()))
            .map(|record| record.state)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StatusService {
    role: RoleIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservationDecision {
    Reserved,
    Busy,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActuatorReservation {
    pub command_id: Uuid,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReservationPolicy {
    reservations: std::collections::HashMap<Uuid, ActuatorReservation>,
}

impl ReservationPolicy {
    pub fn reserve(&mut self, command: &ActuatorCommand, now: i64) -> ReservationDecision {
        if !command.is_unexpired(now) {
            return ReservationDecision::Expired;
        }

        match self.reservations.get(&command.actuator_id) {
            Some(reservation) if reservation.expires_at > now => ReservationDecision::Busy,
            _ => {
                self.reservations.insert(
                    command.actuator_id,
                    ActuatorReservation {
                        command_id: command.command_id,
                        expires_at: command.expires_at,
                    },
                );
                ReservationDecision::Reserved
            }
        }
    }

    pub fn release(&mut self, actuator_id: Uuid) {
        self.reservations.remove(&actuator_id);
    }

    pub fn indeterminate_timeout(&self, command_id: Uuid, now: i64) -> Option<CommandResult> {
        let (actuator_id, reservation) = self
            .reservations
            .iter()
            .find(|(_, reservation)| reservation.command_id == command_id)?;

        if reservation.expires_at > now {
            return None;
        }

        Some(CommandResult {
            command_id,
            correlation_id: Uuid::nil(),
            state: CommandState::Indeterminate,
            occurred_at: now,
            detail: Some(format!("command timeout on actuator {}", actuator_id)),
        })
    }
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
        device_id: Uuid,
        granted_scope: &AuthorizationScope,
        now: i64,
    ) -> CommandApiDecision {
        if command.device_id != device_id {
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

    fn command(command_id: Uuid, expires_at: i64) -> ActuatorCommand {
        let tenant_id = Uuid::from_u128(1);
        ActuatorCommand {
            command_id,
            tenant_id,
            edge_id: Uuid::from_u128(2),
            device_id: Uuid::from_u128(3),
            actuator_id: Uuid::from_u128(4),
            issuer: Uuid::from_u128(5),
            payload: serde_json::json!({"state": "on"}),
            expires_at,
            idempotency_key: "idem-1".to_string(),
            correlation_id: Uuid::from_u128(6),
        }
    }

    #[test]
    fn one_active_command_per_actuator_is_enforced() {
        let mut policy = ReservationPolicy::default();
        let first = command(Uuid::from_u128(10), 300);
        let second = command(Uuid::from_u128(11), 300);

        assert_eq!(policy.reserve(&first, 100), ReservationDecision::Reserved);
        assert_eq!(policy.reserve(&second, 101), ReservationDecision::Busy);

        policy.release(first.actuator_id);
        assert_eq!(policy.reserve(&second, 102), ReservationDecision::Reserved);
    }

    #[test]
    fn indeterminate_timeout_is_reconciled_not_released() {
        let mut policy = ReservationPolicy::default();
        let command = command(Uuid::from_u128(10), 200);
        assert_eq!(policy.reserve(&command, 100), ReservationDecision::Reserved);

        assert_eq!(policy.indeterminate_timeout(command.command_id, 199), None);
        let result = policy
            .indeterminate_timeout(command.command_id, 200)
            .expect("timeout should become indeterminate");
        assert_eq!(result.state, CommandState::Indeterminate);
        assert!(policy.reservations.contains_key(&command.actuator_id));

        assert_eq!(policy.reserve(&command, 201), ReservationDecision::Expired);
    }

    #[test]
    fn command_api_policy_preserves_device_ownership() {
        let command = command(Uuid::from_u128(10), 300);
        let policy = CommandApiPolicy;
        let granted = AuthorizationScope::Actuator {
            tenant_id: command.tenant_id,
            edge_id: command.edge_id,
            device_id: command.device_id,
            actuator_id: command.actuator_id,
        };

        assert_eq!(
            policy.evaluate(&command, command.device_id, &granted, 100),
            CommandApiDecision::Accepted
        );
        assert_eq!(
            policy.evaluate(&command, Uuid::from_u128(99), &granted, 100),
            CommandApiDecision::Forbidden
        );
    }

    fn sync_envelope() -> SyncEnvelope {
        SyncEnvelope {
            event_id: Uuid::from_u128(100),
            idempotency_key: "device-1:event-100".to_string(),
            source_role: shared_types::ServerRole::Device,
            source_id: "device-1".to_string(),
            tenant_id: Uuid::from_u128(1),
            aggregate_type: "actuator_state".to_string(),
            aggregate_id: Uuid::from_u128(4),
            sequence: 3,
            occurred_at: 1_700_000_000,
            payload: serde_json::json!({"confirmed": true}),
        }
    }

    #[test]
    fn device_outbox_deduplicates_by_tenant_and_idempotency_key() {
        let mut outbox = DeviceDurableOutbox::new(RetryPolicy::bounded());
        let envelope = sync_envelope();

        assert_eq!(
            outbox.enqueue(envelope.clone(), 100),
            SyncEnqueueDecision::Enqueued
        );
        assert_eq!(
            outbox.enqueue(envelope, 101),
            SyncEnqueueDecision::Duplicate
        );
    }

    #[test]
    fn device_outbox_retry_bounds_and_ack_are_explicit() {
        let mut outbox = DeviceDurableOutbox::new(RetryPolicy {
            max_attempts: 2,
            base_backoff_ms: 10,
            max_backoff_ms: 20,
        });
        let envelope = sync_envelope();
        let tenant_id = envelope.tenant_id;

        outbox.enqueue(envelope, 100);
        outbox.fail(tenant_id, "device-1:event-100", 100, "offline");
        assert_eq!(
            outbox.state(tenant_id, "device-1:event-100"),
            Some(ReconnectState::Pending)
        );
        outbox.fail(tenant_id, "device-1:event-100", 120, "offline");
        assert_eq!(
            outbox.state(tenant_id, "device-1:event-100"),
            Some(ReconnectState::Poison)
        );

        outbox.ack(tenant_id, "device-1:event-100");
        assert_eq!(
            outbox.state(tenant_id, "device-1:event-100"),
            Some(ReconnectState::Acked)
        );
    }

    #[test]
    fn device_outbox_replay_is_a_distinct_state() {
        let mut outbox = DeviceDurableOutbox::new(RetryPolicy::bounded());
        let envelope = sync_envelope();
        let tenant_id = envelope.tenant_id;

        outbox.enqueue(envelope, 100);
        outbox.replay(tenant_id, "device-1:event-100");
        assert_eq!(
            outbox.state(tenant_id, "device-1:event-100"),
            Some(ReconnectState::Replay)
        );
    }
}
