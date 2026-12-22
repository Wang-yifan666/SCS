use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::{Result, ensure_class, validate_cid};
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct RankedStudent
{
	cid: String,
	tid: String,
	sid: String,
	full_name: String,
	mean_score: Option<f64>,
	fail_n: i64,
	pos: i64,
}

pub(crate) async fn ranking(
	pool: &MySqlPool,
	user: &AuthUser,
	cid: &str,
) -> Result<Vec<RankedStudent>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			let rows = sqlx::query(
				"SELECT cid,tid,sid,full_name,
                    CAST(mean_score AS DOUBLE) AS mean_score,
                    CAST(fail_n AS SIGNED) AS fail_n,
                    CAST(pos AS SIGNED) AS pos
                FROM v_ranked WHERE cid=? ORDER BY tid,pos",
			)
			.bind(&cid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(ranked_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn scholars(
	pool: &MySqlPool,
	user: &AuthUser,
	cid: &str,
) -> Result<Vec<RankedStudent>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			let rows = sqlx::query(
				"SELECT cid,tid,sid,full_name,
                    CAST(mean_score AS DOUBLE) AS mean_score,
                    CAST(fail_n AS SIGNED) AS fail_n,
                    CAST(pos AS SIGNED) AS pos
                FROM v_scholar WHERE cid=? ORDER BY tid,pos",
			)
			.bind(&cid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(ranked_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn ranked_from_row(row: &MySqlRow) -> Result<RankedStudent>
{
	Ok(RankedStudent {
		cid: row.try_get("cid")?,
		tid: row.try_get("tid")?,
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
		mean_score: row.try_get("mean_score")?,
		fail_n: row.try_get("fail_n")?,
		pos: row.try_get("pos")?,
	})
}
