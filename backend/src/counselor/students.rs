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
			// 先确认学生属于当前辅导员所带班级：非本班或无学籍仍返回 403。
			let advisee: Option<i32> =
				sqlx::query_scalar("SELECT 1 FROM v_advisees WHERE sid=? LIMIT 1")
					.bind(&sid)
					.fetch_optional(&mut **conn)
					.await?;
			if advisee.is_none()
			{
				return Err(AppError::Forbidden);
			}
			// 成绩明细仍只来自选课记录；本班学生没有选课/成绩时返回空数组。
			let rows = sqlx::query(
				"SELECT cid,cname,sid,full_name,tid,oid,code,title,
                    CAST(score AS DOUBLE) AS score,result_flag
                FROM v_tracking WHERE sid=? ORDER BY tid,oid",
			)
			.bind(&sid)
			.fetch_all(&mut **conn)
			.await?;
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
