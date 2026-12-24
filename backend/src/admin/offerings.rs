use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{
	map_delete_error, map_write_error, validate_account_uid, validate_datetime, validate_text,
};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Offering
{
	oid: i32,
	code: String,
	tid: String,
	section_no: i32,
	teacher: String,
	capacity: i32,
	deadline: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	oid: i32,
	code: String,
	tid: String,
	section_no: i32,
	teacher: String,
	capacity: i32,
	deadline: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	code: Option<String>,
	tid: Option<String>,
	section_no: Option<i32>,
	teacher: Option<String>,
	capacity: Option<i32>,
	deadline: Option<String>,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Offering>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT oid,code,tid,section_no,teacher,capacity,
                    DATE_FORMAT(deadline,'%Y-%m-%dT%H:%i:%s') AS deadline
                FROM offering ORDER BY oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(offering_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Offering>
{
	validate_oid(input.oid)?;
	let code = validate_text(&input.code, 16)?;
	let tid = validate_text(&input.tid, 12)?;
	validate_section_no(input.section_no)?;
	let teacher = validate_account_uid(&input.teacher)?;
	validate_capacity(input.capacity)?;
	let deadline = validate_datetime(&input.deadline)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query(
				"INSERT INTO offering(oid,code,tid,section_no,teacher,capacity,deadline)
                VALUES(?,?,?,?,?,?,?)",
			)
			.bind(input.oid)
			.bind(&code)
			.bind(&tid)
			.bind(input.section_no)
			.bind(&teacher)
			.bind(input.capacity)
			.bind(&deadline)
			.execute(&mut **conn)
			.await
			.map_err(map_write_error)?;
			Ok(Offering {
				oid: input.oid,
				code,
				tid,
				section_no: input.section_no,
				teacher,
				capacity: input.capacity,
				deadline: to_iso_datetime(deadline),
			})
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	oid: i32,
	input: Update,
) -> Result<Offering>
{
	validate_oid(oid)?;
	let code = input
		.code
		.as_deref()
		.map(|value| validate_text(value, 16))
		.transpose()?;
	let tid = input
		.tid
		.as_deref()
		.map(|value| validate_text(value, 12))
		.transpose()?;
	let section_no = match input.section_no
	{
		Some(value) =>
		{
			validate_section_no(value)?;
			Some(value)
		}
		None => None,
	};
	let teacher = input
		.teacher
		.as_deref()
		.map(validate_account_uid)
		.transpose()?;
	let capacity = match input.capacity
	{
		Some(value) =>
		{
			validate_capacity(value)?;
			Some(value)
		}
		None => None,
	};
	let deadline = input
		.deadline
		.as_deref()
		.map(validate_datetime)
		.transpose()?;
	if code.is_none()
		&& tid.is_none()
		&& section_no.is_none()
		&& teacher.is_none()
		&& capacity.is_none()
		&& deadline.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_offering(conn, oid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			let code = code.unwrap_or(current.code);
			let tid = tid.unwrap_or(current.tid);
			let section_no = section_no.unwrap_or(current.section_no);
			let teacher = teacher.unwrap_or(current.teacher);
			let capacity = capacity.unwrap_or(current.capacity);
			let deadline = deadline.unwrap_or_else(|| current.deadline.replace('T', " "));
			sqlx::query(
				"UPDATE offering SET code=?,tid=?,section_no=?,teacher=?,capacity=?,deadline=?
                WHERE oid=?",
			)
			.bind(&code)
			.bind(&tid)
			.bind(section_no)
			.bind(&teacher)
			.bind(capacity)
			.bind(&deadline)
			.bind(oid)
			.execute(&mut **conn)
			.await
			.map_err(map_write_error)?;
			Ok(Offering {
				oid,
				code,
				tid,
				section_no,
				teacher,
				capacity,
				deadline: to_iso_datetime(deadline),
			})
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, oid: i32) -> Result<Offering>
{
	validate_oid(oid)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_offering(conn, oid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM offering WHERE oid=?")
				.bind(oid)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn find_offering(conn: &mut MySqlConnection, oid: i32) -> Result<Option<Offering>>
{
	let row = sqlx::query(
		"SELECT oid,code,tid,section_no,teacher,capacity,
            DATE_FORMAT(deadline,'%Y-%m-%dT%H:%i:%s') AS deadline
        FROM offering WHERE oid=?",
	)
	.bind(oid)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(offering_from_row).transpose()
}

fn offering_from_row(row: &MySqlRow) -> Result<Offering>
{
	Ok(Offering {
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		tid: row.try_get("tid")?,
		section_no: row.try_get("section_no")?,
		teacher: row.try_get("teacher")?,
		capacity: row.try_get("capacity")?,
		deadline: row.try_get("deadline")?,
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

fn validate_section_no(section_no: i32) -> Result<()>
{
	if !(1..=i32::from(i16::MAX)).contains(&section_no)
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

fn validate_capacity(capacity: i32) -> Result<()>
{
	if capacity <= 0
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

fn to_iso_datetime(value: String) -> String
{
	value.replace(' ', "T")
}
