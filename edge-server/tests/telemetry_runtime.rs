use std::sync::Arc;

use actix_web::{test, web, App};
use edge_server::application::StatusService;
use edge_server::domain::RoleIdentity;
use edge_server::infrastructure::{
    seed_local_registry, telemetry, TelemetryRuntime, FIXED_DEVICE_ID, FIXED_EDGE_ID,
    FIXED_TENANT_ID,
};
use shared_types::{TelemetryEnvelope, TelemetryQuality, TelemetrySample};
use uuid::Uuid;

fn telemetry_envelope(sequence: u64) -> TelemetryEnvelope {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    TelemetryEnvelope {
        event_id: Uuid::new_v4(),
        schema_version: 1,
        source: format!("device:{FIXED_DEVICE_ID}"),
        aggregate_id: FIXED_DEVICE_ID,
        sequence,
        occurred_at: now,
        correlation_id: Uuid::new_v4(),
        payload: TelemetrySample {
            device_id: FIXED_DEVICE_ID,
            sensor_id: Uuid::parse_str("55555555-5555-5555-5555-555555555555").unwrap(),
            sample_time: now,
            sequence,
            value: 21.5,
            unit: "C".to_string(),
            quality: TelemetryQuality::Good,
            schema_version: 1,
        },
    }
}

#[actix_web::test]
async fn consumer_batch_persists_idempotently_and_range_query_returns_rows() {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        return;
    };

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(3)
        .connect(&database_url)
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    seed_local_registry(&pool).await.unwrap();

    let envelope = telemetry_envelope(9001);
    let first = telemetry::persist_telemetry_batch(
        &pool,
        FIXED_TENANT_ID,
        FIXED_EDGE_ID,
        std::slice::from_ref(&envelope),
    )
    .await
    .unwrap();
    assert_eq!(first.inserted, 1);

    let duplicate = telemetry::persist_telemetry_batch(
        &pool,
        FIXED_TENANT_ID,
        FIXED_EDGE_ID,
        std::slice::from_ref(&envelope),
    )
    .await
    .unwrap();
    assert_eq!(duplicate.inserted, 0);

    let nats_url =
        std::env::var("NATS_URL").unwrap_or_else(|_| "nats://127.0.0.1:4222".to_string());
    let nats = async_nats::connect(nats_url).await.unwrap();
    let consumer = Arc::new(
        telemetry::TelemetryConsumer::start_persistent(
            nats,
            pool.clone(),
            FIXED_TENANT_ID,
            FIXED_EDGE_ID,
            "iot.v1.device.*.telemetry",
            10,
            100,
        )
        .unwrap(),
    );
    let metrics = consumer.metrics_handle();
    let runtime = TelemetryRuntime {
        pool: pool.clone(),
        consumer,
        ready: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        metrics,
    };

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(StatusService::new(RoleIdentity::edge())))
            .app_data(web::Data::new(runtime))
            .configure(edge_server::infrastructure::configure),
    )
    .await;

    let uri = format!(
        "/telemetry?tenant_id={FIXED_TENANT_ID}&device_id={FIXED_DEVICE_ID}&sensor_id={}&limit=100",
        Uuid::parse_str("55555555-5555-5555-5555-555555555555").unwrap()
    );
    let response = test::call_service(&app, test::TestRequest::get().uri(&uri).to_request()).await;
    assert!(response.status().is_success());
    let body: Vec<telemetry::TelemetryRangeRow> = test::read_body_json(response).await;
    assert!(body.iter().any(|row| row.event_id == envelope.event_id));
}
