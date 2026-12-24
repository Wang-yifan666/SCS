use serde::Deserialize;
use sqlx::MySqlPool;

use super::roster::{RosterEntry, find_entry};
use super::{Result, validate_oid};
use crate::actor;
use crate::auth::{AuthUser, validate_uid};
use crate::error::{AppError, from_database};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	score: f64,
	reason: Option<String>,
}

pub(crate) async fn update(
	pool: &MySqlPool,
	user: &AuthUser,
	oid: i32,
	sid: &str,
	input: Update,
) -> Result<RosterEntry>
{
	validate_oid(oid)?;
	validate_uid(sid)?;
	validate_score(input.score)?;
	let reason = normalize_reason(input.reason)?;
	let sid = sid.to_owned();
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let open: Option<bool> = sqlx::query_scalar(
				"SELECT (NOW() <= deadline) AS is_open FROM v_teacher_courses WHERE oid=?",
			)
			.bind(oid)
			.fetch_optional(&mut **conn)
			.await?;
			match open
			{
				None => return Err(AppError::Forbidden),
				Some(false) => return Err(AppError::GradeWindowClosed),
				Some(true) =>
				{}
			}
			let current: Option<Option<f64>> = sqlx::query_scalar(
				"SELECT CAST(score AS DOUBLE) FROM v_roster WHERE oid=? AND sid=?",
			)
			.bind(oid)
			.bind(&sid)
			.fetch_optional(&mut **conn)
			.await?;
			let Some(current) = current
			else
			{
				return Err(AppError::NotEnrolled);
			};
			if current.is_some_and(|score| (score - input.score).abs() > 0.000_1) && reason.is_none()
			{
				return Err(AppError::GradeReasonRequired);
			}
			if let Err(error) = sqlx::query("CALL sp_grade(?, ?, ?, ?)")
				.bind(oid)
				.bind(&sid)
				.bind(input.score)
				.bind(reason.as_deref().unwrap_or(""))
				.execute(&mut **conn)
				.await
			{
				if let sqlx::Error::Database(database) = &error
					&& database.is_check_violation()
				{
					return Err(AppError::InvalidInput);
				}
				return Err(from_database(error));
			}
			find_entry(conn, oid, &sid)
				.await?
				.ok_or(AppError::NotEnrolled)
		})
	})
	.await
}

fn validate_score(score: f64) -> Result<()>
{
	if !score.is_finite()
		|| !(0.0..=100.0).contains(&score)
		|| ((score * 100.0).round() - score * 100.0).abs() > 1e-7
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

fn normalize_reason(reason: Option<String>) -> Result<Option<String>>
{
	match reason
	{
		None => Ok(None),
		Some(reason) =>
		{
			let reason = reason.trim();
			if reason.is_empty()
			{
				Ok(None)
			}
			else if reason.chars().count() > 200 || reason.chars().any(char::is_control)
			{
				Err(AppError::InvalidInput)
			}
			else
			{
				Ok(Some(reason.to_owned()))
			}
		}
	}
}

#[cfg(test)]
mod tests
{
	use super::*;

	#[test]
	fn score_validation_accepts_two_decimals()
	{
		assert!(validate_score(0.0).is_ok());
		assert!(validate_score(100.0).is_ok());
		assert!(validate_score(88.5).is_ok());
		assert!(validate_score(88.55).is_ok());
		assert!(validate_score(-0.1).is_err());
		assert!(validate_score(100.1).is_err());
		assert!(validate_score(88.555).is_err());
		assert!(validate_score(f64::NAN).is_err());
	}
}
