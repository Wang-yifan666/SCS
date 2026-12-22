use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::{Result, ensure_class, validate_cid};
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct ClassStat
{
	cid: String,
	tid: String,
	graded: i64,
	mean_score: Option<f64>,
	pass_pct: Option<f64>,
}

#[derive(Serialize)]
pub(crate) struct TermStat
{
	cid: String,
	tid: String,
	sid: String,
	full_name: String,
	selected_n: i64,
	graded: i64,
	mean_score: Option<f64>,
	fail_n: i64,
}

#[derive(Serialize)]
pub(crate) struct TopCourse
{
	cid: String,
	tid: String,
	code: String,
	title: String,
	fail_students: i64,
	pos: i64,
}

pub(crate) async fn class_stats(
	pool: &MySqlPool,
	user: &AuthUser,
	cid: &str,
) -> Result<Vec<ClassStat>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			let rows = sqlx::query(
				"SELECT cid,tid,CAST(graded AS SIGNED) AS graded,
                    CAST(mean_score AS DOUBLE) AS mean_score,
                    CAST(pass_pct AS DOUBLE) AS pass_pct
                FROM v_class_stats WHERE cid=? ORDER BY tid",
			)
			.bind(&cid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(class_stat_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn term_stats(pool: &MySqlPool, user: &AuthUser, cid: &str)
-> Result<Vec<TermStat>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			query_term_stats(conn, &cid, TermSource::All).await
		})
	})
	.await
}

pub(crate) async fn warnings(pool: &MySqlPool, user: &AuthUser, cid: &str) -> Result<Vec<TermStat>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			query_term_stats(conn, &cid, TermSource::Warnings).await
		})
	})
	.await
}

pub(crate) async fn focus(pool: &MySqlPool, user: &AuthUser, cid: &str) -> Result<Vec<TermStat>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			query_term_stats(conn, &cid, TermSource::Focus).await
		})
	})
	.await
}

enum TermSource
{
	All,
	Warnings,
	Focus,
}

async fn query_term_stats(
	conn: &mut MySqlConnection,
	cid: &str,
	source: TermSource,
) -> Result<Vec<TermStat>>
{
	// SQLx 0.9 要求 SQL 是字面量，因此按来源分支，不拼接视图名。
	let rows = match source
	{
		TermSource::All =>
		{
			sqlx::query(
				"SELECT cid,tid,sid,full_name,
                CAST(selected_n AS SIGNED) AS selected_n,
                CAST(graded AS SIGNED) AS graded,
                CAST(mean_score AS DOUBLE) AS mean_score,
                CAST(fail_n AS SIGNED) AS fail_n
            FROM v_term_stats WHERE cid=? ORDER BY tid,sid",
			)
			.bind(cid)
			.fetch_all(&mut *conn)
			.await?
		}
		TermSource::Warnings =>
		{
			sqlx::query(
				"SELECT cid,tid,sid,full_name,
                CAST(selected_n AS SIGNED) AS selected_n,
                CAST(graded AS SIGNED) AS graded,
                CAST(mean_score AS DOUBLE) AS mean_score,
                CAST(fail_n AS SIGNED) AS fail_n
            FROM v_warning WHERE cid=? ORDER BY tid,sid",
			)
			.bind(cid)
			.fetch_all(&mut *conn)
			.await?
		}
		TermSource::Focus =>
		{
			sqlx::query(
				"SELECT cid,tid,sid,full_name,
                CAST(selected_n AS SIGNED) AS selected_n,
                CAST(graded AS SIGNED) AS graded,
                CAST(mean_score AS DOUBLE) AS mean_score,
                CAST(fail_n AS SIGNED) AS fail_n
            FROM v_focus WHERE cid=? ORDER BY tid,sid",
			)
			.bind(cid)
			.fetch_all(&mut *conn)
			.await?
		}
	};
	rows.iter()
		.map(term_stat_from_row)
		.collect::<Result<Vec<_>>>()
}

pub(crate) async fn top_courses(
	pool: &MySqlPool,
	user: &AuthUser,
	cid: &str,
) -> Result<Vec<TopCourse>>
{
	let cid = validate_cid(cid)?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			ensure_class(conn, &cid).await?;
			let rows = sqlx::query(
				"SELECT cid,tid,code,title,
                    CAST(fail_students AS SIGNED) AS fail_students,
                    CAST(pos AS SIGNED) AS pos
                FROM v_top5 WHERE cid=? ORDER BY tid,pos",
			)
			.bind(&cid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(top_course_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn class_stat_from_row(row: &MySqlRow) -> Result<ClassStat>
{
	Ok(ClassStat {
		cid: row.try_get("cid")?,
		tid: row.try_get("tid")?,
		graded: row.try_get("graded")?,
		mean_score: row.try_get("mean_score")?,
		pass_pct: row.try_get("pass_pct")?,
	})
}

fn term_stat_from_row(row: &MySqlRow) -> Result<TermStat>
{
	Ok(TermStat {
		cid: row.try_get("cid")?,
		tid: row.try_get("tid")?,
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
		selected_n: row.try_get("selected_n")?,
		graded: row.try_get("graded")?,
		mean_score: row.try_get("mean_score")?,
		fail_n: row.try_get("fail_n")?,
	})
}

fn top_course_from_row(row: &MySqlRow) -> Result<TopCourse>
{
	Ok(TopCourse {
		cid: row.try_get("cid")?,
		tid: row.try_get("tid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		fail_students: row.try_get("fail_students")?,
		pos: row.try_get("pos")?,
	})
}
