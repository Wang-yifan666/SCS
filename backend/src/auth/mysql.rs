use sqlx::{MySqlPool, Row, mysql::MySqlRow};

use super::*;
use crate::actor;
use crate::error::from_database;

pub(crate) struct MySqlAccounts(pub(crate) MySqlPool);

fn profile(row: &MySqlRow) -> Result<Profile>
{
	let kind = Role::from_code(row.try_get::<&str, _>("kind")?).ok_or(AppError::Unauthorized)?;
	let state = Status::from_code(row.try_get::<&str, _>("state")?).ok_or(AppError::Unauthorized)?;
	Ok(Profile {
		uid: row.try_get("uid")?,
		full_name: row.try_get("full_name")?,
		kind,
		state,
		phone: row.try_get("phone")?,
		email: row.try_get("email")?,
		must_change_password: row.try_get("must_change_password")?,
	})
}

#[async_trait]
impl Accounts for MySqlAccounts
{
	async fn activate(&self, uid: &str, hash: String) -> Result<Profile>
	{
		let uid = uid.to_owned();
		actor::anonymous(&self.0, move |conn| {
			Box::pin(async move {
				let result = sqlx::query(
					"UPDATE account SET password_hash=?, must_change_password=0
                    WHERE uid=? AND kind<>'ADM' AND state='PENDING' AND password_hash IS NULL",
				)
				.bind(hash)
				.bind(&uid)
				.execute(&mut **conn)
				.await?;
				if result.rows_affected() != 1
				{
					return Err(AppError::AccountNotActivatable);
				}
				let row = sqlx::query(
					"SELECT uid,full_name,kind,state,phone,email,must_change_password
                    FROM account WHERE uid=?",
				)
				.bind(&uid)
				.fetch_optional(&mut **conn)
				.await?
				.ok_or(AppError::AccountNotFound)?;
				profile(&row)
			})
		})
		.await
	}

	async fn credentials(&self, uid: &str) -> Result<Option<Account>>
	{
		let uid = uid.to_owned();
		actor::anonymous(&self.0, move |conn| {
			Box::pin(async move {
				let row = sqlx::query(
					"SELECT uid,full_name,kind,state,phone,email,must_change_password,password_hash
                    FROM account WHERE uid=?",
				)
				.bind(uid)
				.fetch_optional(&mut **conn)
				.await?;
				row.map(|row| {
					Ok(Account {
						profile: profile(&row)?,
						password_hash: row.try_get("password_hash")?,
					})
				})
				.transpose()
			})
		})
		.await
	}

	async fn active(&self, uid: &str, role: Role) -> Result<Profile>
	{
		actor::with_actor(&self.0, uid, role.db_role(), move |conn| {
			Box::pin(async move {
				let row = sqlx::query(
					"SELECT a.uid,a.full_name,a.kind,a.state,a.phone,a.email,a.must_change_password
                FROM account a JOIN v_me m ON m.uid=a.uid WHERE a.state='ACTIVE' AND a.kind=?",
				)
				.bind(role.code())
				.fetch_optional(&mut **conn)
				.await?
				.ok_or(AppError::Unauthorized)?;
				profile(&row)
			})
		})
		.await
	}

	async fn change_password(
		&self,
		uid: &str,
		expected_hash: &str,
		new_hash: String,
	) -> Result<Profile>
	{
		let uid = uid.to_owned();
		let expected_hash = expected_hash.to_owned();
		actor::anonymous(&self.0, move |conn| {
			Box::pin(async move {
				let result = sqlx::query(
					"UPDATE account SET password_hash=?, must_change_password=0
                    WHERE uid=? AND state='ACTIVE' AND password_hash=?",
				)
				.bind(new_hash)
				.bind(&uid)
				.bind(&expected_hash)
				.execute(&mut **conn)
				.await?;
				if result.rows_affected() != 1
				{
					return Err(AppError::InvalidCurrentPassword);
				}
				let row = sqlx::query(
					"SELECT uid,full_name,kind,state,phone,email,must_change_password
                    FROM account WHERE uid=?",
				)
				.bind(&uid)
				.fetch_optional(&mut **conn)
				.await?
				.ok_or(AppError::Unauthorized)?;
				profile(&row)
			})
		})
		.await
	}

