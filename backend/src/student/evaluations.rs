use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

use crate::actor;
use crate::auth::AuthUser;
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	oid: i32,
	stars: i32,
	remark: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Evaluation
{
	oid: i32,
	stars: i32,
	remark: Option<String>,
}

pub(crate) async fn create(pool: &MySqlPool, user: &AuthUser, input: Create) -> Result<Evaluation>
{
	if input.oid <= 0 || !(1..=5).contains(&input.stars)
	{
		return Err(AppError::InvalidInput);
	}
	let remark = match input.remark
	{
		Some(remark) =>
		{
			let remark = remark.trim();
			if remark.is_empty()
			{
				None
			}
			else if remark.chars().count() > 300 || remark.chars().any(char::is_control)
			{
				return Err(AppError::InvalidInput);
			}
			else
			{
				Some(remark.to_owned())
			}
		}
		None => None,
	};
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			if let Err(error) = sqlx::query("CALL sp_rate(?, ?, ?)")
				.bind(input.oid)
				.bind(input.stars)
				.bind(remark.as_deref())
				.execute(&mut **conn)
				.await
			{
				return Err(map_rate_error(error));
			}
			Ok(Evaluation {
				oid: input.oid,
				stars: input.stars,
				remark,
			})
		})
	})
	.await
}

fn map_rate_error(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
		&& database.is_unique_violation()
	{
		return AppError::AlreadyEvaluated;
	}
	if let sqlx::Error::Database(database) = &error
		&& database.is_foreign_key_violation()
	{
		return AppError::NotEnrolled;
	}
	if let sqlx::Error::Database(database) = &error
		&& database.is_check_violation()
	{
		return AppError::InvalidInput;
	}
	from_database(error)
}
