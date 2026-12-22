use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{map_delete_error, map_write_error, validate_text};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Room
{
	rid: String,
	seats: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	rid: String,
	seats: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	seats: i32,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Room>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query("SELECT rid,seats FROM room ORDER BY rid")
				.fetch_all(&mut **conn)
				.await?;
			rows.iter().map(room_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Room>
{
	let rid = validate_text(&input.rid, 20)?;
	validate_seats(input.seats)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			sqlx::query("INSERT INTO room(rid,seats) VALUES(?,?)")
				.bind(&rid)
				.bind(input.seats)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Room {
				rid,
				seats: input.seats,
			})
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	rid: &str,
	input: Update,
) -> Result<Room>
{
	let rid = validate_text(rid, 20)?;
	validate_seats(input.seats)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			if find_room(conn, &rid).await?.is_none()
			{
				return Err(AppError::RecordNotFound);
			}
			sqlx::query("UPDATE room SET seats=? WHERE rid=?")
				.bind(input.seats)
				.bind(&rid)
				.execute(&mut **conn)
				.await
				.map_err(map_write_error)?;
			Ok(Room {
				rid,
				seats: input.seats,
			})
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, rid: &str) -> Result<Room>
{
	let rid = validate_text(rid, 20)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_room(conn, &rid)
				.await?
				.ok_or(AppError::RecordNotFound)?;
			sqlx::query("DELETE FROM room WHERE rid=?")
				.bind(&rid)
				.execute(&mut **conn)
				.await
				.map_err(map_delete_error)?;
			Ok(current)
		})
	})
	.await
}

fn validate_seats(seats: i32) -> Result<()>
{
	if seats <= 0
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

async fn find_room(conn: &mut MySqlConnection, rid: &str) -> Result<Option<Room>>
{
	let row = sqlx::query("SELECT rid,seats FROM room WHERE rid=?")
		.bind(rid)
		.fetch_optional(&mut *conn)
		.await?;
	row.as_ref().map(room_from_row).transpose()
}

fn room_from_row(row: &MySqlRow) -> Result<Room>
{
	Ok(Room {
		rid: row.try_get("rid")?,
		seats: row.try_get("seats")?,
	})
}
