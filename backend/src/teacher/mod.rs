use sqlx::MySqlConnection;

use crate::error::AppError;

pub(crate) mod grades;
pub(crate) mod offerings;
pub(crate) mod ratings;
pub(crate) mod roster;
pub(crate) mod stats;

type Result<T> = std::result::Result<T, AppError>;

fn validate_oid(oid: i32) -> Result<()>
{
	if oid <= 0
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

async fn ensure_owned(conn: &mut MySqlConnection, oid: i32) -> Result<()>
{
	let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM v_teacher_courses WHERE oid=?")
		.bind(oid)
		.fetch_optional(&mut *conn)
		.await?;
	if found.is_none()
	{
		return Err(AppError::Forbidden);
	}
	Ok(())
}
