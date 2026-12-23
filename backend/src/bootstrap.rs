// 本地的部署命令
use crate::auth::{initial_password, password, validate_uid};
use crate::db;
use crate::error::AppError;

pub async fn initialize(database_url: &str, uid: &str, password: String) -> Result<(), AppError>
{
	validate_uid(uid)?;
	let hash = password::hash(password).await?;
	let pool = db::create_pool(database_url).map_err(|_| AppError::DatabaseUnavailable)?;
	let result = sqlx::query(
		"UPDATE account SET password_hash=?, must_change_password=1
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

/// 为所有尚未设置密码的账号写入默认初始密码 `STGU@uid`，并要求首次登录改密。
///
/// 只更新 `password_hash IS NULL` 的账号，不覆盖已设置的密码；可重复执行。
pub async fn initialize_accounts(database_url: &str) -> Result<usize, AppError>
{
	let pool = db::create_pool(database_url).map_err(|_| AppError::DatabaseUnavailable)?;
	let uids: Vec<String> =
		sqlx::query_scalar("SELECT uid FROM account WHERE password_hash IS NULL ORDER BY uid")
			.fetch_all(&pool)
			.await?;
	let mut initialized = 0;
	for uid in uids
	{
		let hash = password::hash_initial(initial_password(&uid)).await?;
		let result =
			sqlx::query("UPDATE account SET password_hash=?, must_change_password=1 WHERE uid=? AND password_hash IS NULL")
				.bind(hash)
				.bind(&uid)
				.execute(&pool)
				.await?;
		if result.rows_affected() == 1
		{
			initialized += 1;
		}
	}
	pool.close().await;
	Ok(initialized)
}
