use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::Result;
use crate::actor;
use crate::auth::{AuthUser, validate_uid};
use crate::error::AppError;

#[derive(Serialize)]
pub(crate) struct StudentGrade
{
	cid: String,
	cname: String,
	sid: String,
	full_name: String,
	tid: String,
	oid: i32,
	code: String,
	title: String,
	score: Option<f64>,
	result_flag: String,
}

pub(crate) async fn grades(pool: &MySqlPool, user: &AuthUser, sid: &str)
-> Result<Vec<StudentGrade>>
{
	validate_uid(sid)?;
	let sid = sid.to_owned();
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT cid,cname,sid,full_name,tid,oid,code,title,
                    CAST(score AS DOUBLE) AS score,result_flag
                FROM v_tracking WHERE sid=? ORDER BY tid,oid",
			)
			.bind(&sid)
			.fetch_all(&mut **conn)
			.await?;
			if rows.is_empty()
			{
				return Err(AppError::Forbidden);
			}
			rows.iter().map(grade_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn grade_from_row(row: &MySqlRow) -> Result<StudentGrade>
{
	Ok(StudentGrade {
		cid: row.try_get("cid")?,
		cname: row.try_get("cname")?,
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		score: row.try_get("score")?,
		result_flag: row.try_get("result_flag")?,
	})
}
