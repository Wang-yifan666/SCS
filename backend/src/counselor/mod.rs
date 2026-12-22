use sqlx::MySqlConnection;

use crate::error::AppError;

pub(crate) mod analytics;
pub(crate) mod classes;
pub(crate) mod ranking;
pub(crate) mod students;

type Result<T> = std::result::Result<T, AppError>;

fn validate_cid(cid: &str) -> Result<String>
{
	let cid = cid.trim();
	if cid.is_empty() || cid.chars().count() > 12 || cid.chars().any(char::is_control)
	{
		return Err(AppError::InvalidInput);
	}
	Ok(cid.to_owned())
}

async fn ensure_class(conn: &mut MySqlConnection, cid: &str) -> Result<()>
{
	let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM v_tracking WHERE cid=? LIMIT 1")
		.bind(cid)
		.fetch_optional(&mut *conn)
		.await?;
	if found.is_none()
	{
		return Err(AppError::Forbidden);
	}
	Ok(())
}
