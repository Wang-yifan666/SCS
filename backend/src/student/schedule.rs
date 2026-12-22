use serde::Serialize;
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlPool, Row};

use crate::actor;
use crate::auth::AuthUser;
use crate::error::AppError;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Serialize)]
pub(crate) struct ScheduleEntry
{
	tid: String,
	oid: i32,
	code: String,
	title: String,
	teacher_name: String,
	lesson_day: String,
	period_no: i32,
	rid: String,
}

pub(crate) async fn list(pool: &MySqlPool, user: &AuthUser) -> Result<Vec<ScheduleEntry>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT s.tid,s.oid,s.code,s.title,s.teacher_name,
                    DATE_FORMAT(s.lesson_day,'%Y-%m-%d') AS lesson_day,
                    s.period_no,s.rid
                FROM v_schedule s
                JOIN v_my_courses c ON c.oid=s.oid
                ORDER BY s.lesson_day,s.period_no,s.oid",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter()
				.map(schedule_from_row)
				.collect::<Result<Vec<_>>>()
		})
	})
	.await
}

fn schedule_from_row(row: &MySqlRow) -> Result<ScheduleEntry>
{
	Ok(ScheduleEntry {
		tid: row.try_get("tid")?,
		oid: row.try_get("oid")?,
		code: row.try_get("code")?,
		title: row.try_get("title")?,
		teacher_name: row.try_get("teacher_name")?,
		lesson_day: row.try_get("lesson_day")?,
		period_no: row.try_get("period_no")?,
		rid: row.try_get("rid")?,
	})
}
