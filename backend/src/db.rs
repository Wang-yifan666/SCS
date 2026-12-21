use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use sqlx::mysql::{MySqlConnectOptions, MySqlPool, MySqlPoolOptions};

pub const MAX_CONNECTIONS: u32 = 10;
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(2);
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(10 * 60);
pub const MAX_LIFETIME: Duration = Duration::from_secs(30 * 60);

/// Create a lazy MySQL pool.
///
/// Only URL parsing happens here. The pool does not open a connection until a
/// request actually acquires one, so an unreachable database does not prevent
/// the HTTP server from starting. `/api/v1/ready` reports that state.
pub fn create_pool(database_url: &str) -> Result<MySqlPool, PoolInitError> {
    let database_url = database_url.trim();
    let Some((scheme, _)) = database_url.split_once("://") else {
        return Err(PoolInitError);
    };
    if !scheme.eq_ignore_ascii_case("mysql") {
        return Err(PoolInitError);
    }

    let connect_options = MySqlConnectOptions::from_str(database_url).map_err(|_| PoolInitError)?;

    let pool = MySqlPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .min_connections(0)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .idle_timeout(IDLE_TIMEOUT)
        .max_lifetime(MAX_LIFETIME)
        .test_before_acquire(true)
        .connect_lazy_with(connect_options);

    Ok(pool)
}

/// Safe category for logs; the full SQLx error is not logged so connection
/// details such as database users cannot leak into application logs.
pub(crate) fn error_kind(error: &sqlx::Error) -> &'static str {
    match error {
        sqlx::Error::Configuration(_) => "configuration",
        sqlx::Error::Database(_) => "database",
        sqlx::Error::Io(_) => "io",
        sqlx::Error::Tls(_) => "tls",
        sqlx::Error::Protocol(_) => "protocol",
        sqlx::Error::PoolTimedOut => "pool_timed_out",
        sqlx::Error::PoolClosed => "pool_closed",
        sqlx::Error::WorkerCrashed => "worker_crashed",
        _ => "other",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolInitError;

impl fmt::Display for PoolInitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .write_str("DATABASE_URL is invalid; expected mysql://USER:PASSWORD@HOST:PORT/DATABASE")
    }
}

impl std::error::Error for PoolInitError {}

#[cfg(test)]
mod tests {
    use super::*;

    const UNREACHABLE_URL: &str = "mysql://test:test@127.0.0.1:1/test";

    #[tokio::test]
    async fn rejects_invalid_database_url() {
        assert!(create_pool("http://127.0.0.1:3306/test").is_err());
        assert!(create_pool("not-a-url").is_err());
    }

    #[tokio::test]
    async fn creates_pool_lazily_with_expected_limits() {
        let pool = create_pool(UNREACHABLE_URL).unwrap();
        let options = pool.options();

        assert_eq!(pool.size(), 0);
        assert_eq!(options.get_max_connections(), MAX_CONNECTIONS);
        assert_eq!(options.get_min_connections(), 0);
        assert_eq!(options.get_acquire_timeout(), ACQUIRE_TIMEOUT);
        assert_eq!(options.get_idle_timeout(), Some(IDLE_TIMEOUT));
        assert_eq!(options.get_max_lifetime(), Some(MAX_LIFETIME));
        assert!(options.get_test_before_acquire());
    }
}
