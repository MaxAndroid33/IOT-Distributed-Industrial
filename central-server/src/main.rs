use actix_cors::Cors;
use actix_web::{get, App, HttpResponse, HttpServer, Responder};

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "role": "central",
        "status": "ok"
    }))
}

#[get("/ready")]
async fn ready() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "role": "central",
        "ready": true
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    HttpServer::new(|| {
        let cors = Cors::default()
            .allowed_origin("http://localhost:3000")
            .allowed_origin("http://127.0.0.1:3000")
            .allowed_methods(["GET"])
            .max_age(3600);
        App::new().wrap(cors).service(health).service(ready)
    })
    .bind(address)?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use serde_json::Value;

    #[actix_web::test]
    async fn health_endpoint_reports_central_role() {
        let app = test::init_service(App::new().service(health)).await;
        let request = test::TestRequest::get().uri("/health").to_request();
        let response = test::call_service(&app, request).await;

        assert!(response.status().is_success());
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["role"], "central");
        assert_eq!(body["status"], "ok");
    }

    #[actix_web::test]
    async fn ready_endpoint_reports_central_role_ready() {
        let app = test::init_service(App::new().service(ready)).await;
        let request = test::TestRequest::get().uri("/ready").to_request();
        let response = test::call_service(&app, request).await;

        assert!(response.status().is_success());
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["role"], "central");
        assert_eq!(body["ready"], true);
    }
}
