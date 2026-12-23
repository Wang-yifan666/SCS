use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::actor::DbRole;
use crate::error::AppError;

pub(crate) mod mysql;
pub(crate) mod password;
#[cfg(test)]
mod tests;
mod token;

type Result<T> = std::result::Result<T, AppError>;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Role
{
	Stu,
	Tea,
	Adv,
	Adm,
}

impl Role
{
	pub(crate) fn db_role(self) -> DbRole
	{
		match self
		{
			Self::Stu => DbRole::Stu,
			Self::Tea => DbRole::Tea,
			Self::Adv => DbRole::Adv,
			Self::Adm => DbRole::Adm,
		}
	}

	pub(crate) fn code(self) -> &'static str
	{
		match self
		{
			Self::Stu => "STU",
			Self::Tea => "TEA",
			Self::Adv => "ADV",
			Self::Adm => "ADM",
		}
	}

	pub(crate) fn from_code(code: &str) -> Option<Self>
	{
		match code
		{
			"STU" => Some(Self::Stu),
			"TEA" => Some(Self::Tea),
			"ADV" => Some(Self::Adv),
			"ADM" => Some(Self::Adm),
			_ => None,
		}
	}
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Status
{
	Pending,
	Active,
	Rejected,
	Disabled,
}

impl Status
{
	pub(crate) fn code(self) -> &'static str
	{
		match self
		{
			Self::Pending => "PENDING",
			Self::Active => "ACTIVE",
			Self::Rejected => "REJECTED",
			Self::Disabled => "DISABLED",
		}
	}

