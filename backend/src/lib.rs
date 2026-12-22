use axum::Router;

use state::AppState;

mod actor;
mod auth;
pub mod bootstrap;
pub mod config;
pub mod db;
pub mod error;
pub mod response;
pub mod state;

mod handlers;
mod middleware;
mod routes;

pub const API_PREFIX: &str = "/api/v1";

pub fn app(state: AppState) -> Router
{
	routes::router(state)
}
