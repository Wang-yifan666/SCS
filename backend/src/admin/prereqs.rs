use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Prereq
{
	code: String,
	required_code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	code: String,
	required_code: String,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Prereq>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows =
				sqlx::query("SELECT code,required_code FROM prereq ORDER BY code,required_code")
					.fetch_all(&mut **conn)
					.await?;
			rows.iter().map(prereq_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Prereq>
{
	let code = validate_text(&input.code, 16)?;
	let required_code = validate_text(&input.required_code, 16)?;
	if code == required_code
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query("INSERT INTO prereq(code,required_code) VALUES(?,?)")
				.bind(&code)
				.bind(&required_code)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Prereq {
				code,
				required_code,
			})
		})
	})
	.await
}

pub(crate) async fn delete(
	pool: &MySqlPool,
	admin: &AuthUser,
	code: &str,
	required_code: &str,
) -> Result<Prereq>
{
	let code = validate_text(code, 16)?;
	let required_code = validate_text(required_code, 16)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_prereq(conn, &code, &required_code)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM prereq WHERE code=? AND required_code=?")
				.bind(&code)
				.bind(&required_code)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn find_prereq(
	conn: &mut MySqlConnection,
	code: &str,
	required_code: &str,
) -> Result<Option<Prereq>>
{
	let row = sqlx::query("SELECT code,required_code FROM prereq WHERE code=? AND required_code=?")
		.bind(code)
		.bind(required_code)
		.fetch_optional(&mut *conn)
		.await?;
	row.as_ref().map(prereq_from_row).transpose()
}

fn prereq_from_row(row: &MySqlRow) -> Result<Prereq>
{
	Ok(Prereq {
		code: row.try_get("code")?,
		required_code: row.try_get("required_code")?,
	})
}
