use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::{Extension, Json};

use crate::auth::AuthUser;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;
use crate::teacher::{grades, offerings, ratings, roster, stats};

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn list_offerings(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<offerings::TeacherOffering>>, AppError>
{
	Ok(Json(ApiResponse::success(
		offerings::list(&state.db, &user).await?,
	)))
}

pub(crate) async fn list_roster(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<Vec<roster::RosterEntry>>, AppError>
{
	let oid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		roster::list(&state.db, &user, oid).await?,
	)))
}

pub(crate) async fn update_grade(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<(i32, String)>, PathRejection>,
	body: Result<Json<grades::Update>, JsonRejection>,
) -> Result<Reply<roster::RosterEntry>, AppError>
{
	let (oid, sid) = input(path)?.0;
	let entry = grades::update(&state.db, &user, oid, &sid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(entry)))
}

pub(crate) async fn get_stats(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<stats::GradeStats>, AppError>
{
	let oid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		stats::get(&state.db, &user, oid).await?,
	)))
}

pub(crate) async fn get_ratings(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<ratings::RatingSummary>, AppError>
{
	let oid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		ratings::get(&state.db, &user, oid).await?,
	)))
}
