use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{Result, ensure_owned, validate_oid};
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct RosterEntry
{
	tid: String,
	oid: i32,
	title: String,
	sid: String,
	full_name: String,
	cid: String,
	score: Option<f64>,
}

pub(crate) async fn list(pool: &MySqlPool, user: &AuthUser, oid: i32) -> Result<Vec<RosterEntry>>
{
	validate_oid(oid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_owned(conn, oid).await?;
			let rows = sqlx::query(
				"SELECT tid,oid,title,sid,full_name,cid,CAST(score AS DOUBLE) AS score
                FROM v_roster WHERE oid=? ORDER BY sid",
			)
			.bind(oid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(roster_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(super) async fn find_entry(
	conn: &mut MySqlConnection,
	oid: i32,
	sid: &str,
) -> Result<Option<RosterEntry>>
{
	let row = sqlx::query(
		"SELECT tid,oid,title,sid,full_name,cid,CAST(score AS DOUBLE) AS score
        FROM v_roster WHERE oid=? AND sid=?",
	)
	.bind(oid)
	.bind(sid)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(roster_from_row).transpose()
}

fn roster_from_row(row: &MySqlRow) -> Result<RosterEntry>
{
	Ok(RosterEntry {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		title: row.try_get("title")?,
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
		cid: row.try_get("cid")?,
		score: row.try_get("score")?,
	})
}
