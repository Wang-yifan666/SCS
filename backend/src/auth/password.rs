use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Argon2, Params};
use rand_core::{OsRng, RngCore};
use tokio::sync::Semaphore;

use super::Result;
use crate::error::AppError;

static SLOTS: Semaphore = Semaphore::const_new(4);
const DUMMY: &str = "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

// 进行密码输入校验
pub(crate) fn validate(password: &str) -> Result<()>
{
	if !(8..=128).contains(&password.chars().count()) || password.trim().is_empty()
	{
		return Err(AppError::InvalidInput);
	}
	Ok(())
}

// 并发限流
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static)
-> Result<T>
{
	let permit = SLOTS.try_acquire().map_err(|_| AppError::Busy)?;
	tokio::task::spawn_blocking(move || {
		// Cancellation of the waiting HTTP task must not free the CPU slot early.
		let _permit = permit;
		work()
	})
	.await
	.map_err(|_| AppError::Internal)?
}

// 使用 Argon2id 来生成哈希
pub(crate) async fn hash(password: String) -> Result<String>
{
	validate(&password)?; // 校验
	blocking(move || {
		let mut bytes = [0; 16];
		OsRng
			.try_fill_bytes(&mut bytes)
			.map_err(|_| AppError::Internal)?;
		let salt = SaltString::encode_b64(&bytes).map_err(|_| AppError::Internal)?;
		Argon2::default()
			.hash_password(password.as_bytes(), &salt)
			.map(|hash| hash.to_string())
			.map_err(|_| AppError::Internal)
	})
	.await
}

// 验证密码 + 防止时序攻击
pub(super) async fn verify(password: String, stored: Option<String>) -> Result<()>
{
	blocking(move || {
		let valid = stored
			.as_deref()
			.and_then(|s| PasswordHash::new(s).ok())
			.filter(|h| {
				h.algorithm.as_str() == "argon2id"
					&& h.version == Some(19)
					&& h.salt.is_some()
					&& h.hash.is_some()
					&& Params::try_from(h)
						.is_ok_and(|p| p.m_cost() <= 65536 && p.t_cost() <= 6 && p.p_cost() <= 4)
			});
		let dummy = PasswordHash::new(DUMMY).map_err(|_| AppError::Internal)?;
		let matched = Argon2::default()
			.verify_password(password.as_bytes(), valid.as_ref().unwrap_or(&dummy))
			.is_ok();
		if matched && valid.is_some()
		{
			Ok(())
		}
		else
		{
			Err(AppError::InvalidCredentials)
		}
	})
	.await
}
