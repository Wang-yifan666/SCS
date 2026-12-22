use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_date, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Slot
{
	oid: i32,
	lesson_day: String,
	period_no: i32,
	rid: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	lesson_day: String,
	period_no: i32,
	rid: String,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser, oid: i32) -> Result<Vec<Slot>>
{
	validate_oid(oid)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_offering(conn, oid).await?;
			let rows = sqlx::query(
				"SELECT oid,DATE_FORMAT(lesson_day,'%Y-%m-%d') AS lesson_day,period_no,rid
                FROM slot WHERE oid=? ORDER BY lesson_day,period_no",
			)
			.bind(oid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(slot_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, oid: i32, input: Create)
-> Result<Slot>
{
	validate_oid(oid)?;
	let lesson_day = validate_date(&input.lesson_day)?;
	validate_period(input.period_no)?;
	let rid = validate_text(&input.rid, 20)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_offering(conn, oid).await?;
			sqlx::query("INSERT INTO slot(oid,lesson_day,period_no,rid) VALUES(?,?,?,?)")
				.bind(oid)
				.bind(&lesson_day)
				.bind(input.period_no)
				.bind(&rid)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Slot {
				oid,
				lesson_day,
				period_no: input.period_no,
				rid,
			})
		})
	})
	.await
}

pub(crate) async fn delete(
	pool: &MySqlPool,
	admin: &AuthUser,
	oid: i32,
	lesson_day: &str,
	period_no: i32,
) -> Result<Slot>
{
	validate_oid(oid)?;
	let lesson_day = validate_date(lesson_day)?;
	validate_period(period_no)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_slot(conn, oid, &lesson_day, period_no)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM slot WHERE oid=? AND lesson_day=? AND period_no=?")
				.bind(oid)
				.bind(&lesson_day)
				.bind(period_no)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn ensure_offering(conn: &mut MySqlConnection, oid: i32) -> Result<()>
{
	let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM offering WHERE oid=?")
		.bind(oid)
		.fetch_optional(&mut *conn)
		.await?;
	if found.is_none()
	{
		return Err(AppError::RecordNotFound);
	}
	Ok(())
}

async fn find_slot(
	conn: &mut MySqlConnection,
	oid: i32,
	lesson_day: &str,
	period_no: i32,
) -> Result<Option<Slot>>
{
	let row = sqlx::query(
		"SELECT oid,DATE_FORMAT(lesson_day,'%Y-%m-%d') AS lesson_day,period_no,rid
        FROM slot WHERE oid=? AND lesson_day=? AND period_no=?",
	)
	.bind(oid)
	.bind(lesson_day)
	.bind(period_no)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(slot_from_row).transpose()
}

fn slot_from_row(row: &MySqlRow) -> Result<Slot>
{
	Ok(Slot {
		oid: row.try_get("oid")?,
		lesson_day: row.try_get("lesson_day")?,
		period_no: row.try_get("period_no")?,
		rid: row.try_get("rid")?,
	})
}

fn validate_oid(oid: i32) -> Result<()>
{
	if oid <= 0
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

fn validate_period(period_no: i32) -> Result<()>
{
	if !(1..=i32::from(i8::MAX)).contains(&period_no)
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}
