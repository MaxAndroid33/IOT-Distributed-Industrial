use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use futures_util::StreamExt;
use shared_types::TelemetryEnvelope;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryValidationError {
    NilEventId,
    NilCorrelationId,
    NilAggregateId,
    NilDeviceId,
    NilSensorId,
    UnsupportedSchema,
    EmptySource,
    EmptyUnit,
    NonFiniteValue,
    SequenceMismatch,
    SchemaMismatch,
    DeviceMismatch,
}

impl Display for TelemetryValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for TelemetryValidationError {}

pub fn validate_telemetry_envelope(
    envelope: &TelemetryEnvelope,
) -> Result<(), TelemetryValidationError> {
    if envelope.event_id.is_nil() {
        return Err(TelemetryValidationError::NilEventId);
    }
    if envelope.correlation_id.is_nil() {
        return Err(TelemetryValidationError::NilCorrelationId);
    }
    if envelope.aggregate_id.is_nil() {
        return Err(TelemetryValidationError::NilAggregateId);
    }
    if envelope.source.trim().is_empty() {
        return Err(TelemetryValidationError::EmptySource);
    }
    if envelope.schema_version != 1 {
        return Err(TelemetryValidationError::UnsupportedSchema);
    }

    let sample = &envelope.payload;
    if sample.device_id.is_nil() {
        return Err(TelemetryValidationError::NilDeviceId);
    }
    if sample.sensor_id.is_nil() {
        return Err(TelemetryValidationError::NilSensorId);
    }
    if sample.unit.trim().is_empty() {
        return Err(TelemetryValidationError::EmptyUnit);
    }
    if !sample.value.is_finite() {
        return Err(TelemetryValidationError::NonFiniteValue);
    }
    if sample.sequence != envelope.sequence {
        return Err(TelemetryValidationError::SequenceMismatch);
    }
    if sample.schema_version != envelope.schema_version {
        return Err(TelemetryValidationError::SchemaMismatch);
    }
    if sample.device_id != envelope.aggregate_id {
        return Err(TelemetryValidationError::DeviceMismatch);
    }

    Ok(())
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryIngestionSnapshot {
    pub received: u64,
    pub accepted: u64,
    pub duplicate: u64,
    pub rejected: u64,
    pub batches: u64,
}

#[derive(Debug, Default)]
pub struct TelemetryIngestionMetrics {
    received: AtomicU64,
    accepted: AtomicU64,
    duplicate: AtomicU64,
    rejected: AtomicU64,
    batches: AtomicU64,
}

impl TelemetryIngestionMetrics {
    pub fn snapshot(&self) -> TelemetryIngestionSnapshot {
        TelemetryIngestionSnapshot {
            received: self.received.load(Ordering::Relaxed),
            accepted: self.accepted.load(Ordering::Relaxed),
            duplicate: self.duplicate.load(Ordering::Relaxed),
            rejected: self.rejected.load(Ordering::Relaxed),
            batches: self.batches.load(Ordering::Relaxed),
        }
    }

    fn received(&self) {
        self.received.fetch_add(1, Ordering::Relaxed);
    }

    fn accepted(&self) {
        self.accepted.fetch_add(1, Ordering::Relaxed);
    }

    fn duplicate(&self) {
        self.duplicate.fetch_add(1, Ordering::Relaxed);
    }

    fn rejected(&self) {
        self.rejected.fetch_add(1, Ordering::Relaxed);
    }

    fn batch(&self) {
        self.batches.fetch_add(1, Ordering::Relaxed);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryAcceptResult {
    Accepted,
    Duplicate,
    Rejected(TelemetryValidationError),
}

pub struct TelemetryBatcher {
    batch_capacity: usize,
    dedup_capacity: usize,
    pending: Vec<TelemetryEnvelope>,
    seen_event_ids: HashSet<Uuid>,
    seen_event_order: VecDeque<Uuid>,
    highest_sequence: HashMap<Uuid, u64>,
    metrics: Arc<TelemetryIngestionMetrics>,
}

impl TelemetryBatcher {
    pub fn new(
        batch_capacity: usize,
        dedup_capacity: usize,
        metrics: Arc<TelemetryIngestionMetrics>,
    ) -> Result<Self, &'static str> {
        if batch_capacity == 0 {
            return Err("batch_capacity must be positive");
        }
        if dedup_capacity == 0 {
            return Err("dedup_capacity must be positive");
        }
        Ok(Self {
            batch_capacity,
            dedup_capacity,
            pending: Vec::with_capacity(batch_capacity),
            seen_event_ids: HashSet::with_capacity(dedup_capacity),
            seen_event_order: VecDeque::with_capacity(dedup_capacity),
            highest_sequence: HashMap::new(),
            metrics,
        })
    }

    pub fn accept(&mut self, envelope: TelemetryEnvelope) -> TelemetryAcceptResult {
        self.metrics.received();

        if let Err(error) = validate_telemetry_envelope(&envelope) {
            self.metrics.rejected();
            return TelemetryAcceptResult::Rejected(error);
        }

        if self.seen_event_ids.contains(&envelope.event_id)
            || self
                .highest_sequence
                .get(&envelope.aggregate_id)
                .is_some_and(|highest| envelope.sequence <= *highest)
        {
            self.metrics.duplicate();
            return TelemetryAcceptResult::Duplicate;
        }

        self.remember_event_id(envelope.event_id);
        self.highest_sequence
            .insert(envelope.aggregate_id, envelope.sequence);
        self.pending.push(envelope);
        self.metrics.accepted();

        if self.pending.len() >= self.batch_capacity {
            return TelemetryAcceptResult::Accepted;
        }
        TelemetryAcceptResult::Accepted
    }

    fn remember_event_id(&mut self, event_id: Uuid) {
        self.seen_event_ids.insert(event_id);
        self.seen_event_order.push_back(event_id);
        if self.seen_event_order.len() > self.dedup_capacity {
            if let Some(evicted) = self.seen_event_order.pop_front() {
                self.seen_event_ids.remove(&evicted);
            }
        }
    }

    pub fn take_batch(&mut self) -> Option<Vec<TelemetryEnvelope>> {
        if self.pending.is_empty() {
            return None;
        }

        self.pending.sort_by(|left, right| {
            left.aggregate_id
                .cmp(&right.aggregate_id)
                .then(left.sequence.cmp(&right.sequence))
        });
        let batch = std::mem::replace(&mut self.pending, Vec::with_capacity(self.batch_capacity));
        self.metrics.batch();
        Some(batch)
    }

    pub fn requeue_batch(&mut self, batch: Vec<TelemetryEnvelope>) {
        let mut retry = batch;
        retry.extend(std::mem::take(&mut self.pending));
        retry.truncate(self.batch_capacity);
        self.pending = retry;
    }

    pub fn should_flush(&self) -> bool {
        self.pending.len() >= self.batch_capacity
    }

    pub fn metrics(&self) -> Arc<TelemetryIngestionMetrics> {
        Arc::clone(&self.metrics)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedTelemetryBatch {
    pub inserted: u64,
    pub duplicate: u64,
}

pub async fn persist_telemetry_batch(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    edge_id: Uuid,
    batch: &[TelemetryEnvelope],
) -> Result<PersistedTelemetryBatch, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let mut inserted = 0_u64;

    for envelope in batch {
        if envelope.sequence > i64::MAX as u64 {
            continue;
        }

        let sampled_at_ms = envelope.payload.sample_time;
        let result = sqlx::query(
            r#"
            INSERT INTO edge_telemetry_samples (
                tenant_id, edge_id, device_id, sensor_id, event_id, sequence,
                sampled_at, ingested_at, value, unit, quality, schema_version
            )
            VALUES ($1, $2, $3, $4, $5, $6,
                    to_timestamp($7::double precision / 1000.0), NOW(), $8, $9, $10, $11)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(tenant_id)
        .bind(edge_id)
        .bind(envelope.payload.device_id)
        .bind(envelope.payload.sensor_id)
        .bind(envelope.event_id)
        .bind(envelope.sequence as i64)
        .bind(sampled_at_ms)
        .bind(envelope.payload.value)
        .bind(&envelope.payload.unit)
        .bind(format!("{:?}", envelope.payload.quality).to_lowercase())
        .bind(envelope.payload.schema_version as i32)
        .execute(&mut *transaction)
        .await?;

        if result.rows_affected() == 0 {
            continue;
        }
        inserted += 1;

        sqlx::query(
            r#"
            INSERT INTO edge_latest_sensor_state (
                tenant_id, edge_id, device_id, sensor_id, event_id, sequence,
                sampled_at, ingested_at, value, unit, quality, schema_version
            )
            VALUES ($1, $2, $3, $4, $5, $6,
                    to_timestamp($7::double precision / 1000.0), NOW(), $8, $9, $10, $11)
            ON CONFLICT (tenant_id, edge_id, device_id, sensor_id)
            DO UPDATE SET
                event_id = EXCLUDED.event_id,
                sequence = EXCLUDED.sequence,
                sampled_at = EXCLUDED.sampled_at,
                ingested_at = EXCLUDED.ingested_at,
                value = EXCLUDED.value,
                unit = EXCLUDED.unit,
                quality = EXCLUDED.quality,
                schema_version = EXCLUDED.schema_version
            WHERE EXCLUDED.sequence >= edge_latest_sensor_state.sequence
               OR (EXCLUDED.sequence = edge_latest_sensor_state.sequence
                   AND EXCLUDED.sampled_at >= edge_latest_sensor_state.sampled_at)
            "#,
        )
        .bind(tenant_id)
        .bind(edge_id)
        .bind(envelope.payload.device_id)
        .bind(envelope.payload.sensor_id)
        .bind(envelope.event_id)
        .bind(envelope.sequence as i64)
        .bind(sampled_at_ms)
        .bind(envelope.payload.value)
        .bind(&envelope.payload.unit)
        .bind(format!("{:?}", envelope.payload.quality).to_lowercase())
        .bind(envelope.payload.schema_version as i32)
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;
    Ok(PersistedTelemetryBatch {
        inserted,
        duplicate: batch.len().saturating_sub(inserted as usize) as u64,
    })
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]
pub struct TelemetryRangeRow {
    pub tenant_id: Uuid,
    pub edge_id: Uuid,
    pub device_id: Uuid,
    pub sensor_id: Uuid,
    pub event_id: Uuid,
    pub sequence: i64,
    pub sampled_at_ms: i64,
    pub value: f64,
    pub unit: String,
    pub quality: String,
    pub schema_version: i32,
}

pub struct TelemetryConsumer {
    worker: tokio::task::JoinHandle<()>,
    metrics: Arc<TelemetryIngestionMetrics>,
}

impl TelemetryConsumer {
    pub fn start(
        client: async_nats::Client,
        subject: impl Into<String>,
        batch_capacity: usize,
        dedup_capacity: usize,
    ) -> Result<Self, &'static str> {
        let metrics = Arc::new(TelemetryIngestionMetrics::default());
        let mut batcher =
            TelemetryBatcher::new(batch_capacity, dedup_capacity, Arc::clone(&metrics))?;
        let subject = subject.into();

        let worker = tokio::spawn(async move {
            let mut subscription = match client.subscribe(subject).await {
                Ok(subscription) => subscription,
                Err(error) => {
                    tracing::error!(error = %error, "telemetry subscription failed");
                    return;
                }
            };

            let mut flush_interval = tokio::time::interval(std::time::Duration::from_millis(100));
            loop {
                tokio::select! {
                    message = subscription.next() => {
                        let Some(message) = message else {
                            break;
                        };
                        match serde_json::from_slice::<TelemetryEnvelope>(&message.payload) {
                            Ok(envelope) => {
                                let _ = batcher.accept(envelope);
                                if batcher.should_flush() {
                                    let _ = batcher.take_batch();
                                }
                            }
                            Err(error) => {
                                batcher.metrics().rejected();
                                tracing::warn!(error = %error, "poison telemetry envelope rejected");
                            }
                        }
                    }
                    _ = flush_interval.tick() => {
                        let _ = batcher.take_batch();
                    }
                }
            }
        });

        Ok(Self { worker, metrics })
    }

    pub fn start_persistent(
        client: async_nats::Client,
        pool: sqlx::PgPool,
        tenant_id: Uuid,
        edge_id: Uuid,
        subject: impl Into<String>,
        batch_capacity: usize,
        dedup_capacity: usize,
    ) -> Result<Self, &'static str> {
        let metrics = Arc::new(TelemetryIngestionMetrics::default());
        let mut batcher =
            TelemetryBatcher::new(batch_capacity, dedup_capacity, Arc::clone(&metrics))?;
        let subject = subject.into();

        let worker = tokio::spawn(async move {
            let mut subscription = match client.subscribe(subject).await {
                Ok(subscription) => subscription,
                Err(error) => {
                    tracing::error!(error = %error, "telemetry subscription failed");
                    return;
                }
            };

            let mut flush_interval = tokio::time::interval(std::time::Duration::from_millis(100));
            loop {
                tokio::select! {
                    message = subscription.next() => {
                        let Some(message) = message else { break; };
                        match serde_json::from_slice::<TelemetryEnvelope>(&message.payload) {
                            Ok(envelope) => {
                                let _ = batcher.accept(envelope);
                                if batcher.should_flush() {
                                    if let Some(batch) = batcher.take_batch() {
                                        match persist_telemetry_batch(&pool, tenant_id, edge_id, &batch).await {
                                            Ok(result) => tracing::debug!(inserted = result.inserted, duplicate = result.duplicate, "persisted telemetry batch"),
                                            Err(error) => {
                                                tracing::error!(error = %error, "telemetry batch persistence failed; requeueing batch");
                                                batcher.requeue_batch(batch);
                                            }
                                        }
                                    }
                                }
                            }
                            Err(error) => {
                                batcher.metrics().rejected();
                                tracing::warn!(error = %error, "poison telemetry envelope rejected");
                            }
                        }
                    }
                    _ = flush_interval.tick() => {
                        if let Some(batch) = batcher.take_batch() {
                            match persist_telemetry_batch(&pool, tenant_id, edge_id, &batch).await {
                                Ok(result) => tracing::debug!(inserted = result.inserted, duplicate = result.duplicate, "persisted telemetry batch"),
                                Err(error) => {
                                    tracing::error!(error = %error, "telemetry batch persistence failed; requeueing batch");
                                    batcher.requeue_batch(batch);
                                }
                            }
                        }
                    }
                }
            }
        });

        Ok(Self { worker, metrics })
    }

    pub fn stop(&self) {
        self.worker.abort();
    }

    pub fn is_running(&self) -> bool {
        !self.worker.is_finished()
    }

    pub fn metrics(&self) -> TelemetryIngestionSnapshot {
        self.metrics.snapshot()
    }

    pub fn metrics_handle(&self) -> Arc<TelemetryIngestionMetrics> {
        Arc::clone(&self.metrics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::{TelemetryQuality, TelemetrySample};

    fn envelope(event_id: Uuid, device_id: Uuid, sequence: u64) -> TelemetryEnvelope {
        TelemetryEnvelope {
            event_id,
            schema_version: 1,
            source: "device-1".to_string(),
            aggregate_id: device_id,
            sequence,
            occurred_at: 1_700_000_000_000,
            correlation_id: Uuid::from_u128(99),
            payload: TelemetrySample {
                device_id,
                sensor_id: Uuid::from_u128(100),
                sample_time: 1_699_999_999_000,
                sequence,
                value: 42.5,
                unit: "C".to_string(),
                quality: TelemetryQuality::Good,
                schema_version: 1,
            },
        }
    }

    #[test]
    fn validates_envelope_consistency() {
        let valid = envelope(Uuid::from_u128(1), Uuid::from_u128(2), 3);
        assert_eq!(validate_telemetry_envelope(&valid), Ok(()));

        let mut mismatch = valid;
        mismatch.payload.sequence = 4;
        assert_eq!(
            validate_telemetry_envelope(&mismatch),
            Err(TelemetryValidationError::SequenceMismatch)
        );
    }

    #[test]
    fn deduplicates_event_id_and_sequence() {
        let metrics = Arc::new(TelemetryIngestionMetrics::default());
        let mut batcher = TelemetryBatcher::new(10, 100, metrics).unwrap();
        let first = envelope(Uuid::from_u128(1), Uuid::from_u128(2), 1);

        assert_eq!(
            batcher.accept(first.clone()),
            TelemetryAcceptResult::Accepted
        );
        assert_eq!(batcher.accept(first), TelemetryAcceptResult::Duplicate);

        let replayed_sequence = envelope(Uuid::from_u128(3), Uuid::from_u128(2), 1);
        assert_eq!(
            batcher.accept(replayed_sequence),
            TelemetryAcceptResult::Duplicate
        );
    }

    #[test]
    fn batches_in_sequence_order() {
        let metrics = Arc::new(TelemetryIngestionMetrics::default());
        let mut batcher = TelemetryBatcher::new(10, 100, metrics).unwrap();
        let device_id = Uuid::from_u128(2);

        assert_eq!(
            batcher.accept(envelope(Uuid::from_u128(10), device_id, 5)),
            TelemetryAcceptResult::Accepted
        );
        assert_eq!(
            batcher.accept(envelope(Uuid::from_u128(11), device_id, 3)),
            TelemetryAcceptResult::Duplicate
        );
        assert_eq!(
            batcher.accept(envelope(Uuid::from_u128(12), device_id, 7)),
            TelemetryAcceptResult::Accepted
        );

        let batch = batcher.take_batch().unwrap();
        assert_eq!(
            batch.iter().map(|item| item.sequence).collect::<Vec<_>>(),
            vec![5, 7]
        );
    }
}
