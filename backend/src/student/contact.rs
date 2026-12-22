use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

use crate::actor;
use crate::auth::AuthUser;
use crate::error::{AppError, from_database};

type Result<T> = std::result::Result<T, AppError>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Update
{
	phone: Option<String>,
	email: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Contact
{
	phone: Option<String>,
	email: Option<String>,
}

pub(crate) async fn update(pool: &MySqlPool, user: &AuthUser, input: Update) -> Result<Contact>
{
	if input.phone.is_none() && input.email.is_none()
	{
		return Err(AppError::InvalidInput);
	}
	let phone = normalize_phone(input.phone.as_deref())?;
	let email = normalize_email(input.email.as_deref())?;
	actor::with_actor(pool, user.uid(), user.kind().db_role(), move |conn| {
		Box::pin(async move {
			let current = sqlx::query_as::<_, (Option<String>, Option<String>)>(
				"SELECT phone,email FROM v_me",
			)
			.fetch_optional(&mut **conn)
			.await?
			.ok_or(AppError::Unauthorized)?;
			let phone = merge(current.0, phone);
			let email = merge(current.1, email);
			if let Err(error) = sqlx::query("CALL sp_contact(?, ?)")
				.bind(phone.as_deref())
				.bind(email.as_deref())
				.execute(&mut **conn)
				.await
			{
				return Err(from_database(error));
			}
			Ok(Contact { phone, email })
		})
	})
	.await
}

fn normalize_phone(value: Option<&str>) -> Result<Option<String>>
{
	match value
	{
		None => Ok(None),
		Some(value) if value.trim().is_empty() => Ok(Some(String::new())),
		Some(value) =>
		{
			let value = value.trim();
			let digits = value.strip_prefix('+').unwrap_or(value);
			if !(7..=15).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit())
			{
				return Err(AppError::InvalidInput);
			}
			Ok(Some(value.to_owned()))
		}
	}
}

fn normalize_email(value: Option<&str>) -> Result<Option<String>>
{
	match value
	{
		None => Ok(None),
		Some(value) if value.trim().is_empty() => Ok(Some(String::new())),
		Some(value) =>
		{
			let value = value.trim();
			if !valid_email(value)
			{
				return Err(AppError::InvalidInput);
			}
			Ok(Some(value.to_owned()))
		}
	}
}

fn merge(current: Option<String>, incoming: Option<String>) -> Option<String>
{
	match incoming
	{
		None => current,
		Some(value) if value.is_empty() => None,
		Some(value) => Some(value),
	}
}

fn valid_email(value: &str) -> bool
{
	let Some((user, host)) = value.split_once('@')
	else
	{
		return false;
	};
	value.len() <= 100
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

#[cfg(test)]
mod tests
{
	use super::*;

	#[test]
	fn contact_validation_and_clearing()
	{
		assert_eq!(
			normalize_phone(Some("+8613800000000")).unwrap(),
			Some("+8613800000000".into())
		);
		assert!(normalize_phone(Some("123")).is_err());
		assert!(normalize_email(Some("bad@")).is_err());
		assert_eq!(
			normalize_email(Some("a@example.org")).unwrap(),
			Some("a@example.org".into())
		);
		assert_eq!(normalize_email(Some("  ")).unwrap(), Some(String::new()));
		assert_eq!(merge(Some("old".into()), None), Some("old".into()));
		assert_eq!(merge(Some("old".into()), Some(String::new())), None);
		assert_eq!(
			merge(Some("old".into()), Some("new".into())),
			Some("new".into())
		);
	}
}
