use axum::Router;

use state::AppState;

mod actor;
mod admin;
mod auth;
pub mod bootstrap;
pub mod config;
mod counselor;
pub mod db;
pub mod error;
pub mod response;
pub mod state;

mod handlers;
mod middleware;
mod routes;
mod student;
mod teacher;

pub const API_PREFIX: &str = "/api/v1";

pub fn app(state: AppState) -> Router
{
	routes::router(state)
}
