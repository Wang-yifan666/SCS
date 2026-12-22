use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_date, validate_datetime, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Term
{
	tid: String,
	starts: String,
	ends: String,
	opens: String,
	closes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	tid: String,
	starts: String,
	ends: String,
	opens: String,
	closes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	starts: Option<String>,
	ends: Option<String>,
	opens: Option<String>,
	closes: Option<String>,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Term>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,DATE_FORMAT(starts,'%Y-%m-%d') AS starts,
                    DATE_FORMAT(ends,'%Y-%m-%d') AS ends,
                    DATE_FORMAT(opens,'%Y-%m-%dT%H:%i:%s') AS opens,
                    DATE_FORMAT(closes,'%Y-%m-%dT%H:%i:%s') AS closes
                FROM term ORDER BY tid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(term_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Term>
{
	let tid = validate_text(&input.tid, 12)?;
	let starts = validate_date(&input.starts)?;
	let ends = validate_date(&input.ends)?;
	let opens = validate_datetime(&input.opens)?;
	let closes = validate_datetime(&input.closes)?;
	validate_window(&starts, &ends, &opens, &closes)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query("INSERT INTO term(tid,starts,ends,opens,closes) VALUES(?,?,?,?,?)")
				.bind(&tid)
				.bind(&starts)
				.bind(&ends)
				.bind(&opens)
				.bind(&closes)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Term {
				tid,
				starts,
				ends,
				opens: to_iso_datetime(opens),
				closes: to_iso_datetime(closes),
			})
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	tid: &str,
	input: Update,
) -> Result<Term>
{
	let tid = validate_text(tid, 12)?;
	let starts = input.starts.as_deref().map(validate_date).transpose()?;
	let ends = input.ends.as_deref().map(validate_date).transpose()?;
	let opens = input.opens.as_deref().map(validate_datetime).transpose()?;
	let closes = input.closes.as_deref().map(validate_datetime).transpose()?;
	if starts.is_none() && ends.is_none() && opens.is_none() && closes.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_term(conn, &tid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			let starts = starts.unwrap_or(current.starts);
			let ends = ends.unwrap_or(current.ends);
			let opens = opens.unwrap_or_else(|| current.opens.replace('T', " "));
			let closes = closes.unwrap_or_else(|| current.closes.replace('T', " "));
			validate_window(&starts, &ends, &opens, &closes)?;
			sqlx::query("UPDATE term SET starts=?,ends=?,opens=?,closes=? WHERE tid=?")
				.bind(&starts)
				.bind(&ends)
				.bind(&opens)
				.bind(&closes)
				.bind(&tid)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Term {
				tid,
				starts,
				ends,
				opens: to_iso_datetime(opens),
				closes: to_iso_datetime(closes),
			})
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, tid: &str) -> Result<Term>
{
	let tid = validate_text(tid, 12)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_term(conn, &tid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM term WHERE tid=?")
				.bind(&tid)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

async fn find_term(conn: &mut MySqlConnection, tid: &str) -> Result<Option<Term>>
{
	let row = sqlx::query(
		"SELECT tid,DATE_FORMAT(starts,'%Y-%m-%d') AS starts,
            DATE_FORMAT(ends,'%Y-%m-%d') AS ends,
            DATE_FORMAT(opens,'%Y-%m-%dT%H:%i:%s') AS opens,
            DATE_FORMAT(closes,'%Y-%m-%dT%H:%i:%s') AS closes
        FROM term WHERE tid=?",
	)
	.bind(tid)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(term_from_row).transpose()
}

fn term_from_row(row: &MySqlRow) -> Result<Term>
{
	Ok(Term {
		tid: row.try_get("tid")?,
		starts: row.try_get("starts")?,
		ends: row.try_get("ends")?,
		opens: row.try_get("opens")?,
		closes: row.try_get("closes")?,
	})
}

fn validate_window(starts: &str, ends: &str, opens: &str, closes: &str) -> Result<()>
{
	if starts > ends || opens >= closes || &closes[..10] > ends
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

fn to_iso_datetime(value: String) -> String
{
	value.replace(' ', "T")
}
