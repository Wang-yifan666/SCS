//! Local deployment command. Only provision a DBA-seeded administrator once.
use crate::auth::{password, validate_uid};
use crate::db;
use crate::error::AppError;

pub async fn initialize(database_url: &str, uid: &str, password: String) -> Result<(), AppError>
{
	validate_uid(uid)?;
	let hash = password::hash(password).await?;
	let pool = db::create_pool(database_url).map_err(|_| AppError::DatabaseUnavailable)?;
	let result = sqlx::query(
		"UPDATE account SET password_hash=?
        WHERE uid=? AND kind='ADM' AND state='ACTIVE' AND password_hash IS NULL",
	)
	.bind(hash)
	.bind(uid)
	.execute(&pool)
	.await?;
	pool.close().await;
	if result.rows_affected() != 1
	{
		return Err(AppError::Forbidden);
	}
	Ok(())
}
