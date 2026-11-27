use actix_web::{web, App, HttpServer};
use device_server::application::StatusService;
use device_server::domain::RoleIdentity;
use device_server::infrastructure;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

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
