use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Duration;

use bytes::Bytes;
use shared_types::{TelemetryEnvelope, TelemetryQuality, TelemetrySample};
use tokio::sync::mpsc;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryRetryPolicy {
    pub max_attempts: u32,
    pub initial_delay: Duration,
    pub max_delay: Duration,
}

impl Default for TelemetryRetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_delay: Duration::from_millis(50),
            max_delay: Duration::from_secs(2),
        }
    }
}

impl TelemetryRetryPolicy {
    pub fn delay_for_attempt(self, attempt: u32) -> Duration {
        let delay = self.initial_delay.saturating_mul(attempt.max(1));
        delay.min(self.max_delay)
    }
}

#[derive(Debug)]
pub enum TelemetryProducerError {
    QueueClosed,
    QueueFull,
    Serialization(String),
    Publish { attempts: u32, message: String },
    InvalidEnvelope(&'static str),
}

impl Display for TelemetryProducerError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::QueueClosed => formatter.write_str("telemetry queue is closed"),
            Self::QueueFull => formatter.write_str("telemetry queue is full"),
            Self::Serialization(message) => {
                write!(formatter, "telemetry serialization failed: {message}")
            }
            Self::Publish { attempts, message } => {
                write!(
                    formatter,
                    "telemetry publish failed after {attempts} attempts: {message}"
                )
            }
            Self::InvalidEnvelope(reason) => {
                write!(formatter, "invalid telemetry envelope: {reason}")
            }
        }
    }
}

impl Error for TelemetryProducerError {}

pub fn telemetry_subject(device_id: Uuid) -> Result<String, TelemetryProducerError> {
    if device_id.is_nil() {
        return Err(TelemetryProducerError::InvalidEnvelope(
            "device_id must not be nil",
        ));
    }
    Ok(format!("iot.v1.device.{device_id}.telemetry"))
}

pub struct TelemetrySampleSpec {
    pub sensor_id: Uuid,
    pub sample_time: i64,
    pub sequence: u64,
    pub value: f64,
    pub unit: String,
    pub quality: TelemetryQuality,
}

pub fn telemetry_envelope(
    device_id: Uuid,
    spec: TelemetrySampleSpec,
    occurred_at: i64,
) -> Result<TelemetryEnvelope, TelemetryProducerError> {
    if device_id.is_nil() {
        return Err(TelemetryProducerError::InvalidEnvelope(
            "device_id must not be nil",
        ));
    }
    if spec.sensor_id.is_nil() {
        return Err(TelemetryProducerError::InvalidEnvelope(
            "sensor_id must not be nil",
        ));
    }
    if spec.unit.trim().is_empty() {
        return Err(TelemetryProducerError::InvalidEnvelope(
            "unit must not be empty",
        ));
    }
    if !spec.value.is_finite() {
        return Err(TelemetryProducerError::InvalidEnvelope(
            "value must be finite",
        ));
    }

    Ok(TelemetryEnvelope {
        event_id: Uuid::new_v4(),
        schema_version: 1,
        source: format!("device:{device_id}"),
        aggregate_id: device_id,
        sequence: spec.sequence,
        occurred_at,
        correlation_id: Uuid::new_v4(),
        payload: TelemetrySample {
            device_id,
            sensor_id: spec.sensor_id,
            sample_time: spec.sample_time,
            sequence: spec.sequence,
            value: spec.value,
            unit: spec.unit,
            quality: spec.quality,
            schema_version: 1,
        },
    })
}

pub struct TelemetryProducer {
    sender: mpsc::Sender<TelemetryEnvelope>,
    worker: tokio::task::JoinHandle<()>,
}

