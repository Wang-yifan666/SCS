use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use super::Result;
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct TeacherOffering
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
	is_current: bool,
}

pub(crate) async fn list(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<TeacherOffering>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT tid,oid,code,title,CAST(credits AS DOUBLE) AS credits,section_no,
                    teacher,teacher_name,capacity,taken,free_seats,
                    CAST(fill_pct AS DOUBLE) AS fill_pct,
                    DATE_FORMAT(deadline,'%Y-%m-%dT%H:%i:%s') AS deadline,
                    is_current
                FROM v_teacher_courses ORDER BY tid,oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(offering_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn offering_from_row(row: &MySqlRow) -> Result<TeacherOffering>
{
	Ok(TeacherOffering {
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
		is_current: row.try_get::<i64, _>("is_current")? != 0,
	})
}
