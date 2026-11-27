use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use actix_web::{web, App, HttpServer};
use edge_server::application::StatusService;
use edge_server::domain::RoleIdentity;
use edge_server::infrastructure::{self, TelemetryRuntime};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://industrial:industrial-dev-only@127.0.0.1:5432/industrial_iot".to_string()
    });
    let nats_url =
        std::env::var("NATS_URL").unwrap_or_else(|_| "nats://127.0.0.1:4222".to_string());

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .map_err(|error| std::io::Error::other(format!("database connect failed: {error}")))?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|error| std::io::Error::other(format!("database migration failed: {error}")))?;
    infrastructure::seed_local_registry(&pool)
        .await
        .map_err(|error| std::io::Error::other(format!("registry seed failed: {error}")))?;

    let nats = async_nats::connect(&nats_url)
        .await
        .map_err(|error| std::io::Error::other(format!("NATS connect failed: {error}")))?;
    let consumer = Arc::new(
        edge_server::infrastructure::telemetry::TelemetryConsumer::start_persistent(
            nats,
            pool.clone(),
            infrastructure::FIXED_TENANT_ID,
            infrastructure::FIXED_EDGE_ID,
            "iot.v1.device.*.telemetry",
            100,
            10_000,
        )
        .map_err(|error| std::io::Error::other(format!("telemetry consumer failed: {error}")))?,
    );
    let ready = Arc::new(AtomicBool::new(true));
    let metrics = consumer.metrics_handle();
    let runtime = TelemetryRuntime {
        pool,
        consumer,
        ready,
        metrics,
    };

    let address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8081".to_string());
    HttpServer::new(move || {
        let status = StatusService::new(RoleIdentity::edge());
        App::new()
            .app_data(web::Data::new(status))
            .app_data(web::Data::new(runtime.clone()))
            .wrap(infrastructure::cors())
            .configure(infrastructure::configure)
    })
    .bind(address)?
    .run()
    .await
}
