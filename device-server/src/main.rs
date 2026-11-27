use actix_web::{web, App, HttpServer};
use device_server::application::StatusService;
use device_server::domain::RoleIdentity;
use device_server::infrastructure;
use device_server::infrastructure::telemetry::{TelemetryProducer, TelemetryRetryPolicy};
use shared_types::TelemetryQuality;
use uuid::Uuid;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let telemetry_enabled = std::env::var("TELEMETRY_ENABLED")
        .ok()
        .is_some_and(|value| value.eq_ignore_ascii_case("true") || value == "1");
    if telemetry_enabled {
        let nats_url =
            std::env::var("NATS_URL").unwrap_or_else(|_| "nats://127.0.0.1:4222".to_string());
        let nats = async_nats::connect(&nats_url)
            .await
            .map_err(|error| std::io::Error::other(format!("NATS connect failed: {error}")))?;
        let producer = TelemetryProducer::start(nats, 100, TelemetryRetryPolicy::default())
            .map_err(|error| {
                std::io::Error::other(format!("telemetry producer failed: {error}"))
            })?;

        tokio::spawn(async move {
            let device_id = Uuid::parse_str("44444444-4444-4444-4444-444444444444").unwrap();
            let sensor_id = Uuid::parse_str("55555555-5555-5555-5555-555555555555").unwrap();
            let mut sequence = 1_u64;
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
            loop {
                interval.tick().await;
                let sample_time = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;
                match device_server::infrastructure::telemetry::telemetry_envelope(
                    device_id,
                    device_server::infrastructure::telemetry::TelemetrySampleSpec {
                        sensor_id,
                        sample_time,
                        sequence,
                        value: 20.0 + (sequence % 20) as f64 / 10.0,
                        unit: "C".to_string(),
                        quality: TelemetryQuality::Good,
                    },
                    sample_time,
                ) {
                    Ok(envelope) => {
                        if let Err(error) = producer.enqueue(envelope).await {
                            tracing::error!(error = %error, "telemetry enqueue failed");
                        }
                        sequence = sequence.saturating_add(1);
                    }
                    Err(error) => {
                        tracing::error!(error = %error, "telemetry envelope generation failed")
                    }
                }
            }
        });
    }

    let address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8082".to_string());
    HttpServer::new(|| {
        let status = StatusService::new(RoleIdentity::device());
        App::new()
            .app_data(web::Data::new(status))
            .wrap(infrastructure::cors())
            .configure(infrastructure::configure)
    })
    .bind(address)?
    .run()
    .await
}
