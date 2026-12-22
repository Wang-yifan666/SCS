use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use crate::actor;
use crate::auth::AuthUser;
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct MyCourse
{
	tid: String,
	oid: i32,
	code: String,
	title: String,
	credits: f64,
	teacher_name: String,
	chosen_at: String,
	score: Option<f64>,
	stars: Option<i32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Enroll
{
	pub(crate) oid: i32,
}

pub(crate) async fn list(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<MyCourse>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,oid,code,title,CAST(credits AS DOUBLE) AS credits,teacher_name,
                    DATE_FORMAT(chosen_at,'%Y-%m-%dT%H:%i:%s') AS chosen_at,
                    CAST(score AS DOUBLE) AS score,stars
                FROM v_my_courses ORDER BY tid,oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(course_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn enroll(pool: &MySqlPool, user: &AuthUser, oid: i32) -> Result<MyCourse>
{
	validate_oid(oid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			if let Err(error) = sqlx::query("CALL sp_choose(?, 1)")
				.bind(oid)
				.execute(&mut **conn)
				.await
			{
				return Err(map_choose_error(error));
			}
			find_course(conn, oid).await?.ok_or(AppError::Internal)
		})
	})
	.await
}

pub(crate) async fn drop(pool: &MySqlPool, user: &AuthUser, oid: i32) -> Result<MyCourse>
{
	validate_oid(oid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let course = find_course(conn, oid).await?;
			if let Err(error) = sqlx::query("CALL sp_choose(?, 0)")
				.bind(oid)
				.execute(&mut **conn)
				.await
			{
				return Err(map_choose_error(error));
			}
			course.ok_or(AppError::Internal)
		})
	})
	.await
}

async fn find_course(conn: &mut MySqlConnection, oid: i32) -> Result<Option<MyCourse>>
{
	let row = sqlx::query(
		"SELECT tid,oid,code,title,CAST(credits AS DOUBLE) AS credits,teacher_name,
            DATE_FORMAT(chosen_at,'%Y-%m-%dT%H:%i:%s') AS chosen_at,
            CAST(score AS DOUBLE) AS score,stars
        FROM v_my_courses WHERE oid=?",
	)
	.bind(oid)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(course_from_row).transpose()
}

fn course_from_row(row: &MySqlRow) -> Result<MyCourse>
{
	Ok(MyCourse {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		credits: row.try_get("credits")?,
		teacher_name: row.try_get("teacher_name")?,
		chosen_at: row.try_get("chosen_at")?,
		score: row.try_get("score")?,
		stars: row.try_get("stars")?,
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

fn map_choose_error(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
		&& database.is_unique_violation()
	{
		return AppError::EnrollmentDuplicate;
	}
	if let sqlx::Error::Database(database) = &error
		&& database.is_foreign_key_violation()
	{
		return AppError::EnrollmentUnavailable;
	}
	from_database(error)
}
