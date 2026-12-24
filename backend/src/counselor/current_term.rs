use serde::Serialize;
use sqlx::{MySqlPool, Row};

use super::Result;
use crate::actor;
use crate::auth::AuthUser;

#[derive(Serialize)]
pub(crate) struct CurrentTerm
{
	tid: String,
	starts: String,
	ends: String,
	opens: String,
	closes: String,
}

pub(crate) async fn get(pool: &MySqlPool, user: &AuthUser) -> Result<Option<CurrentTerm>>
{
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let row = sqlx::query(
				"SELECT tid,
                    DATE_FORMAT(starts,'%Y-%m-%d') AS starts,
                    DATE_FORMAT(ends,'%Y-%m-%d') AS ends,
                    DATE_FORMAT(opens,'%Y-%m-%dT%H:%i:%s') AS opens,
                    DATE_FORMAT(closes,'%Y-%m-%dT%H:%i:%s') AS closes
                FROM v_current_term",
			)
			.fetch_optional(&mut **conn)
			.await?;

			match row
			{
				Some(row) => Ok(Some(CurrentTerm {
					tid: row.try_get("tid")?,
					starts: row.try_get("starts")?,
					ends: row.try_get("ends")?,
					opens: row.try_get("opens")?,
					closes: row.try_get("closes")?,
				})),
				None => Ok(None),
			}
		})
	})
	.await
}
