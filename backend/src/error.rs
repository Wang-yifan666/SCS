use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::response::ApiResponse;

/// Application-level errors that are serialized with the unified API envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError
{
	DatabaseUnavailable,
	InvalidInput,
	DuplicateUid,
	Unauthorized,
	InvalidCredentials,
	Forbidden,
	Pending,
	Rejected,
	Disabled,
	NotFound,
	AlreadyReviewed,
	StudentIncomplete,
	AuditUnavailable,
	Busy,
	Internal,
}

impl AppError
{
	pub fn status(&self) -> StatusCode
	{
		self.details().0
	}

	pub fn code(&self) -> &'static str
	{
		self.details().1
	}

	pub fn message(&self) -> &'static str
	{
		self.details().2
	}

	fn details(&self) -> (StatusCode, &'static str, &'static str)
	{
		use StatusCode as S;
		match self
		{
			Self::DatabaseUnavailable => (
				S::SERVICE_UNAVAILABLE,
				"DATABASE_UNAVAILABLE",
				"数据库暂时不可用",
			),
			Self::InvalidInput => (S::BAD_REQUEST, "INVALID_INPUT", "请求参数不符合要求"),
			Self::DuplicateUid => (S::CONFLICT, "UID_EXISTS", "人员编号已注册"),
			Self::Unauthorized => (S::UNAUTHORIZED, "UNAUTHORIZED", "请重新登录"),
			Self::InvalidCredentials => (S::UNAUTHORIZED, "INVALID_CREDENTIALS", "账号或密码错误"),
			Self::Forbidden => (S::FORBIDDEN, "FORBIDDEN", "没有操作权限"),
			Self::Pending => (S::FORBIDDEN, "ACCOUNT_PENDING", "账号待审核"),
			Self::Rejected => (S::FORBIDDEN, "ACCOUNT_REJECTED", "申请已被驳回"),
			Self::Disabled => (S::FORBIDDEN, "ACCOUNT_DISABLED", "账号已停用"),
			Self::NotFound => (S::NOT_FOUND, "REGISTRATION_NOT_FOUND", "申请不存在"),
			Self::AlreadyReviewed => (S::CONFLICT, "ALREADY_REVIEWED", "账号不在待审核状态"),
			Self::StudentIncomplete => (
				S::CONFLICT,
				"STUDENT_INCOMPLETE",
				"学生学籍或行政班尚未确认",
			),
			Self::AuditUnavailable => (
				S::SERVICE_UNAVAILABLE,
				"AUDIT_UNAVAILABLE",
				"审核功能尚未接入数据库",
			),
			Self::Busy => (
				S::TOO_MANY_REQUESTS,
				"AUTH_BUSY",
				"认证请求繁忙，请稍后重试",
			),
			Self::Internal => (S::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", "服务内部错误"),
		}
	}
}

impl From<sqlx::Error> for AppError
{
	fn from(error: sqlx::Error) -> Self
	{
		tracing::warn!(
			error_kind = crate::db::error_kind(&error),
			"database operation failed"
		);
		Self::DatabaseUnavailable
	}
}

impl IntoResponse for AppError
{
	fn into_response(self) -> Response
	{
		let status = self.status();
		let body = ApiResponse::<()>::error(self.code(), self.message());

		(status, Json(body)).into_response()
	}
}

#[cfg(test)]
mod tests
{
	use axum::body::to_bytes;
	use serde_json::json;

	use super::*;

	#[tokio::test]
	async fn database_unavailable_returns_503_with_error_envelope()
	{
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
