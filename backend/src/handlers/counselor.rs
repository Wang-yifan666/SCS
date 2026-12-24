use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::{Extension, Json};

use crate::auth::AuthUser;
use crate::counselor::{analytics, classes, current_term, ranking, students};
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn list_classes(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Vec<classes::ClassSummary>>, AppError>
{
	Ok(Json(ApiResponse::success(
		classes::list_classes(&state.db, &user).await?,
	)))
}

pub(crate) async fn get_current_term(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
) -> Result<Reply<Option<current_term::CurrentTerm>>, AppError>
{
	Ok(Json(ApiResponse::success(
		current_term::get(&state.db, &user).await?,
	)))
}

pub(crate) async fn list_students(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<classes::ClassStudent>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		classes::list_students(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn student_grades(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<students::StudentGrade>>, AppError>
{
	let sid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		students::grades(&state.db, &user, &sid).await?,
	)))
}

pub(crate) async fn class_stats(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<analytics::ClassStat>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		analytics::class_stats(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn term_stats(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<analytics::TermStat>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		analytics::term_stats(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn warnings(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<analytics::TermStat>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		analytics::warnings(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn focus(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<analytics::TermStat>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		analytics::focus(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn top_courses(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<analytics::TopCourse>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		analytics::top_courses(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn ranking(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<ranking::RankedStudent>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		ranking::ranking(&state.db, &user, &cid).await?,
	)))
}

pub(crate) async fn scholars(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<Vec<ranking::RankedStudent>>, AppError>
{
	let cid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		ranking::scholars(&state.db, &user, &cid).await?,
	)))
}
