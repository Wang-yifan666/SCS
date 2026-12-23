use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlRow;
use sqlx::{MySqlConnection, MySqlPool, Row};

use super::validate_text;
use crate::actor;
use crate::auth::{
	AuthUser, Role, Status, initial_password, password as password_policy, validate_uid,
};
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Filter
{
	page: u32,
	page_size: u32,
	kind: Option<Role>,
	state: Option<Status>,
	q: Option<String>,
}

impl Default for Filter
{
	fn default() -> Self
	{
		Self {
			page: 1,
			page_size: 20,
			kind: None,
			state: None,
			q: None,
		}
	}
}

impl Filter
{
	fn validate(&self) -> Result<()>
	{
		if self.page == 0
			|| !(1..=100).contains(&self.page_size)
			|| self
				.q
				.as_ref()
				.is_some_and(|q| q.chars().count() > 100 || q.chars().any(char::is_control))
		{
			return Err(AppError::InvalidInput);
		}
		Ok(())
	}

	fn offset(&self) -> u64
	{
		u64::from(self.page - 1) * u64::from(self.page_size)
	}
}

#[derive(Serialize)]
pub(crate) struct Person
{
	uid: String,
	full_name: String,
	kind: Role,
	state: Status,
	reviewer: Option<String>,
	reviewed_at: Option<String>,
	cid: Option<String>,
	must_change_password: bool,
}

#[derive(Serialize)]
pub(crate) struct Page
{
	items: Vec<Person>,
	total: u64,
	page: u32,
	page_size: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Create
{
	uid: String,
	full_name: String,
	kind: Role,
	cid: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	full_name: Option<String>,
	cid: Option<String>,
}

pub(crate) async fn list(pool: &MySqlPool, admin: &AuthUser, filter: Filter) -> Result<Page>
{
	filter.validate()?;
	let page = filter.page;
	let page_size = filter.page_size;
	let offset = filter.offset();
	let kind = filter.kind.map(Role::code);
	let state = filter.state.map(Status::code);
	let q = filter.q.unwrap_or_default();
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let total: i64 = sqlx::query_scalar(
				"SELECT COUNT(*) FROM v_people
                WHERE (? IS NULL OR kind=?) AND (? IS NULL OR state=?)
                AND (LOCATE(?,uid)>0 OR LOCATE(?,full_name)>0)",
			)
			.bind(kind)
			.bind(kind)
			.bind(state)
			.bind(state)
			.bind(&q)
			.bind(&q)
			.fetch_one(&mut **conn)
			.await?;
			let rows = sqlx::query(
				"SELECT uid,full_name,kind,state,reviewer,
                    DATE_FORMAT(reviewed_at,'%Y-%m-%dT%H:%i:%s') AS reviewed_at,cid,
                    must_change_password
                FROM v_people
                WHERE (? IS NULL OR kind=?) AND (? IS NULL OR state=?)
                AND (LOCATE(?,uid)>0 OR LOCATE(?,full_name)>0)
                ORDER BY uid LIMIT ? OFFSET ?",
			)
			.bind(kind)
			.bind(kind)
			.bind(state)
			.bind(state)
			.bind(&q)
			.bind(&q)
			.bind(page_size)
			.bind(offset)
			.fetch_all(&mut **conn)
			.await?;
			let items = rows
				.iter()
				.map(person_from_row)
				.collect::<Result<Vec<_>>>()?;
			Ok(Page {
				items,
				total: total.try_into().map_err(|_| AppError::Internal)?,
				page,
				page_size,
			})
		})
	})
	.await
}

pub(crate) async fn add(pool: &MySqlPool, admin: &AuthUser, input: Create) -> Result<Person>
{
	validate_uid(&input.uid)?;
	if input.kind == Role::Adm
	{
		return Err(AppError::InvalidInput);
	}
	let full_name = validate_text(&input.full_name, 40)?;
	let cid = match (input.kind, input.cid)
	{
		(Role::Stu, Some(cid)) => Some(validate_text(&cid, 12)?),
		(Role::Stu, None) | (_, Some(_)) => return Err(AppError::InvalidInput),
		(_, None) => None,
	};
	let uid = input.uid;
	let kind = input.kind;
	let pwd_hash = password_policy::hash_initial(initial_password(&uid)).await?;
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			if let (Role::Stu, Some(cid)) = (kind, cid.as_deref())
			{
				ensure_cohort(conn, cid).await?;
			}
			let result = sqlx::query("CALL sp_person('ADD', ?, ?, ?, ?, ?)")
				.bind(&uid)
				.bind(kind.code())
				.bind(&full_name)
				.bind(cid.as_deref())
				.bind(pwd_hash)
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				return Err(map_person_error(error));
			}
			find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)
		})
	})
	.await
}

