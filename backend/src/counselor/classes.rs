use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::{Result, ensure_class, validate_cid};
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct ClassSummary
{
	cid: String,
	cname: String,
	students: i64,
}

#[derive(Serialize)]
pub(crate) struct ClassStudent
{
	cid: String,
	cname: String,
	sid: String,
	full_name: String,
}

pub(crate) async fn list_classes(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<ClassSummary>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			// v_advisees 包含全部在籍学生；空班级返回一行 sid 为 NULL 的记录，
			// COUNT(sid) 忽略 NULL，因此空班级显示 0 人而不会被漏掉。
			let rows = sqlx::query(
				"SELECT cid,cname,CAST(COUNT(sid) AS SIGNED) AS students
                FROM v_advisees GROUP BY cid,cname ORDER BY cid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(class_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn list_students(
	pool: &MySqlPool,
	user: &AuthUser,
	cid: &str,
) -> Result<Vec<ClassStudent>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			// sid IS NOT NULL 过滤掉空班级的占位行；本班未选课学生仍会列出。
			let rows = sqlx::query(
				"SELECT cid,cname,sid,full_name
                FROM v_advisees WHERE cid=? AND sid IS NOT NULL ORDER BY sid",
			)
			.bind(&cid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(student_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn class_from_row(row: &MySqlRow) -> Result<ClassSummary>
{
	Ok(ClassSummary {
		cid: row.try_get("cid")?,
		cname: row.try_get("cname")?,
		students: row.try_get("students")?,
	})
}

fn student_from_row(row: &MySqlRow) -> Result<ClassStudent>
{
	Ok(ClassStudent {
		cid: row.try_get("cid")?,
		cname: row.try_get("cname")?,
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
	})
}
