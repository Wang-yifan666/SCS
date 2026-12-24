use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use crate::actor;
use crate::auth::{AuthUser, validate_uid};
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangesQuery
{
	sid: Option<String>,
	oid: Option<i32>,
}

#[derive(Serialize)]
pub(crate) struct GradeChange
{
	log_id: i64,
	sid: String,
	oid: i32,
	tid: String,
	editor: String,
	changed_at: String,
	old_score: f64,
	new_score: f64,
	reason: String,
}

#[derive(Serialize)]
pub(crate) struct Choice
{
	sid: String,
	full_name: String,
	cid: String,
	tid: String,
	oid: i32,
	code: String,
	title: String,
	chosen_at: String,
}

#[derive(Serialize)]
pub(crate) struct Saturation
{
	tid: String,
	oid: i32,
	code: String,
	title: String,
	credits: f64,
	section_no: i32,
	teacher: String,
	teacher_name: String,
	capacity: i32,
	taken: i64,
	free_seats: i64,
	fill_pct: f64,
	deadline: String,
}

#[derive(Serialize)]
pub(crate) struct Workload
{
	tid: String,
	teacher: String,
	teacher_name: String,
	courses: i64,
	sections: i64,
	periods: i64,
}

#[derive(Serialize)]
pub(crate) struct RoomUsage
{
	tid: String,
	rid: String,
	periods: i64,
}

#[derive(Serialize)]
pub(crate) struct RatingRow
{
	tid: String,
	oid: i32,
	code: String,
	votes: i64,
	mean_stars: Option<f64>,
}

pub(crate) async fn grade_changes(
	pool: &MySqlPool,
	user: &AuthUser,
	query: ChangesQuery,
) -> Result<Vec<GradeChange>>
{
	if let Some(sid) = query.sid.as_deref()
	{
		validate_uid(sid)?;
	}
	if let Some(oid) = query.oid
		&& oid <= 0
	{
		return Err(AppError::InvalidInput);
	}
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT CAST(c.log_id AS SIGNED) AS log_id,c.sid,c.oid,o.tid,c.editor,
                    DATE_FORMAT(c.changed_at,'%Y-%m-%dT%H:%i:%s') AS changed_at,
                    CAST(c.old_score AS DOUBLE) AS old_score,
                    CAST(c.new_score AS DOUBLE) AS new_score,c.reason
                FROM v_changes c
                JOIN offering o ON o.oid = c.oid
                WHERE (? IS NULL OR c.sid=?) AND (? IS NULL OR c.oid=?)
                ORDER BY c.changed_at DESC,c.log_id DESC",
			)
			.bind(query.sid.as_deref())
			.bind(query.sid.as_deref())
			.bind(query.oid)
			.bind(query.oid)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(change_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn choices(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<Choice>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT sid,full_name,cid,tid,oid,code,title,
                    DATE_FORMAT(chosen_at,'%Y-%m-%dT%H:%i:%s') AS chosen_at
                FROM v_choices ORDER BY tid,oid,sid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(choice_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn saturation(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<Saturation>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,oid,code,title,CAST(credits AS DOUBLE) AS credits,section_no,
                    teacher,teacher_name,capacity,CAST(taken AS SIGNED) AS taken,
                    CAST(free_seats AS SIGNED) AS free_seats,
                    CAST(fill_pct AS DOUBLE) AS fill_pct,
                    DATE_FORMAT(deadline,'%Y-%m-%dT%H:%i:%s') AS deadline
                FROM v_saturation ORDER BY tid,oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(saturation_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn workload(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<Workload>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,teacher,teacher_name,
                    CAST(courses AS SIGNED) AS courses,
                    CAST(sections AS SIGNED) AS sections,
                    CAST(periods AS SIGNED) AS periods
                FROM v_work ORDER BY tid,teacher",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(workload_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn room_usage(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<RoomUsage>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,rid,CAST(periods AS SIGNED) AS periods
                FROM v_room_use ORDER BY tid,rid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(room_usage_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn ratings(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<RatingRow>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,oid,code,CAST(votes AS SIGNED) AS votes,
                    CAST(mean_stars AS DOUBLE) AS mean_stars
                FROM v_ratings ORDER BY tid,oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(rating_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn change_from_row(row: &MySqlRow) -> Result<GradeChange>
{
	Ok(GradeChange {
		log_id: row.try_get("log_id")?,
		sid: row.try_get("sid")?,
		oid: row.try_get("oid")?,
		tid: row.try_get("tid")?,
		editor: row.try_get("editor")?,
		changed_at: row.try_get("changed_at")?,
		old_score: row.try_get("old_score")?,
		new_score: row.try_get("new_score")?,
		reason: row.try_get("reason")?,
	})
}

fn choice_from_row(row: &MySqlRow) -> Result<Choice>
{
	Ok(Choice {
		sid: row.try_get("sid")?,
		full_name: row.try_get("full_name")?,
		cid: row.try_get("cid")?,
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		chosen_at: row.try_get("chosen_at")?,
	})
}

fn saturation_from_row(row: &MySqlRow) -> Result<Saturation>
{
	Ok(Saturation {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		credits: row.try_get("credits")?,
		section_no: row.try_get("section_no")?,
		teacher: row.try_get("teacher")?,
		teacher_name: row.try_get("teacher_name")?,
		capacity: row.try_get("capacity")?,
		taken: row.try_get("taken")?,
		free_seats: row.try_get("free_seats")?,
		fill_pct: row.try_get("fill_pct")?,
		deadline: row.try_get("deadline")?,
	})
}

fn workload_from_row(row: &MySqlRow) -> Result<Workload>
{
	Ok(Workload {
		tid: row.try_get("tid")?,
		teacher: row.try_get("teacher")?,
		teacher_name: row.try_get("teacher_name")?,
		courses: row.try_get("courses")?,
		sections: row.try_get("sections")?,
		periods: row.try_get("periods")?,
	})
}

fn room_usage_from_row(row: &MySqlRow) -> Result<RoomUsage>
{
	Ok(RoomUsage {
		tid: row.try_get("tid")?,
		rid: row.try_get("rid")?,
		periods: row.try_get("periods")?,
	})
}

fn rating_from_row(row: &MySqlRow) -> Result<RatingRow>
{
	Ok(RatingRow {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		votes: row.try_get("votes")?,
		mean_stars: row.try_get("mean_stars")?,
	})
}
