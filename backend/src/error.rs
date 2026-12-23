use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::response::ApiResponse;

/// 应用层错误，会以统一的 API 响应封套进行序列化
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
	AccountNotFound,
	AccountNotActivatable,
	PasswordNotSet,
	CohortNotFound,
	NotFound,
	AlreadyReviewed,
	StudentIncomplete,
	RecordNotFound,
	ResourceConflict,
	OfferingCapacityInvalid,
	OfferingLocked,
	SlotInvalid,
	DuplicateCourse,
	CourseNotFound,
	CourseInUse,
	OfferingFull,
	EnrollmentDuplicate,
	PrerequisiteNotMet,
	EnrollmentUnavailable,
	DropNotAllowed,
	NotEnrolled,
	AlreadyEvaluated,
	GradeWindowClosed,
	GradeReasonRequired,
	GradeUpdateRejected,
	PasswordChangeRequired,
	InvalidCurrentPassword,
	PasswordUnchanged,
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
			Self::AccountNotFound => (S::NOT_FOUND, "ACCOUNT_NOT_FOUND", "账号不存在"),
			Self::AccountNotActivatable => (
				S::CONFLICT,
				"ACCOUNT_NOT_ACTIVATABLE",
				"账号当前不能首次设置密码",
			),
			Self::PasswordNotSet => (S::CONFLICT, "PASSWORD_NOT_SET", "账号尚未设置登录密码"),
			Self::CohortNotFound => (S::NOT_FOUND, "COHORT_NOT_FOUND", "行政班不存在"),
			Self::NotFound => (S::NOT_FOUND, "REGISTRATION_NOT_FOUND", "申请不存在"),
			Self::AlreadyReviewed => (S::CONFLICT, "ALREADY_REVIEWED", "账号不在待审核状态"),
			Self::StudentIncomplete => (
				S::CONFLICT,
				"STUDENT_INCOMPLETE",
				"学生学籍或行政班尚未确认",
			),
			Self::RecordNotFound => (S::NOT_FOUND, "RECORD_NOT_FOUND", "记录不存在"),
			Self::ResourceConflict => (S::CONFLICT, "RESOURCE_CONFLICT", "数据与现有记录冲突"),
			Self::OfferingCapacityInvalid => (
				S::CONFLICT,
				"OFFERING_CAPACITY_INVALID",
				"容量与选课人数或教室不符",
			),
			Self::OfferingLocked => (
				S::CONFLICT,
				"OFFERING_LOCKED",
				"已排课或选课，不能更换学期或课程",
			),
			Self::SlotInvalid => (S::BAD_REQUEST, "SLOT_INVALID", "排课日期或座位数不符"),
			Self::DuplicateCourse => (S::CONFLICT, "COURSE_EXISTS", "课程号已存在"),
			Self::CourseNotFound => (S::NOT_FOUND, "COURSE_NOT_FOUND", "课程不存在"),
			Self::CourseInUse => (S::CONFLICT, "COURSE_IN_USE", "课程仍被教学班或先修关系引用"),
			Self::OfferingFull => (S::CONFLICT, "OFFERING_FULL", "教学班人数已满"),
			Self::EnrollmentDuplicate => (S::CONFLICT, "ENROLLMENT_DUPLICATE", "同学期已选本课程"),
			Self::PrerequisiteNotMet => (S::CONFLICT, "PREREQUISITE_NOT_MET", "先修课程未全部通过"),
			Self::EnrollmentUnavailable => (
				S::CONFLICT,
				"ENROLLMENT_UNAVAILABLE",
				"教学班、学籍或选退课时间不可用",
			),
			Self::DropNotAllowed => (
				S::CONFLICT,
				"DROP_NOT_ALLOWED",
				"未选课，或已有成绩、评价，不能退课",
			),
			Self::NotEnrolled => (S::NOT_FOUND, "NOT_ENROLLED", "未选择该教学班"),
			Self::AlreadyEvaluated => (S::CONFLICT, "ALREADY_EVALUATED", "该课程已评价"),
			Self::GradeWindowClosed => (S::CONFLICT, "GRADE_WINDOW_CLOSED", "教学班录分已截止"),
			Self::GradeReasonRequired => (
				S::BAD_REQUEST,
				"GRADE_REASON_REQUIRED",
				"修改已有成绩必须填写原因",
			),
			Self::GradeUpdateRejected => (
				S::CONFLICT,
				"GRADE_UPDATE_REJECTED",
				"成绩未更新，请核对名单、任课教师和截止时间",
			),
			Self::PasswordChangeRequired =>
			{
				(S::FORBIDDEN, "PASSWORD_CHANGE_REQUIRED", "请先修改初始密码")
			}
			Self::InvalidCurrentPassword =>
			{
				(S::BAD_REQUEST, "INVALID_CURRENT_PASSWORD", "当前密码不正确")
			}
			Self::PasswordUnchanged => (
				S::BAD_REQUEST,
				"PASSWORD_UNCHANGED",
				"新密码不能与当前密码相同",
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

/// Map the known `SIGNAL SQLSTATE '45000'` procedure errors to application
/// errors. Everything else keeps the generic database-unavailable mapping.
pub(crate) fn from_database(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
		&& let Some(mapped) = procedure_error(database.code().as_deref(), database.message())
	{
		return mapped;
	}
	AppError::from(error)
}

fn procedure_error(code: Option<&str>, message: &str) -> Option<AppError>
{
	if code != Some("45000")
	{
		return None;
	}
	match message
	{
		"未获该操作权限" | "未审核或角色不符" | "只能分配自己拥有全部权限的资源且不能为自己授权" =>
		{
			Some(AppError::Forbidden)
		}
		"没有待审记录" => Some(AppError::AlreadyReviewed),
		"审核参数错误" | "课程操作类型错误" => Some(AppError::Internal),
		"类型错误" | "人员角色或状态错误" | "学号须对应学生账号" =>
		{
			Some(AppError::InvalidInput)
		}
		"人员不存在" => Some(AppError::AccountNotFound),
		"初始密码不能为空" => Some(AppError::InvalidInput),
		"容量与选课人数或教室不符" => Some(AppError::OfferingCapacityInvalid),
		"已排课或选课，不能更换学期或课程" => Some(AppError::OfferingLocked),
		"排课日期或座位数不符" => Some(AppError::SlotInvalid),
		"教学班或学籍无效，或不在选退课期" => Some(AppError::EnrollmentUnavailable),
		"同学期已选本课程" => Some(AppError::EnrollmentDuplicate),
		"教学班已满" => Some(AppError::OfferingFull),
		"先修课程未全部通过" => Some(AppError::PrerequisiteNotMet),
		"未选课或已有成绩、评价" => Some(AppError::DropNotAllowed),
		"改分必须填写原因" => Some(AppError::GradeReasonRequired),
		"非任课教师、已截止或试图清空成绩" | "请核对名单、成绩、任课教师及截止时间" =>
		{
			Some(AppError::GradeUpdateRejected)
		}
		"选退标志须为1或0" => Some(AppError::Internal),
		_ => None,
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

	#[test]
	fn recognized_procedure_errors_are_mapped()
	{
		assert_eq!(
			procedure_error(Some("45000"), "未获该操作权限"),
			Some(AppError::Forbidden)
		);
		assert_eq!(
			procedure_error(Some("45000"), "没有待审记录"),
			Some(AppError::AlreadyReviewed)
		);
		assert_eq!(
			procedure_error(Some("45000"), "审核参数错误"),
			Some(AppError::Internal)
		);
		assert_eq!(
			procedure_error(Some("45000"), "人员不存在"),
			Some(AppError::AccountNotFound)
		);
		assert_eq!(
			procedure_error(Some("45000"), "类型错误"),
			Some(AppError::InvalidInput)
		);
		assert_eq!(
			procedure_error(
				Some("45000"),
				"只能分配自己拥有全部权限的资源且不能为自己授权"
			),
			Some(AppError::Forbidden)
		);
		assert_eq!(
			procedure_error(Some("45000"), "容量与选课人数或教室不符"),
			Some(AppError::OfferingCapacityInvalid)
		);
		assert_eq!(
			procedure_error(Some("45000"), "已排课或选课，不能更换学期或课程"),
			Some(AppError::OfferingLocked)
		);
		assert_eq!(
			procedure_error(Some("45000"), "排课日期或座位数不符"),
			Some(AppError::SlotInvalid)
		);
		assert_eq!(
			procedure_error(Some("45000"), "教学班已满"),
			Some(AppError::OfferingFull)
		);
		assert_eq!(
			procedure_error(Some("45000"), "先修课程未全部通过"),
			Some(AppError::PrerequisiteNotMet)
		);
		assert_eq!(
			procedure_error(Some("45000"), "同学期已选本课程"),
			Some(AppError::EnrollmentDuplicate)
		);
		assert_eq!(
			procedure_error(Some("45000"), "未选课或已有成绩、评价"),
			Some(AppError::DropNotAllowed)
		);
		assert_eq!(
			procedure_error(Some("45000"), "改分必须填写原因"),
			Some(AppError::GradeReasonRequired)
		);
		assert_eq!(
			procedure_error(Some("45000"), "请核对名单、成绩、任课教师及截止时间"),
			Some(AppError::GradeUpdateRejected)
		);
		assert_eq!(procedure_error(Some("HY000"), "没有待审记录"), None);
		assert_eq!(procedure_error(Some("45000"), "未知错误"), None);
	}
}
