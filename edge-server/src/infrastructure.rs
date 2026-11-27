use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{get, web, HttpResponse, Responder};
use serde::Deserialize;
use uuid::Uuid;

pub mod telemetry;

use crate::application::StatusService;
use telemetry::{TelemetryConsumer, TelemetryIngestionMetrics};

pub const FIXED_TENANT_ID: Uuid = Uuid::from_u128(0x11111111_1111_1111_1111_111111111111);
pub const FIXED_EDGE_ID: Uuid = Uuid::from_u128(0x22222222_2222_2222_2222_222222222222);
pub const FIXED_SITE_ID: Uuid = Uuid::from_u128(0x33333333_3333_3333_3333_333333333333);
pub const FIXED_DEVICE_ID: Uuid = Uuid::from_u128(0x44444444_4444_4444_4444_444444444444);

#[derive(Clone)]
pub struct TelemetryRuntime {
    pub pool: sqlx::PgPool,
    pub consumer: Arc<TelemetryConsumer>,
    pub ready: Arc<AtomicBool>,
    pub metrics: Arc<TelemetryIngestionMetrics>,
}

#[derive(Debug, Deserialize)]
pub struct TelemetryRangeQuery {
    pub tenant_id: Uuid,
    pub device_id: Uuid,
    pub sensor_id: Option<Uuid>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn seed_local_registry(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO edge_projected_tenants (id, stable_key, display_name) VALUES ($1, 'tenant-local', 'Local Tenant') ON CONFLICT (id) DO NOTHING")
        .bind(FIXED_TENANT_ID).execute(pool).await?;
    sqlx::query("INSERT INTO edge_identity (tenant_id, edge_id, stable_key, display_name) VALUES ($1, $2, 'edge-local', 'Local Edge') ON CONFLICT (tenant_id, edge_id) DO NOTHING")
        .bind(FIXED_TENANT_ID).bind(FIXED_EDGE_ID).execute(pool).await?;
    sqlx::query("INSERT INTO edge_projected_sites (id, tenant_id, stable_key, display_name) VALUES ($1, $2, 'site-local', 'Local Site') ON CONFLICT (id) DO NOTHING")
        .bind(FIXED_SITE_ID).bind(FIXED_TENANT_ID).execute(pool).await?;
    sqlx::query("INSERT INTO edge_projected_devices (id, tenant_id, site_id, owning_edge_id, stable_key, display_name) VALUES ($1, $2, $3, $4, 'device-local', 'Local Device') ON CONFLICT (tenant_id, id) DO NOTHING")
        .bind(FIXED_DEVICE_ID).bind(FIXED_TENANT_ID).bind(FIXED_SITE_ID).bind(FIXED_EDGE_ID).execute(pool).await?;
    Ok(())
}

#[get("/health")]
async fn health(service: web::Data<StatusService>) -> impl Responder {
    HttpResponse::Ok().json(service.health())
}

#[get("/ready")]
async fn ready(
    service: web::Data<StatusService>,
    runtime: Option<web::Data<TelemetryRuntime>>,
) -> impl Responder {
    let mut response = service.ready();
    if let Some(runtime) = runtime {
        response.ready = runtime.ready.load(Ordering::SeqCst) && runtime.consumer.is_running();
    }
    HttpResponse::Ok().json(response)
}

#[get("/metrics")]
async fn metrics(runtime: web::Data<TelemetryRuntime>) -> impl Responder {
    let snapshot = runtime.metrics.snapshot();
    let body = format!(
        "# HELP telemetry_received_total Telemetry envelopes received.\n# TYPE telemetry_received_total counter\ntelemetry_received_total {}\n# HELP telemetry_accepted_total Telemetry envelopes accepted.\n# TYPE telemetry_accepted_total counter\ntelemetry_accepted_total {}\n# HELP telemetry_duplicate_total Duplicate telemetry envelopes.\n# TYPE telemetry_duplicate_total counter\ntelemetry_duplicate_total {}\n# HELP telemetry_rejected_total Invalid telemetry envelopes.\n# TYPE telemetry_rejected_total counter\ntelemetry_rejected_total {}\n# HELP telemetry_batches_total Telemetry batches flushed.\n# TYPE telemetry_batches_total counter\ntelemetry_batches_total {}\n",
        snapshot.received,
        snapshot.accepted,
        snapshot.duplicate,
        snapshot.rejected,
        snapshot.batches,
    );
    HttpResponse::Ok()
        .insert_header(("Content-Type", "text/plain; version=0.0.4"))
        .body(body)
}

#[get("/telemetry")]
async fn telemetry_range(
    runtime: web::Data<TelemetryRuntime>,
    query: web::Query<TelemetryRangeQuery>,
) -> impl Responder {
    if query.tenant_id.is_nil() || query.device_id.is_nil() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({"error": "tenant_id and device_id must be valid UUIDs"}));
    }
    if let Some(sensor_id) = query.sensor_id {
        if sensor_id.is_nil() {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "sensor_id must be a valid UUID"}));
        }
    }
    let limit = match query.limit {
        Some(value) if value <= 0 => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "limit must be between 1 and 1000"}));
        }
        Some(value) if value > 1000 => {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "limit must be <= 1000"}));
        }
        Some(value) => value,
        None => 100,
    };
    if let (Some(from_ms), Some(to_ms)) = (query.from_ms, query.to_ms) {
        if from_ms > to_ms {
            return HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "from_ms must be <= to_ms"}));
        }
    }

    let from = query.from_ms.unwrap_or(0);
    let to = query.to_ms.unwrap_or(253402300799999);
    let rows = if let Some(sensor_id) = query.sensor_id {
        sqlx::query_as::<_, telemetry::TelemetryRangeRow>(
            r#"
            SELECT tenant_id, edge_id, device_id, sensor_id, event_id, sequence,
                   (EXTRACT(EPOCH FROM sampled_at) * 1000)::BIGINT AS sampled_at_ms,
                   value, unit, quality, schema_version
            FROM edge_telemetry_samples
            WHERE tenant_id = $1 AND edge_id = $2 AND device_id = $3 AND sensor_id = $4
              AND sampled_at >= to_timestamp($5::double precision / 1000.0)
              AND sampled_at <= to_timestamp($6::double precision / 1000.0)
            ORDER BY sampled_at DESC, sequence DESC LIMIT $7
            "#,
        )
        .bind(query.tenant_id)
        .bind(FIXED_EDGE_ID)
        .bind(query.device_id)
        .bind(sensor_id)
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(&runtime.pool)
        .await
    } else {
        sqlx::query_as::<_, telemetry::TelemetryRangeRow>(
            r#"
            SELECT tenant_id, edge_id, device_id, sensor_id, event_id, sequence,
                   (EXTRACT(EPOCH FROM sampled_at) * 1000)::BIGINT AS sampled_at_ms,
                   value, unit, quality, schema_version
            FROM edge_telemetry_samples
            WHERE tenant_id = $1 AND edge_id = $2 AND device_id = $3
              AND sampled_at >= to_timestamp($4::double precision / 1000.0)
              AND sampled_at <= to_timestamp($5::double precision / 1000.0)
            ORDER BY sampled_at DESC, sequence DESC LIMIT $6
            "#,
        )
        .bind(query.tenant_id)
        .bind(FIXED_EDGE_ID)
        .bind(query.device_id)
        .bind(from)
        .bind(to)
        .bind(limit)
        .fetch_all(&runtime.pool)
        .await
    };

    match rows {
        Ok(rows) => HttpResponse::Ok().json(rows),
        Err(error) => {
            tracing::error!(error = %error, "telemetry range query failed");
            HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": "telemetry query failed"}))
        }
    }
}

pub fn cors() -> Cors {
    Cors::default()
        .allowed_origin("http://localhost:3000")
        .allowed_origin("http://127.0.0.1:3000")
        .allowed_methods(["GET"])
        .max_age(3600)
}

pub fn configure(config: &mut web::ServiceConfig) {
    config
        .service(health)
        .service(ready)
        .service(metrics)
        .service(telemetry_range);
}
