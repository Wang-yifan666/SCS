use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};

use crate::admin::{cohorts, majors, offerings, prereqs, rooms, slots, terms};
use crate::auth::AuthUser;
use crate::error::AppError;
use crate::response::ApiResponse;
use crate::state::AppState;

type Reply<T> = Json<ApiResponse<T>>;

fn input<T, E>(value: Result<T, E>) -> Result<T, AppError>
{
	value.map_err(|_| AppError::InvalidInput)
}

pub(crate) async fn list_majors(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<majors::Major>>, AppError>
{
	Ok(Json(ApiResponse::success(
		majors::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_major(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<majors::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<majors::Major>), AppError>
{
	let major = majors::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(major))))
}

pub(crate) async fn update_major(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<majors::Update>, JsonRejection>,
) -> Result<Reply<majors::Major>, AppError>
{
	let mid = input(path)?.0;
	let major = majors::update(&state.db, &admin, &mid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(major)))
}

pub(crate) async fn delete_major(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<majors::Major>, AppError>
{
	let mid = input(path)?.0;
	let major = majors::delete(&state.db, &admin, &mid).await?;
	Ok(Json(ApiResponse::success(major)))
}

pub(crate) async fn list_cohorts(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<cohorts::Cohort>>, AppError>
{
	Ok(Json(ApiResponse::success(
		cohorts::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_cohort(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<cohorts::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<cohorts::Cohort>), AppError>
{
	let cohort = cohorts::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(cohort))))
}

pub(crate) async fn update_cohort(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<cohorts::Update>, JsonRejection>,
) -> Result<Reply<cohorts::Cohort>, AppError>
{
	let cid = input(path)?.0;
	let cohort = cohorts::update(&state.db, &admin, &cid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(cohort)))
}

pub(crate) async fn delete_cohort(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<cohorts::Cohort>, AppError>
{
	let cid = input(path)?.0;
	let cohort = cohorts::delete(&state.db, &admin, &cid).await?;
	Ok(Json(ApiResponse::success(cohort)))
}

pub(crate) async fn list_terms(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<terms::Term>>, AppError>
{
	Ok(Json(ApiResponse::success(
		terms::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_term(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<terms::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<terms::Term>), AppError>
{
	let term = terms::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(term))))
}

pub(crate) async fn update_term(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<terms::Update>, JsonRejection>,
) -> Result<Reply<terms::Term>, AppError>
{
	let tid = input(path)?.0;
	let term = terms::update(&state.db, &admin, &tid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(term)))
}

pub(crate) async fn delete_term(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<terms::Term>, AppError>
{
	let tid = input(path)?.0;
	let term = terms::delete(&state.db, &admin, &tid).await?;
	Ok(Json(ApiResponse::success(term)))
}

pub(crate) async fn list_rooms(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<rooms::Room>>, AppError>
{
	Ok(Json(ApiResponse::success(
		rooms::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_room(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<rooms::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<rooms::Room>), AppError>
{
	let room = rooms::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(room))))
}

pub(crate) async fn update_room(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
	body: Result<Json<rooms::Update>, JsonRejection>,
) -> Result<Reply<rooms::Room>, AppError>
{
	let rid = input(path)?.0;
	let room = rooms::update(&state.db, &admin, &rid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(room)))
}

pub(crate) async fn delete_room(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<String>, PathRejection>,
) -> Result<Reply<rooms::Room>, AppError>
{
	let rid = input(path)?.0;
	let room = rooms::delete(&state.db, &admin, &rid).await?;
	Ok(Json(ApiResponse::success(room)))
}

pub(crate) async fn list_offerings(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<offerings::Offering>>, AppError>
{
	Ok(Json(ApiResponse::success(
		offerings::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_offering(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<offerings::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<offerings::Offering>), AppError>
{
	let offering = offerings::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(offering))))
}

pub(crate) async fn update_offering(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
	body: Result<Json<offerings::Update>, JsonRejection>,
) -> Result<Reply<offerings::Offering>, AppError>
{
	let oid = input(path)?.0;
	let offering = offerings::update(&state.db, &admin, oid, input(body)?.0).await?;
	Ok(Json(ApiResponse::success(offering)))
}

pub(crate) async fn delete_offering(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<offerings::Offering>, AppError>
{
	let oid = input(path)?.0;
	let offering = offerings::delete(&state.db, &admin, oid).await?;
	Ok(Json(ApiResponse::success(offering)))
}

pub(crate) async fn list_slots(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
) -> Result<Reply<Vec<slots::Slot>>, AppError>
{
	let oid = input(path)?.0;
	Ok(Json(ApiResponse::success(
		slots::list(&state.db, &admin, oid).await?,
	)))
}

pub(crate) async fn create_slot(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<i32>, PathRejection>,
	body: Result<Json<slots::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<slots::Slot>), AppError>
{
	let oid = input(path)?.0;
	let slot = slots::add(&state.db, &admin, oid, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(slot))))
}

pub(crate) async fn delete_slot(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<(i32, String, i32)>, PathRejection>,
) -> Result<Reply<slots::Slot>, AppError>
{
	let (oid, lesson_day, period_no) = input(path)?.0;
	let slot = slots::delete(&state.db, &admin, oid, &lesson_day, period_no).await?;
	Ok(Json(ApiResponse::success(slot)))
}

pub(crate) async fn list_prereqs(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
) -> Result<Reply<Vec<prereqs::Prereq>>, AppError>
{
	Ok(Json(ApiResponse::success(
		prereqs::list(&state.db, &admin).await?,
	)))
}

pub(crate) async fn create_prereq(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	body: Result<Json<prereqs::Create>, JsonRejection>,
) -> Result<(StatusCode, Reply<prereqs::Prereq>), AppError>
{
	let prereq = prereqs::add(&state.db, &admin, input(body)?.0).await?;
	Ok((StatusCode::CREATED, Json(ApiResponse::success(prereq))))
}

pub(crate) async fn delete_prereq(
	State(state): State<AppState>,
	Extension(admin): Extension<AuthUser>,
	path: Result<Path<(String, String)>, PathRejection>,
) -> Result<Reply<prereqs::Prereq>, AppError>
{
	let (code, required_code) = input(path)?.0;
	let prereq = prereqs::delete(&state.db, &admin, &code, &required_code).await?;
	Ok(Json(ApiResponse::success(prereq)))
}
