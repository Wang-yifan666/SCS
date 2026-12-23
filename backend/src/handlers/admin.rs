use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::admin::{courses, people, rights};
use crate::auth::AuthUser;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn list_people(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	query: Result<Query<people::Filter>, QueryRejection>,
) -> Result<Reply<people::Page>, AppError>
{
	let page = people::list(&state.db, &admin, input(query)?.0).await?;
	Ok(Json(ApiResponse::success(page)))
}

pub(crate) async fn create_person(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<people::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<people::Person>), AppError>
{
	let person = people::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(person))))
}

pub(crate) async fn update_person(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<people::Update>, JsonRejection>,
) -> Result<Reply<people::Person>, AppError>
{
	let uid = input(path)?.0;
	let person = people::update(&state.db, &admin, &uid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(person)))
}

pub(crate) async fn disable_person(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<people::Person>, AppError>
{
	let uid = input(path)?.0;
	let person = people::disable(&state.db, &admin, &uid).await?;
	Ok(Json(ApiResponse::success(person)))
}

pub(crate) async fn reset_password(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<people::Person>, AppError>
{
	let uid = input(path)?.0;
	let person = people::reset_password(&state.db, &admin, &uid).await?;
	Ok(Json(ApiResponse::success(person)))
}

pub(crate) async fn list_rights(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<rights::Right>>, AppError>
{
	let rows = rights::list(&state.db, &admin).await?;
	Ok(Json(ApiResponse::success(rows)))
}

pub(crate) async fn set_right(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<(String, rights::Resource)>, PathRejection>,
	body: Result<Json<rights::SetInput>, JsonRejection>,
) -> Result<Reply<rights::Right>, AppError>
{
	let (target, resource) = input(path)?.0;
	let right = rights::set(&state.db, &admin, &target, resource, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(right)))
}

pub(crate) async fn list_courses(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<courses::Course>>, AppError>
{
	let rows = courses::list(&state.db, &admin).await?;
	Ok(Json(ApiResponse::success(rows)))
}

pub(crate) async fn create_course(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<courses::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<courses::Course>), AppError>
{
	let course = courses::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(course))))
}

pub(crate) async fn update_course(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<courses::Update>, JsonRejection>,
) -> Result<Reply<courses::Course>, AppError>
{
	let code = input(path)?.0;
	let course = courses::update(&state.db, &admin, &code, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(course)))
}

pub(crate) async fn delete_course(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<courses::Course>, AppError>
{
	let code = input(path)?.0;
	let course = courses::delete(&state.db, &admin, &code).await?;
	Ok(Json(ApiResponse::success(course)))
}
