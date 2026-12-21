use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::response::ApiResponse;

/// Application-level errors that are serialized with the unified API envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    DatabaseUnavailable,
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        match self {
            Self::DatabaseUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::DatabaseUnavailable => "DATABASE_UNAVAILABLE",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::DatabaseUnavailable => "数据库暂时不可用",
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let body = ApiResponse::<()>::error(self.code(), self.message());

        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::json;

    use super::*;

    #[tokio::test]
    async fn database_unavailable_returns_503_with_error_envelope() {
        let response = AppError::DatabaseUnavailable.into_response();

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);

        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();

        assert_eq!(
            body,
            json!({
                "code": "DATABASE_UNAVAILABLE",
                "message": "数据库暂时不可用",
                "data": null
            })
        );
    }
}
