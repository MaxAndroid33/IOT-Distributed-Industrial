use actix_web::{test, web, App};
use device_server::application::StatusService;
use device_server::domain::RoleIdentity;
use device_server::infrastructure;
use shared_types::{HealthResponse, ReadyResponse, ServerRole};

macro_rules! test_app {
    () => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(StatusService::new(RoleIdentity::device())))
                .wrap(infrastructure::cors())
                .configure(infrastructure::configure),
        )
        .await
    };
}

#[actix_web::test]
async fn health_reports_device_role() {
    let app = test_app!();
    let response =
        test::call_service(&app, test::TestRequest::get().uri("/health").to_request()).await;
    assert!(response.status().is_success());
    let bytes = test::read_body(response).await;
    let body: HealthResponse = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body.role, ServerRole::Device);
    assert_eq!(body.status, "ok");
}

#[actix_web::test]
async fn ready_reports_device_role_ready() {
    let app = test_app!();
    let response =
        test::call_service(&app, test::TestRequest::get().uri("/ready").to_request()).await;
    assert!(response.status().is_success());
    let bytes = test::read_body(response).await;
    let body: ReadyResponse = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body.role, ServerRole::Device);
    assert!(body.ready);
}

#[actix_web::test]
async fn allowed_origin_receives_cors_header() {
    let app = test_app!();
    let response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/health")
            .insert_header(("Origin", "http://localhost:3000"))
            .to_request(),
    )
    .await;
    assert!(response.status().is_success());
    assert_eq!(
        response
            .headers()
            .get("access-control-allow-origin")
            .unwrap(),
        "http://localhost:3000"
    );
}

#[actix_web::test]
async fn disallowed_origin_is_rejected() {
    let app = test_app!();
    let response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/health")
            .insert_header(("Origin", "https://evil.example"))
            .to_request(),
    )
    .await;
    assert!(response.status().is_success());
    assert!(response
        .headers()
        .get("access-control-allow-origin")
        .is_none());
}
