use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Major
{
	mid: String,
	mname: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	mid: String,
	mname: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	mname: String,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Major>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query("SELECT mid,mname FROM major ORDER BY mid")
				.fetch_all(&mut **conn)
				.await?;
			rows.iter().map(major_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Major>
{
	let mid = validate_text(&input.mid, 12)?;
	let mname = validate_text(&input.mname, 60)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query("INSERT INTO major(mid,mname) VALUES(?,?)")
				.bind(&mid)
				.bind(&mname)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Major { mid, mname })
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	mid: &str,
	input: Update,
) -> Result<Major>
{
	let mid = validate_text(mid, 12)?;
	let mname = validate_text(&input.mname, 60)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			if find_major(conn, &mid).await?.is_none()
			{
				return Err(AppError::RecordNotFound);
			}
			sqlx::query("UPDATE major SET mname=? WHERE mid=?")
				.bind(&mname)
				.bind(&mid)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Major { mid, mname })
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, mid: &str) -> Result<Major>
{
	let mid = validate_text(mid, 12)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_major(conn, &mid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM major WHERE mid=?")
				.bind(&mid)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn find_major(conn: &mut MySqlConnection, mid: &str) -> Result<Option<Major>>
{
	let row = sqlx::query("SELECT mid,mname FROM major WHERE mid=?")
		.bind(mid)
		.fetch_optional(&mut *conn)
		.await?;
	row.as_ref().map(major_from_row).transpose()
}

fn major_from_row(row: &MySqlRow) -> Result<Major>
{
	Ok(Major {
		mid: row.try_get("mid")?,
		mname: row.try_get("mname")?,
	})
}
