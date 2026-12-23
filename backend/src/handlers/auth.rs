use axum::body::Bytes;
use axum::extract::rejection::{BytesRejection, JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};

use crate::auth::{
	AuthUser, ChangePassword, Decision, Filter, Login, Page, Profile, Register, Session,
};
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn register(
	State(state): State<AppState>,
	body: Result<Json<Register>, JsonRejection>,
) -> Result<Reply<Profile>, AppError>
{
	Ok(Json(ApiResponse::success(
		state.auth.register(input(body)?.0).await?,
	)))
}

pub(crate) async fn login(
	State(state): State<AppState>,
	body: Result<Json<Login>, JsonRejection>,
) -> Result<Reply<Session>, AppError>
{
	Ok(Json(ApiResponse::success(
		state.auth.login(input(body)?.0).await?,
	)))
}

pub(crate) async fn me(Extension(user): Extension<AuthUser>) -> Reply<Profile>
{
	Json(ApiResponse::success(user.0))
}

pub(crate) async fn change_password(
	State(state): State<AppState>,
	Extension(user): Extension<AuthUser>,
	body: Result<Json<ChangePassword>, JsonRejection>,
) -> Result<Reply<Profile>, AppError>
{
	Ok(Json(ApiResponse::success(
		state.auth.change_password(&user, input(body)?.0).await?,
	)))
}

pub(crate) async fn pending(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	query: Result<Query<Filter>, QueryRejection>,
) -> Result<Reply<Page>, AppError>
{
	Ok(Json(ApiResponse::success(
		state.auth.pending(&admin, input(query)?.0).await?,
	)))
}

pub(crate) async fn review(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	Extension(decision): Extension<Decision>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Bytes, BytesRejection>,
) -> Result<Reply<Profile>, AppError>
{
	let body = input(body)?;
	if !body.is_empty()
		&& !serde_json::from_slice::<serde_json::Value>(&body)
			.is_ok_and(|v| v.as_object().is_some_and(|o| o.is_empty()))
	{
		return Err(AppError::InvalidInput);
	}
	Ok(Json(ApiResponse::success(
		state.auth.review(&admin, &input(path)?.0, decision).await?,
	)))
}
