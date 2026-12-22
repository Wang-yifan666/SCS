use sqlx::{MySqlPool, Row, mysql::MySqlRow};

use super::*;
use crate::actor;

pub(crate) struct MySqlAccounts(pub(crate) MySqlPool);

impl Role
{
	fn code(self) -> &'static str
	{
		match self
		{
			Self::Adm => "ADM",
			Self::Stu => "STU",
			Self::Adv => "ADV",
			Self::Tea => "TEA",
		}
	}
}

fn profile(row: &MySqlRow) -> Result<Profile>
{
	let kind = match row.try_get::<&str, _>("kind")?
	{
		"ADM" => Role::Adm,
		"TEA" => Role::Tea,
		"ADV" => Role::Adv,
		"STU" => Role::Stu,
		_ => return Err(AppError::Unauthorized),
	};
	let state = match row.try_get::<&str, _>("state")?
	{
		"ACTIVE" => Status::Active,
		"PENDING" => Status::Pending,
		"REJECTED" => Status::Rejected,
		"DISABLED" => Status::Disabled,
		_ => return Err(AppError::Unauthorized),
	};
	Ok(Profile {
		uid: row.try_get("uid")?,
		full_name: row.try_get("full_name")?,
		kind,
		state,
		phone: row.try_get("phone")?,
		email: row.try_get("email")?,
	})
}

#[async_trait]
impl Accounts for MySqlAccounts
{
	async fn insert_pending(&self, p: &Profile, hash: String) -> Result<()>
	{
		let p = p.clone();
		actor::anonymous(&self.0, move |conn| {
			Box::pin(async move {
				let result = sqlx::query(
					"INSERT INTO account
                (uid,password_hash,full_name,kind,state,phone,email,reviewer,reviewed_at)
                VALUES (?,?,?,?,'PENDING',?,?,NULL,NULL)",
				)
				.bind(&p.uid)
				.bind(hash)
				.bind(p.full_name)
				.bind(p.kind.code())
				.bind(p.phone)
				.bind(p.email)
				.execute(&mut **conn)
				.await;
				match result
				{
					Ok(result) if result.rows_affected() == 1 => Ok(()),
					Ok(_) => Err(AppError::Internal),
					Err(sqlx::Error::Database(e)) if e.is_unique_violation() =>
					{
						// The primary key arbitrates races. Check only after a duplicate error,
						// in case the final DDL also has unique contact indexes.
						let existing: Option<String> =
							sqlx::query_scalar("SELECT uid FROM account WHERE uid=?")
								.bind(p.uid)
								.fetch_optional(&mut **conn)
								.await?;
						Err(
							if existing.is_some()
							{
								AppError::DuplicateUid
							}
							else
							{
								AppError::InvalidInput
							},
						)
					}
					Err(error) => Err(error.into()),
				}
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
					"SELECT uid,full_name,kind,state,phone,email,password_hash FROM account WHERE uid=?",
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
		actor::with_actor(&self.0, uid, move |conn| {
			Box::pin(async move {
				let row = sqlx::query(
					"SELECT a.uid,a.full_name,a.kind,a.state,a.phone,a.email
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

	async fn pending(&self, admin: &AuthUser, filter: Filter) -> Result<Page>
	{
		actor::with_actor(&self.0, &admin.0.uid, move |conn| {
			Box::pin(async move {
				// One snapshot, including out-of-range pages. The actor join gates the
				// entire result (even the count) on a still-active administrator.
				let rows = sqlx::query(
					"WITH pending AS (
                    SELECT uid,full_name,kind,state,phone,email FROM account
                    WHERE state='PENDING' AND kind IN ('TEA','ADV','STU')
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

	async fn review(&self, _admin: &AuthUser, _uid: &str, _decision: Decision) -> Result<Profile>
	{
		// No audited procedure body, GRANTs, transaction contract or student
		// enrollment workflow in this checkout. Never bypass them with UPDATE.
		Err(AppError::AuditUnavailable)
	}
}
