use std::sync::Arc;

use sqlx::MySqlPool;

use crate::config::Config;

/// Shared application state cloned into every request handler.
#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: Arc<Config>,
}

impl AppState {
    pub fn new(config: Config, db: MySqlPool) -> Self {
        Self {
            db,
            config: Arc::new(config),
        }
    }
}
