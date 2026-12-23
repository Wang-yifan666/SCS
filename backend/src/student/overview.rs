use serde::Serialize;
use sqlx::{MySqlPool, Row};

use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct CurrentTerm
{
	tid: String,
	starts: String,
	ends: String,
	opens: String,
	closes: String,
}

#[derive(Serialize)]
pub(crate) struct Overview
{
	uid: String,
	full_name: String,
	major: String,
	cohort: String,
	cohort_name: String,
	advisor: Option<String>,
	advisor_name: Option<String>,
	current_term: Option<CurrentTerm>,
}

pub(crate) async fn get(pool: &MySqlPool, user: &AuthUser) -> Result<Overview>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let row = sqlx::query(
				"SELECT uid,full_name,major,cohort,cohort_name,advisor,advisor_name,
                    tid, DATE_FORMAT(starts,'%Y-%m-%d') AS starts,
                    DATE_FORMAT(ends,'%Y-%m-%d') AS ends,
                    DATE_FORMAT(opens,'%Y-%m-%dT%H:%i:%s') AS opens,
                    DATE_FORMAT(closes,'%Y-%m-%dT%H:%i:%s') AS closes
                FROM v_my_overview",
			)
			.fetch_optional(&mut **conn)
			.await?
			.ok_or(AppError::Unauthorized)?;

			let current_term = match row.try_get::<Option<String>, _>("tid")?
			{
				Some(tid) => Some(CurrentTerm {
					tid,
					starts: row.try_get("starts")?,
					ends: row.try_get("ends")?,
					opens: row.try_get("opens")?,
					closes: row.try_get("closes")?,
				}),
				None => None,
			};

			Ok(Overview {
				uid: row.try_get("uid")?,
				full_name: row.try_get("full_name")?,
				major: row.try_get("major")?,
				cohort: row.try_get("cohort")?,
				cohort_name: row.try_get("cohort_name")?,
				advisor: row.try_get("advisor")?,
				advisor_name: row.try_get("advisor_name")?,
				current_term,
			})
		})
	})
	.await
}