impl TelemetryProducer {
    pub fn start(
        client: async_nats::Client,
        queue_capacity: usize,
        retry_policy: TelemetryRetryPolicy,
    ) -> Result<Self, TelemetryProducerError> {
        if queue_capacity == 0 {
            return Err(TelemetryProducerError::InvalidEnvelope(
                "queue_capacity must be positive",
            ));
        }

        let (sender, mut receiver) = mpsc::channel(queue_capacity);
        let worker = tokio::spawn(async move {
            while let Some(envelope) = receiver.recv().await {
                if let Err(error) = publish_with_retry(&client, &envelope, retry_policy).await {
                    tracing::error!(error = %error, event_id = %envelope.event_id, "telemetry publish exhausted retries");
                }
            }
        });

        Ok(Self { sender, worker })
    }

    pub async fn enqueue(&self, envelope: TelemetryEnvelope) -> Result<(), TelemetryProducerError> {
        self.sender
            .send(envelope)
            .await
            .map_err(|_| TelemetryProducerError::QueueClosed)
    }

    pub fn try_enqueue(&self, envelope: TelemetryEnvelope) -> Result<(), TelemetryProducerError> {
        self.sender
            .try_send(envelope)
            .map_err(|_| TelemetryProducerError::QueueFull)
    }

    pub fn stop(&self) {
        self.worker.abort();
    }

    pub fn is_running(&self) -> bool {
        !self.worker.is_finished()
    }
}

async fn publish_with_retry(
    client: &async_nats::Client,
    envelope: &TelemetryEnvelope,
    policy: TelemetryRetryPolicy,
) -> Result<(), TelemetryProducerError> {
    let subject = telemetry_subject(envelope.aggregate_id)?;
    let payload = serde_json::to_vec(envelope)
        .map_err(|error| TelemetryProducerError::Serialization(error.to_string()))?;

    for attempt in 1..=policy.max_attempts.max(1) {
        match client
            .publish(subject.clone(), Bytes::from(payload.clone()))
            .await
        {
            Ok(_) => return Ok(()),
            Err(error) => {
                if attempt == policy.max_attempts {
                    return Err(TelemetryProducerError::Publish {
                        attempts: attempt,
                        message: error.to_string(),
                    });
                }
                tokio::time::sleep(policy.delay_for_attempt(attempt)).await;
            }
        }
    }

    unreachable!("publish retry loop always returns")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_device_subject() {
        let device_id = Uuid::from_u128(42);
        assert_eq!(
            telemetry_subject(device_id).unwrap(),
            "iot.v1.device.00000000-0000-0000-0000-00000000002a.telemetry"
        );
    }

    #[test]
    fn formats_consistent_sample_and_envelope_sequence() {
        let device_id = Uuid::from_u128(42);
        let envelope = telemetry_envelope(
            device_id,
            TelemetrySampleSpec {
                sensor_id: Uuid::from_u128(43),
                sample_time: 1_700_000_000,
                sequence: 9,
                value: 21.5,
                unit: "C".to_string(),
                quality: TelemetryQuality::Good,
            },
            1_700_000_001,
        )
        .unwrap();

        assert_eq!(envelope.aggregate_id, device_id);
        assert_eq!(envelope.sequence, 9);
        assert_eq!(envelope.payload.sequence, 9);
        assert_eq!(envelope.payload.schema_version, envelope.schema_version);
    }

    #[test]
    fn rejects_invalid_measurement() {
        assert!(telemetry_envelope(
            Uuid::from_u128(42),
            TelemetrySampleSpec {
                sensor_id: Uuid::from_u128(43),
                sample_time: 0,
                sequence: 1,
                value: f64::NAN,
                unit: "C".to_string(),
                quality: TelemetryQuality::Good,
            },
            1,
        )
        .is_err());
    }

    #[test]
    fn retry_delay_is_bounded() {
        let policy = TelemetryRetryPolicy {
            max_attempts: 5,
            initial_delay: Duration::from_millis(100),
            max_delay: Duration::from_millis(250),
        };

        assert_eq!(policy.delay_for_attempt(1), Duration::from_millis(100));
        assert_eq!(policy.delay_for_attempt(3), Duration::from_millis(250));
    }
}
