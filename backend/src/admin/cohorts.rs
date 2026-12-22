use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_account_uid, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Cohort
{
	cid: String,
	cname: String,
	mid: String,
	advisor: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	cid: String,
	cname: String,
	mid: String,
	advisor: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	cname: Option<String>,
	mid: Option<String>,
	advisor: Option<String>,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Cohort>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query("SELECT cid,cname,mid,advisor FROM cohort ORDER BY cid")
				.fetch_all(&mut **conn)
				.await?;
			rows.iter().map(cohort_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Cohort>
{
	let cid = validate_text(&input.cid, 12)?;
	let cname = validate_text(&input.cname, 40)?;
	let mid = validate_text(&input.mid, 12)?;
	let advisor = validate_account_uid(&input.advisor)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query("INSERT INTO cohort(cid,cname,mid,advisor) VALUES(?,?,?,?)")
				.bind(&cid)
				.bind(&cname)
				.bind(&mid)
				.bind(&advisor)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Cohort {
				cid,
				cname,
				mid,
				advisor,
			})
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	cid: &str,
	input: Update,
) -> Result<Cohort>
{
	let cid = validate_text(cid, 12)?;
	let cname = input
		.cname
		.as_deref()
		.map(|value| validate_text(value, 40))
		.transpose()?;
	let mid = input
		.mid
		.as_deref()
		.map(|value| validate_text(value, 12))
		.transpose()?;
	let advisor = input
		.advisor
		.as_deref()
		.map(validate_account_uid)
		.transpose()?;
	if cname.is_none() && mid.is_none() && advisor.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_cohort(conn, &cid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			let cname = cname.unwrap_or(current.cname);
			let mid = mid.unwrap_or(current.mid);
			let advisor = advisor.unwrap_or(current.advisor);
			sqlx::query("UPDATE cohort SET cname=?,mid=?,advisor=? WHERE cid=?")
				.bind(&cname)
				.bind(&mid)
				.bind(&advisor)
				.bind(&cid)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Cohort {
				cid,
				cname,
				mid,
				advisor,
			})
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, cid: &str) -> Result<Cohort>
{
	let cid = validate_text(cid, 12)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_cohort(conn, &cid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM cohort WHERE cid=?")
				.bind(&cid)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn find_cohort(conn: &mut MySqlConnection, cid: &str) -> Result<Option<Cohort>>
{
	let row = sqlx::query("SELECT cid,cname,mid,advisor FROM cohort WHERE cid=?")
		.bind(cid)
		.fetch_optional(&mut *conn)
		.await?;
	row.as_ref().map(cohort_from_row).transpose()
}

fn cohort_from_row(row: &MySqlRow) -> Result<Cohort>
{
	Ok(Cohort {
		cid: row.try_get("cid")?,
		cname: row.try_get("cname")?,
		mid: row.try_get("mid")?,
		advisor: row.try_get("advisor")?,
	})
}
