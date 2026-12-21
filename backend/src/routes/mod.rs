use axum::Router;
use axum::middleware::from_fn;
use axum::routing::get;

use crate::API_PREFIX;
use crate::handlers;
use crate::middleware::logging::log_requests;
use crate::state::AppState;

pub(crate) fn router(state: AppState) -> Router {
    let health_path = format!("{API_PREFIX}/health");
    let ready_path = format!("{API_PREFIX}/ready");

    Router::new()
        .route(&health_path, get(handlers::health::health_check))
        .route(&ready_path, get(handlers::health::readiness_check))
        .layer(from_fn(log_requests))
        .with_state(state)
}
