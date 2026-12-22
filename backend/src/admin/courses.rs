use serde::{Deserialize, Serialize};
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::validate_text;
use crate::actor;
use crate::auth::AuthUser;
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct Course
{
	code: String,
	title: String,
	credits: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	code: String,
	title: String,
	credits: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	title: Option<String>,
	credits: Option<f64>,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Course>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT code,title,CAST(credits AS DOUBLE) AS credits
                FROM course ORDER BY code",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(course_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Course>
{
	let code = validate_text(&input.code, 16)?;
	let title = validate_text(&input.title, 80)?;
	validate_credits(input.credits)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let result = sqlx::query("CALL sp_course('ADD', ?, ?, ?)")
				.bind(&code)
				.bind(&title)
				.bind(input.credits)
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				if let sqlx::Error::Database(database) = &error
					&& database.is_unique_violation()
				{
					return Err(AppError::DuplicateCourse);
				}
				return Err(from_database(error));
			}
			find_course(conn, &code)
				.await?
				.ok_or(AppError::CourseNotFound)
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	code: &str,
	input: Update,
) -> Result<Course>
{
	let code = validate_text(code, 16)?;
	let title = input
		.title
		.as_deref()
		.map(|title| validate_text(title, 80))
		.transpose()?;
	let credits = input.credits.map(validate_credits).transpose()?;
	if title.is_none() && credits.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_course(conn, &code)
				.await?
				.ok_or(AppError::CourseNotFound)?;
			let title = title.unwrap_or(current.title);
			let credits = credits.unwrap_or(current.credits);
			if let Err(error) = sqlx::query("CALL sp_course('EDIT', ?, ?, ?)")
				.bind(&code)
				.bind(&title)
				.bind(credits)
				.execute(&mut **conn)
				.await
			{
				return Err(from_database(error));
			}
			find_course(conn, &code)
				.await?
				.ok_or(AppError::CourseNotFound)
		})
	})
	.await
}

pub(crate) async fn delete(pool: &MySqlPool, admin: &AuthUser, code: &str) -> Result<Course>
{
	let code = validate_text(code, 16)?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_course(conn, &code)
				.await?
				.ok_or(AppError::CourseNotFound)?;
			let result = sqlx::query("CALL sp_course('DEL', ?, ?, ?)")
				.bind(&code)
				.bind(&current.title)
				.bind(current.credits)
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				if let sqlx::Error::Database(database) = &error
					&& database.is_foreign_key_violation()
				{
					return Err(AppError::CourseInUse);
				}
				return Err(from_database(error));
			}
			Ok(current)
		})
	})
	.await
}

fn validate_credits(credits: f64) -> Result<f64>
{
	if !credits.is_finite()
		|| credits <= 0.0
		|| credits > 999.9
		|| ((credits * 10.0).round() - credits * 10.0).abs() > 1e-9
	{
		return Err(AppError::InvalidInput);
	}
	Ok(credits)
}

async fn find_course(conn: &mut MySqlConnection, code: &str) -> Result<Option<Course>>
{
	let row =
		sqlx::query("SELECT code,title,CAST(credits AS DOUBLE) AS credits FROM course WHERE code=?")
			.bind(code)
			.fetch_optional(&mut *conn)
			.await?;
	row.as_ref().map(course_from_row).transpose()
}

fn course_from_row(row: &sqlx::mysql::MySqlRow) -> Result<Course>
{
	Ok(Course {
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		credits: row.try_get("credits")?,
	})
}

#[cfg(test)]
mod tests
{
	use super::*;

	#[test]
	fn credits_must_be_positive_single_decimal_and_fit_column()
	{
		assert_eq!(validate_credits(3.5).unwrap(), 3.5);
		assert!(validate_credits(0.0).is_err());
		assert!(validate_credits(-1.0).is_err());
		assert!(validate_credits(3.25).is_err());
		assert!(validate_credits(1000.0).is_err());
		assert!(validate_credits(f64::NAN).is_err());
	}
}