	pub(crate) fn from_code(code: &str) -> Option<Self>
	{
		match code
		{
			"PENDING" => Some(Self::Pending),
			"ACTIVE" => Some(Self::Active),
			"REJECTED" => Some(Self::Rejected),
			"DISABLED" => Some(Self::Disabled),
			_ => None,
		}
	}
}

// Admin-provisioned accounts use this request only to set their first
// password. The profile, kind and cohort are fixed by the administrator.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Register
{
	uid: String,
	password: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Login
{
	uid: String,
	password: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangePassword
{
	// 首次登录（must_change_password=1）只要求新密码；主动改密时仍要求当前密码。
	old_password: Option<String>,
	new_password: String,
}

#[derive(Clone, Serialize)]
pub(crate) struct Profile
{
	uid: String,
	full_name: String,
	kind: Role,
	state: Status,
	phone: Option<String>,
	email: Option<String>,
	must_change_password: bool,
}

/// 所有账号的默认初始密码。
pub(crate) fn initial_password(uid: &str) -> String
{
	format!("STGU@{uid}")
}

// Never serialize the credentials read from account.
pub(crate) struct Account
{
	profile: Profile,
	password_hash: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Session
{
	access_token: String,
	token_type: &'static str,
	expires_in: u64,
	user: Profile,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Filter
{
	page: u32,
	page_size: u32,
	kind: Option<Role>,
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
			q: None,
		}
	}
}
impl Filter
{
	fn offset(&self) -> u64
	{
		u64::from(self.page - 1) * u64::from(self.page_size)
	}
}

#[derive(Serialize)]
pub(crate) struct Page
{
	items: Vec<Profile>,
	total: u64,
	page: u32,
	page_size: u32,
}

#[derive(Clone, Copy)]
pub(crate) enum Decision
{
	Approve,
	Reject,
}

#[derive(Clone)]
pub(crate) struct AuthUser(pub(crate) Profile);

impl AuthUser
{
	pub(crate) fn uid(&self) -> &str
	{
		&self.0.uid
	}

	pub(crate) fn kind(&self) -> Role
	{
		self.0.kind
	}

	pub(crate) fn require(&self, role: Role) -> Result<()>
	{
		if self.0.kind != role
		{
			return Err(AppError::Forbidden);
		}
		Ok(())
	}

	pub(crate) fn must_change_password(&self) -> bool
	{
		self.0.must_change_password
	}
}

#[async_trait]
pub(crate) trait Accounts: Send + Sync
{
	async fn activate(&self, uid: &str, hash: String) -> Result<Profile>;
	async fn credentials(&self, uid: &str) -> Result<Option<Account>>;
	async fn active(&self, uid: &str, role: Role) -> Result<Profile>;
	async fn change_password(
		&self,
		uid: &str,
		expected_hash: &str,
		new_hash: String,
	) -> Result<Profile>;
	async fn pending(&self, admin: &AuthUser, filter: Filter) -> Result<Page>;
	// Revalidate the actor and resource rights and transition PENDING exactly once.
	async fn review(&self, admin: &AuthUser, uid: &str, decision: Decision) -> Result<Profile>;
}

#[derive(Clone)]
pub(crate) struct AuthService
{
	accounts: Arc<dyn Accounts>,
	tokens: Arc<token::Tokens>,
}

impl AuthService
{
	pub(crate) fn new(accounts: Arc<dyn Accounts>, secret: &str) -> Self
	{
		Self {
			accounts,
			tokens: Arc::new(token::Tokens::new(secret)),
		}
	}

	pub(crate) async fn register(&self, input: Register) -> Result<Profile>
	{
		validate_uid(&input.uid)?;
		password::validate(&input.password)?;
		let Some(account) = self.accounts.credentials(&input.uid).await?
		else
		{
			return Err(AppError::AccountNotFound);
		};
		if account.profile.kind == Role::Adm
			|| account.profile.state != Status::Pending
			|| account.password_hash.is_some()
		{
			return Err(AppError::AccountNotActivatable);
		}
		let hash = password::hash(input.password).await?;
		self.accounts.activate(&input.uid, hash).await
	}

	pub(crate) async fn login(&self, input: Login) -> Result<Session>
	{
		// 登录统一按凭证错误处理：不向调用方区分账号不存在、密码错误或输入格式不合法。
		if validate_uid(&input.uid).is_err() || password::validate_login(&input.password).is_err()
		{
			return Err(AppError::InvalidCredentials);
		}
		let mut account = self.accounts.credentials(&input.uid).await?;
		let hash = account.as_mut().and_then(|a| a.password_hash.take());
		password::verify(input.password, hash).await?;
		let profile = account.ok_or(AppError::InvalidCredentials)?.profile;
		match profile.state
		{
			Status::Pending => return Err(AppError::Pending),
			Status::Rejected => return Err(AppError::Rejected),
			Status::Disabled => return Err(AppError::Disabled),
			Status::Active =>
			{}
		}
		let user = self.accounts.active(&profile.uid, profile.kind).await?;
		Ok(Session {
			access_token: self.tokens.issue(&user)?,
			token_type: "Bearer",
			expires_in: token::LIFETIME,
			user,
		})
	}

	pub(crate) async fn authenticate(&self, bearer: &str) -> Result<AuthUser>
	{
		let (uid, role) = self.tokens.verify(bearer)?;
		let user = self.accounts.active(&uid, role).await?;
		Ok(AuthUser(user))
	}

	pub(crate) async fn change_password(
		&self,
		user: &AuthUser,
		input: ChangePassword,
	) -> Result<Profile>
	{
		let ChangePassword {
			old_password,
			new_password,
		} = input;
		password::validate(&new_password)?;

		let account = self
			.accounts
			.credentials(user.uid())
			.await?
			.ok_or(AppError::Unauthorized)?;
		let hash = account.password_hash.ok_or(AppError::Unauthorized)?;

		if user.must_change_password()
		{
			// 初始密码登录已经证明持有当前密码，首次改密不再要求再次输入；
			// 但仍禁止把新密码设成当前密码（例如原样保留初始密码）。
			if password::verify(new_password.clone(), Some(hash.clone()))
				.await
				.is_ok()
			{
				return Err(AppError::PasswordUnchanged);
			}
		}
		else
		{
			let Some(old_password) = old_password
			else
			{
				return Err(AppError::InvalidCurrentPassword);
			};
			if old_password == new_password
			{
				return Err(AppError::PasswordUnchanged);
			}
			if password::validate_login(&old_password).is_err()
			{
				return Err(AppError::InvalidCurrentPassword);
			}
			if password::verify(old_password, Some(hash.clone()))
				.await
				.is_err()
			{
				return Err(AppError::InvalidCurrentPassword);
			}
		}

		let new_hash = password::hash(new_password).await?;
		self.accounts
			.change_password(user.uid(), &hash, new_hash)
			.await
	}

	pub(crate) async fn pending(&self, admin: &AuthUser, filter: Filter) -> Result<Page>
	{
		if filter.page == 0
			|| !(1..=100).contains(&filter.page_size)
			|| filter
				.q
				.as_ref()
				.is_some_and(|q| q.chars().count() > 100 || q.chars().any(char::is_control))
			|| filter.kind == Some(Role::Adm)
		{
			return Err(AppError::InvalidInput);
		}
		self.accounts.pending(admin, filter).await
	}

	pub(crate) async fn review(
		&self,
		admin: &AuthUser,
		uid: &str,
		decision: Decision,
	) -> Result<Profile>
	{
		validate_uid(uid)?;
		self.accounts.review(admin, uid, decision).await
	}
}

pub(crate) fn validate_uid(uid: &str) -> Result<()>
{
	if !(1..=20).contains(&uid.len())
		|| !uid
			.bytes()
			.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}
