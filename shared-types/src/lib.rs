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
}
