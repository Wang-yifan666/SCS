use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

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

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Status
{
	Pending,
	Active,
	Rejected,
	Disabled,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Register
{
	uid: String,
	password: String,
	full_name: String,
	kind: Role,
	phone: Option<String>,
	email: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Login
{
	uid: String,
	password: String,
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
	pub(crate) fn require(&self, role: Role) -> Result<()>
	{
		if self.0.kind != role
		{
			return Err(AppError::Forbidden);
		}
		Ok(())
	}
}

#[async_trait]
pub(crate) trait Accounts: Send + Sync
{
	async fn insert_pending(&self, profile: &Profile, hash: String) -> Result<()>;
	async fn credentials(&self, uid: &str) -> Result<Option<Account>>;
	async fn active(&self, uid: &str, role: Role) -> Result<Profile>;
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
		let name = input.full_name.trim();
		if input.kind == Role::Adm
			|| name.is_empty()
			|| name.chars().count() > 100
			|| name.chars().any(char::is_control)
			|| input.phone.as_deref().is_some_and(|p| {
				let digits = p.strip_prefix('+').unwrap_or(p);
				!(7..=15).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit())
			})
			|| input.email.as_deref().is_some_and(|e| !valid_email(e))
		{
			return Err(AppError::InvalidInput);
		}
		let hash = password::hash(input.password).await?;
		let profile = Profile {
			uid: input.uid,
			full_name: name.to_owned(),
			kind: input.kind,
			state: Status::Pending,
			phone: input.phone,
			email: input.email,
		};
		self.accounts.insert_pending(&profile, hash).await?;
		Ok(profile)
	}

	pub(crate) async fn login(&self, input: Login) -> Result<Session>
	{
		validate_uid(&input.uid)?;
		password::validate(&input.password)?;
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

fn valid_email(value: &str) -> bool
{
	let Some((user, host)) = value.split_once('@')
	else
	{
		return false;
	};
	value.len() <= 254
		&& (1..=64).contains(&user.len())
		&& !user.starts_with('.')
		&& !user.ends_with('.')
		&& !user.contains("..")
		&& user
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || b"._%+-".contains(&b))
		&& host.contains('.')
		&& host.split('.').all(|part| {
			(1..=63).contains(&part.len())
				&& !part.starts_with('-')
				&& !part.ends_with('-')
				&& part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
		})
}
