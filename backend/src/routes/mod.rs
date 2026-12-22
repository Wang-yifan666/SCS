use crate::auth::{Decision, Role};
use crate::handlers::auth;
use crate::middleware::auth::{authenticate, require_role};
use axum::extract::DefaultBodyLimit;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::routing::{get, post};
use axum::{Extension, Router};

use crate::API_PREFIX;
use crate::handlers;
use crate::middleware::logging::log_requests;
use crate::state::AppState;

pub(crate) fn router(state: AppState) -> Router
{
	let health_path = format!("{API_PREFIX}/health");
	let ready_path = format!("{API_PREFIX}/ready");

	let admin = Router::new()
		.route("/admin/registrations", get(auth::pending))
		.route(
			"/admin/registrations/{uid}/approve",
			post(auth::review).layer(Extension(Decision::Approve)),
		)
		.route(
			"/admin/registrations/{uid}/reject",
			post(auth::review).layer(Extension(Decision::Reject)),
		)
		.route_layer(from_fn_with_state(Role::Adm, require_role));
	let api = Router::new()
		.merge(admin)
		.route("/users/me", get(auth::me))
		.route_layer(from_fn_with_state(state.clone(), authenticate))
		.route("/auth/register", post(auth::register))
		.route("/auth/login", post(auth::login))
		.layer(DefaultBodyLimit::max(8192));
	Router::new()
		.nest(API_PREFIX, api)
		.route(&health_path, get(handlers::health::health_check))
		.route(&ready_path, get(handlers::health::readiness_check))
		.layer(from_fn(log_requests))
		.with_state(state)
}
