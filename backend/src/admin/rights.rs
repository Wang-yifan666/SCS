use serde::{Deserialize, Serialize};
use sqlx::Row;
use sqlx::{MySqlPool, mysql::MySqlRow};

use crate::actor;
use crate::auth::{AuthUser, validate_uid};
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Resource
{
	Stu,
	Tea,
	Adv,
	Course,
}

impl Resource
{
	fn code(self) -> &'static str
	{
		match self
		{
			Self::Stu => "STU",
			Self::Tea => "TEA",
			Self::Adv => "ADV",
			Self::Course => "COURSE",
		}
	}

	fn from_code(code: &str) -> Option<Self>
	{
		match code
		{
			"STU" => Some(Self::Stu),
			"TEA" => Some(Self::Tea),
			"ADV" => Some(Self::Adv),
			"COURSE" => Some(Self::Course),
			_ => None,
		}
	}
}

#[derive(Serialize)]
pub(crate) struct Right
{
	admin_id: String,
	resource_type: Resource,
	can_add: bool,
	can_edit: bool,
	can_del: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetInput
{
	can_add: bool,
	can_edit: bool,
	can_del: bool,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser) -> Result<Vec<Right>>
{
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let rows = sqlx::query(
				"SELECT admin_id,resource_type,can_add,can_edit,can_del
                FROM v_rights ORDER BY admin_id,resource_type",
			)
			.fetch_all(&mut **conn)
			.await?;
			rows.iter().map(right_from_row).collect::<Result<Vec<_>>>()
		})
	})
	.await
}

pub(crate) async fn set(
	pool: &MySqlPool,
	admin: &AuthUser,
	target_id: &str,
	resource: Resource,
	input: SetInput,
) -> Result<Right>
{
	validate_uid(target_id)?;
	let target_id = target_id.to_owned();
	let resource_code = resource.code();
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			if let Err(error) = sqlx::query("CALL sp_right(?, ?, ?, ?, ?)")
				.bind(&target_id)
				.bind(resource_code)
				.bind(input.can_add)
				.bind(input.can_edit)
				.bind(input.can_del)
				.execute(&mut **conn)
				.await
			{
				return Err(from_database(error));
			}
			let row = sqlx::query(
				"SELECT admin_id,resource_type,can_add,can_edit,can_del
                FROM v_rights WHERE admin_id=? AND resource_type=?",
			)
			.bind(&target_id)
			.bind(resource_code)
			.fetch_optional(&mut **conn)
			.await?
			.ok_or(AppError::Internal)?;
			right_from_row(&row)
		})
	})
	.await
}

fn right_from_row(row: &MySqlRow) -> Result<Right>
{
	Ok(Right {
		admin_id: row.try_get("admin_id")?,
		resource_type: Resource::from_code(row.try_get::<&str, _>("resource_type")?)
			.ok_or(AppError::Internal)?,
		can_add: row.try_get("can_add")?,
		can_edit: row.try_get("can_edit")?,
		can_del: row.try_get("can_del")?,
	})
}
