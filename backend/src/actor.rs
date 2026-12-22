use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;
use sqlx::pool::PoolConnection;
use sqlx::{MySql, MySqlPool};

use crate::error::AppError;

type Connection = PoolConnection<MySql>;
type Result<T> = std::result::Result<T, AppError>;
type Work<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

#[async_trait]
trait Session: Send
{
	async fn reset(&mut self) -> Result<()>;
	async fn bind(&mut self, uid: &str) -> Result<()>;
	fn discard(&mut self);
}

#[async_trait]
impl Session for Connection
{
	async fn reset(&mut self) -> Result<()>
	{
		// Direct grants to the application account only. Never enable a final_* role.
		sqlx::query("ROLLBACK").execute(&mut **self).await?;
		sqlx::query("SET autocommit = 1")
			.execute(&mut **self)
			.await?;
		sqlx::raw_sql("SET ROLE NONE").execute(&mut **self).await?;
		sqlx::query("SET @grade_reason = NULL")
			.execute(&mut **self)
			.await?;
		// app_session uses MEMORY and survives rollback.
		sqlx::query("CALL sp_set_actor(NULL)")
			.execute(&mut **self)
			.await?;
		let clean: i64 = sqlx::query_scalar(
			"SELECT CAST(CURRENT_ROLE()='NONE' AND @grade_reason IS NULL
			 AND NOT EXISTS (SELECT 1 FROM v_me) AS SIGNED)",
		)
		.fetch_one(&mut **self)
		.await?;
		if clean != 1
		{
			tracing::warn!("discarding unclean database connection");
			return Err(AppError::DatabaseUnavailable);
		}
		Ok(())
	}

	async fn bind(&mut self, uid: &str) -> Result<()>
	{
		// A signed token may belong to an account disabled since issuance.
		sqlx::query("SELECT uid FROM account WHERE uid=? AND state='ACTIVE'")
			.bind(uid)
			.fetch_optional(&mut **self)
			.await?
			.ok_or(AppError::Unauthorized)?;
		sqlx::query("CALL sp_set_actor(?)")
			.bind(uid)
			.execute(&mut **self)
			.await?;
		let current: Option<String> = sqlx::query_scalar("SELECT uid FROM v_me")
			.fetch_optional(&mut **self)
			.await?;
		if current.as_deref() != Some(uid)
		{
			return Err(AppError::Unauthorized);
		}
		Ok(())
	}

	fn discard(&mut self)
	{
		self.close_on_drop();
	}
}

// Arm before the first await. If cancelled at any point the connection cannot
// re-enter the idle queue. Drop never attempts to run async cleanup.
struct Lease<C: Session>
{
	connection: C,
	clean: bool,
}

impl<C: Session> Drop for Lease<C>
{
	fn drop(&mut self)
	{
		if !self.clean
		{
			self.connection.discard();
		}
	}
}

async fn run<C: Session, T: Send>(
	connection: C,
	uid: Option<&str>,
	work: impl for<'a> FnOnce(&'a mut C) -> Work<'a, T> + Send,
) -> Result<T>
{
	let mut lease = Lease {
		connection,
		clean: false,
	};
	let conn = &mut lease.connection;
	conn.reset().await?;
	let outcome = async {
		if let Some(uid) = uid
		{
			conn.bind(uid).await?;
		}
		work(conn).await
	}
	.await;
	conn.reset().await?;
	lease.clean = true;
	outcome
}

// Business transactions must commit or roll back inside the callback.
pub(crate) async fn with_actor<T: Send>(
	pool: &MySqlPool,
	uid: &str,
	work: impl for<'a> FnOnce(&'a mut Connection) -> Work<'a, T> + Send,
) -> Result<T>
{
	run(pool.acquire().await?, Some(uid), work).await
}

pub(crate) async fn anonymous<T: Send>(
	pool: &MySqlPool,
	work: impl for<'a> FnOnce(&'a mut Connection) -> Work<'a, T> + Send,
) -> Result<T>
{
	run(pool.acquire().await?, None, work).await
}

#[cfg(test)]
mod tests;