	async fn pending(&self, admin: &AuthUser, filter: Filter) -> Result<Page>
	{
		actor::with_actor(&self.0, &admin.0.uid, admin.0.kind.db_role(), move |conn| {
			Box::pin(async move {
				// One snapshot, including out-of-range pages. The actor join gates the
				// entire result (even the count) on a still-active administrator.
				let rows = sqlx::query(
					"WITH pending AS (
                    SELECT uid,full_name,kind,state,phone,email,must_change_password FROM account
                    WHERE state='PENDING' AND password_hash IS NOT NULL
                    AND kind IN ('TEA','ADV','STU')
                    AND (? IS NULL OR kind=?) AND (LOCATE(?,uid)>0 OR LOCATE(?,full_name)>0)
                ), slice AS (SELECT * FROM pending ORDER BY uid LIMIT ? OFFSET ?)
                SELECT s.*, (SELECT COUNT(*) FROM pending) AS total
                FROM v_me m JOIN account a ON m.uid=a.uid
                LEFT JOIN slice s ON TRUE
                WHERE a.state='ACTIVE' AND a.kind='ADM' ORDER BY s.uid",
				)
				.bind(filter.kind.map(Role::code))
				.bind(filter.kind.map(Role::code))
				.bind(filter.q.as_deref().unwrap_or_default())
				.bind(filter.q.as_deref().unwrap_or_default())
				.bind(filter.page_size)
				.bind(filter.offset())
				.fetch_all(&mut **conn)
				.await?;
				let first = rows.first().ok_or(AppError::Unauthorized)?;
				let total: i64 = first.try_get("total")?;
				let mut items = Vec::new();
				for row in rows
				{
					if row.try_get::<Option<String>, _>("uid")?.is_some()
					{
						items.push(profile(&row)?);
					}
				}
				Ok(Page {
					items,
					total: total.try_into().map_err(|_| AppError::Internal)?,
					page: filter.page,
					page_size: filter.page_size,
				})
			})
		})
		.await
	}

	async fn review(&self, admin: &AuthUser, uid: &str, decision: Decision) -> Result<Profile>
	{
		// 不应该直接修改数据库，应该正规流程
		let uid = uid.to_owned();
		actor::with_actor(&self.0, &admin.0.uid, admin.0.kind.db_role(), move |conn| {
			Box::pin(async move {
				let row = sqlx::query(
					"SELECT uid,full_name,kind,state,phone,email,must_change_password,password_hash
                    FROM account WHERE uid=?",
				)
				.bind(&uid)
				.fetch_optional(&mut **conn)
				.await?
				.ok_or(AppError::NotFound)?;
				let target = profile(&row)?;
				if target.state != Status::Pending
				{
					return Err(AppError::AlreadyReviewed);
				}
				if target.kind == Role::Adm
				{
					return Err(AppError::Forbidden);
				}
				if row.try_get::<Option<String>, _>("password_hash")?.is_none()
				{
					return Err(AppError::PasswordNotSet);
				}
				if target.kind == Role::Stu
				{
					let cid: Option<String> = sqlx::query_scalar::<_, Option<String>>(
						"SELECT cid FROM v_people WHERE uid=?",
					)
					.bind(&uid)
					.fetch_optional(&mut **conn)
					.await?
					.flatten();
					if cid.is_none()
					{
						return Err(AppError::StudentIncomplete);
					}
				}
				if let Err(error) = sqlx::query("CALL sp_audit(?, ?)")
					.bind(&uid)
					.bind(matches!(decision, Decision::Approve))
					.execute(&mut **conn)
					.await
				{
					return Err(from_database(error));
				}
				let row = sqlx::query(
					"SELECT uid,full_name,kind,state,phone,email,must_change_password
                    FROM account WHERE uid=?",
				)
				.bind(&uid)
				.fetch_optional(&mut **conn)
				.await?
				.ok_or(AppError::NotFound)?;
				profile(&row)
			})
		})
		.await
	}
}
