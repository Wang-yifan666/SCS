use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "scs-backend",
        version: env!("CARGO_PKG_VERSION"),
    })
}

pub fn app() -> Router {
    Router::new().route("/api/v1/health", get(health_check))
}
