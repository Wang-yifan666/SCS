use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::{Extension, Json};

use crate::admin::reports;
use crate::auth::AuthUser;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn grade_changes(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	query: Result<Query<reports::ChangesQuery>, QueryRejection>,
) -> Result<Reply<Vec<reports::GradeChange>>, AppError>
{
	let changes = reports::grade_changes(&state.db, &user, input(query)?.0).await?;
	Ok(Json(ApiResponse::success(changes)))
}

pub(crate) async fn choices(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<reports::Choice>>, AppError>
{
	Ok(Json(ApiResponse::success(
		reports::choices(&state.db, &user).await?,
	)))
}

pub(crate) async fn saturation(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<reports::Saturation>>, AppError>
{
	Ok(Json(ApiResponse::success(
		reports::saturation(&state.db, &user).await?,
	)))
}

pub(crate) async fn workload(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<reports::Workload>>, AppError>
{
	Ok(Json(ApiResponse::success(
		reports::workload(&state.db, &user).await?,
	)))
}

pub(crate) async fn room_usage(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<reports::RoomUsage>>, AppError>
{
	Ok(Json(ApiResponse::success(
		reports::room_usage(&state.db, &user).await?,
	)))
}

pub(crate) async fn ratings(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<reports::RatingRow>>, AppError>
{
	Ok(Json(ApiResponse::success(
		reports::ratings(&state.db, &user).await?,
	)))
}
