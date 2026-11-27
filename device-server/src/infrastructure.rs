use actix_cors::Cors;
use actix_web::{get, web, HttpResponse, Responder};

pub mod telemetry;

use crate::application::StatusService;

#[get("/health")]
async fn health(service: web::Data<StatusService>) -> impl Responder {
    HttpResponse::Ok().json(service.health())
}

#[get("/ready")]
async fn ready(service: web::Data<StatusService>) -> impl Responder {
    HttpResponse::Ok().json(service.ready())
}

pub fn cors() -> Cors {
    Cors::default()
        .allowed_origin("http://localhost:3000")
        .allowed_origin("http://127.0.0.1:3000")
        .allowed_methods(["GET"])
        .max_age(3600)
}

pub fn configure(config: &mut web::ServiceConfig) {
    config.service(health).service(ready);
}
