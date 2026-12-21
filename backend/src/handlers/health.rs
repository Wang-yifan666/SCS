use axum::Json;
use axum::extract::State;
use serde::Serialize;

use crate::db;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ReadinessResponse {
    pub status: &'static str,
    pub database: &'static str,
}

/// Liveness probe: the process is running. This does not touch the database.
pub(crate) async fn health_check() -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::success(HealthResponse {
        status: "ok",
        service: "scs-backend",
        version: env!("CARGO_PKG_VERSION"),
    }))
}

/// Readiness probe: verify that the database can answer `SELECT 1`.
pub(crate) async fn readiness_check(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ReadinessResponse>>, AppError> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|error| {
            tracing::warn!(
                error_kind = db::error_kind(&error),
                "database readiness check failed"
            );
            AppError::DatabaseUnavailable
        })?;

    Ok(Json(ApiResponse::success(ReadinessResponse {
        status: "ready",
        database: "ok",
    })))
}
