use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
}
