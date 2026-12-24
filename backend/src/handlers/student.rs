use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;
use crate::student::{available, contact, enrollments, evaluations, overview, schedule};

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn list_available(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<available::AvailableOffering>>, AppError>
{
	Ok(Json(ApiResponse::success(
		available::list(&state.db, &user).await?,
	)))
}

pub(crate) async fn get_overview(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<overview::Overview>, AppError>
{
	Ok(Json(ApiResponse::success(
		overview::get(&state.db, &user).await?,
	)))
}

pub(crate) async fn list_enrollments(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<enrollments::MyCourse>>, AppError>
{
	Ok(Json(ApiResponse::success(
		enrollments::list(&state.db, &user).await?,
	)))
}

pub(crate) async fn enroll(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	body: Result<Json<enrollments::Enroll>, JsonRejection>,
) -> Result<(StatusCode, Reply<enrollments::MyCourse>), AppError>
{
	let course = enrollments::enroll(&state.db, &user, input(body)?.0.oid).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(course))))
}

pub(crate) async fn drop_course(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<enrollments::MyCourse>, AppError>
{
	let course = enrollments::drop(&state.db, &user, input(path)?.0).await?;
	Ok(Json(ApiResponse::success(course)))
}

pub(crate) async fn list_schedule(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<schedule::ScheduleEntry>>, AppError>
{
	Ok(Json(ApiResponse::success(
		schedule::list(&state.db, &user).await?,
	)))
}

pub(crate) async fn evaluate(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	body: Result<Json<evaluations::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<evaluations::Evaluation>), AppError>
{
	let evaluation = evaluations::create(&state.db, &user, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(evaluation))))
}

pub(crate) async fn update_contact(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	body: Result<Json<contact::Update>, JsonRejection>,
) -> Result<Reply<contact::Contact>, AppError>
{
	let contact = contact::update(&state.db, &user, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(contact)))
}