pub(crate) async fn update(
	pool: &MySqlPool,
	admin: &AuthUser,
	uid: &str,
	input: Update,
) -> Result<Person>
{
	validate_uid(uid)?;
	let full_name = input
		.full_name
		.as_deref()
		.map(|name| validate_text(name, 40))
		.transpose()?;
	let new_cid = input
		.cid
		.as_deref()
		.map(|cid| validate_text(cid, 12))
		.transpose()?;
	if full_name.is_none() && new_cid.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	let uid = uid.to_owned();
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)?;
			if current.kind == Role::Adm
			{
				return Err(AppError::Forbidden);
			}
			let kind = current.kind;
			let cid = if kind == Role::Stu
			{
				match new_cid
				{
					Some(cid) =>
					{
						ensure_cohort(conn, &cid).await?;
						Some(cid)
					}
					None => Some(current.cid.clone().ok_or(AppError::InvalidInput)?),
				}
			}
			else
			{
				if new_cid.is_some()
				{
					return Err(AppError::InvalidInput);
				}
				None
			};
			let full_name = full_name.unwrap_or(current.full_name);
			let result = sqlx::query("CALL sp_person('EDIT', ?, ?, ?, ?, NULL)")
				.bind(&uid)
				.bind(kind.code())
				.bind(&full_name)
				.bind(cid.as_deref())
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				return Err(map_person_error(error));
			}
			find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)
		})
	})
	.await
}

pub(crate) async fn disable(pool: &MySqlPool, admin: &AuthUser, uid: &str) -> Result<Person>
{
	validate_uid(uid)?;
	let uid = uid.to_owned();
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)?;
			if current.kind == Role::Adm
			{
				return Err(AppError::Forbidden);
			}
			let result = sqlx::query("CALL sp_person('DEL', ?, ?, ?, ?, NULL)")
				.bind(&uid)
				.bind(current.kind.code())
				.bind(&current.full_name)
				.bind(current.cid.as_deref())
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				return Err(map_person_error(error));
			}
			find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)
		})
	})
	.await
}

pub(crate) async fn reset_password(pool: &MySqlPool, admin: &AuthUser, uid: &str) -> Result<Person>
{
	validate_uid(uid)?;
	let uid = uid.to_owned();
	actor::with_actor(pool, admin.uid(), admin.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)?;
			if current.kind == Role::Adm
			{
				return Err(AppError::Forbidden);
			}
			let pwd_hash = password_policy::hash_initial(initial_password(&uid)).await?;
			let result = sqlx::query("CALL sp_person('PWD', ?, ?, NULL, NULL, ?)")
				.bind(&uid)
				.bind(current.kind.code())
				.bind(pwd_hash)
				.execute(&mut **conn)
				.await;
			if let Err(error) = result
			{
				return Err(map_person_error(error));
			}
			find_person(conn, &uid)
				.await?
				.ok_or(AppError::AccountNotFound)
		})
	})
	.await
}

async fn ensure_cohort(conn: &mut MySqlConnection, cid: &str) -> Result<()>
{
	let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM cohort WHERE cid=?")
		.bind(cid)
		.fetch_optional(&mut *conn)
		.await?;
	if found.is_none()
	{
		return Err(AppError::CohortNotFound);
	}
	Ok(())
}

async fn find_person(conn: &mut MySqlConnection, uid: &str) -> Result<Option<Person>>
{
	let row = sqlx::query(
		"SELECT uid,full_name,kind,state,reviewer,
            DATE_FORMAT(reviewed_at,'%Y-%m-%dT%H:%i:%s') AS reviewed_at,cid,
            must_change_password
        FROM v_people WHERE uid=?",
	)
	.bind(uid)
	.fetch_optional(&mut *conn)
	.await?;
	row.as_ref().map(person_from_row).transpose()
}

fn person_from_row(row: &MySqlRow) -> Result<Person>
{
	let kind = Role::from_code(row.try_get::<&str, _>("kind")?).ok_or(AppError::Internal)?;
	let state = Status::from_code(row.try_get::<&str, _>("state")?).ok_or(AppError::Internal)?;
	Ok(Person {
		uid: row.try_get("uid")?,
		full_name: row.try_get("full_name")?,
		kind,
		state,
		reviewer: row.try_get("reviewer")?,
		reviewed_at: row.try_get("reviewed_at")?,
		cid: row.try_get("cid")?,
		must_change_password: row.try_get("must_change_password")?,
	})
}

fn map_person_error(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
		&& database.is_unique_violation()
	{
		return AppError::DuplicateUid;
	}
	if let sqlx::Error::Database(database) = &error
		&& database.is_foreign_key_violation()
	{
		return AppError::CohortNotFound;
	}
	if let sqlx::Error::Database(database) = &error
		&& database.is_check_violation()
	{
		return AppError::InvalidInput;
	}
	from_database(error)
}
