use std::sync::Arc;

use sqlx::MySqlPool;

use crate::auth::{AuthService, mysql::MySqlAccounts};
use crate::config::Config;

/// Shared application state cloned into every request handler.
#[derive(Clone)] // 把一份克隆注入 router
pub struct AppState
{
	pub db: MySqlPool,
	pub config: Arc<Config>,
	pub(crate) auth: AuthService,
}

impl AppState
{
	pub fn new(config: Config, db: MySqlPool) -> Self
	{
		Self {
			auth: AuthService::new(Arc::new(MySqlAccounts(db.clone())), &config.jwt_secret),
			db,
			config: Arc::new(config),
		}
	}
}
