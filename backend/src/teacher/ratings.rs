use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::{Result, ensure_owned, validate_oid};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

#[derive(Serialize)]
pub(crate) struct RatingSummary
{
	tid: String,
	oid: i32,
	code: String,
	votes: i64,
	mean_stars: Option<f64>,
}

pub(crate) async fn get(pool: &MySqlPool, user: &AuthUser, oid: i32) -> Result<RatingSummary>
{
	validate_oid(oid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_owned(conn, oid).await?;
			let row = sqlx::query(
				"SELECT tid,oid,code,votes,CAST(mean_stars AS DOUBLE) AS mean_stars
                FROM v_ratings WHERE oid=?",
			)
			.bind(oid)
			.fetch_optional(&mut **conn)
			.await?
			.ok_or(AppError::Internal)?;
			rating_from_row(&row)
		})
	})
	.await
}

fn rating_from_row(row: &MySqlRow) -> Result<RatingSummary>
{
	Ok(RatingSummary {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		votes: row.try_get("votes")?,
		mean_stars: row.try_get("mean_stars")?,
	})
}
