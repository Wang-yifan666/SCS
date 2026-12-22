use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::{Result, ensure_owned, validate_oid};
use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;


#[derive(Serialize)]
pub(crate) struct GradeStats
{
	tid: String,
	oid: i32,
	title: String,
	graded: i64,
	mean_score: Option<f64>,
	highest: Option<f64>,
	lowest: Option<f64>,
	pass_pct: Option<f64>,
	b90: i64,
	b80: i64,
	b70: i64,
	b60: i64,
	fail_n: i64,
}

pub(crate) async fn get(pool: &MySqlPool, user: &AuthUser, oid: i32) -> Result<GradeStats>
{
	validate_oid(oid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_owned(conn, oid).await?;
			let row = sqlx::query(
				"SELECT tid,oid,title,graded,
                    CAST(mean_score AS DOUBLE) AS mean_score,
                    CAST(highest AS DOUBLE) AS highest,
                    CAST(lowest AS DOUBLE) AS lowest,
                    CAST(pass_pct AS DOUBLE) AS pass_pct,
                    b90,b80,b70,b60,fail_n
                FROM v_grade_stats WHERE oid=?",
			)
			.bind(oid)
			.fetch_optional(&mut **conn)
			.await?
			.ok_or(AppError::Internal)?;
			stats_from_row(&row)
		})
	})
	.await
}

fn stats_from_row(row: &MySqlRow) -> Result<GradeStats>
{
	Ok(GradeStats {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		title: row.try_get("title")?,
		graded: row.try_get("graded")?,
		mean_score: row.try_get("mean_score")?,
		highest: row.try_get("highest")?,
		lowest: row.try_get("lowest")?,
		pass_pct: row.try_get("pass_pct")?,
		b90: row.try_get("b90")?,
		b80: row.try_get("b80")?,
		b70: row.try_get("b70")?,
		b60: row.try_get("b60")?,
		fail_n: row.try_get("fail_n")?,
	})
}
