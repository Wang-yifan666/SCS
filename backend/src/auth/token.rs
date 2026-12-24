use jsonwebtoken::{
	Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};

use super::{Profile, Result, Role};
use crate::error::AppError;

pub(super) const LIFETIME: u64 = 900;

#[derive(Serialize, Deserialize)]
struct Claims
{
	sub: String,
	role: Role,
	iat: u64,
	exp: u64,
}

pub(super) struct Tokens
{
	signing: EncodingKey,
	verification: DecodingKey,
}

impl Tokens
{
	pub(super) fn new(secret: &str) -> Self
	{
		Self {
			signing: EncodingKey::from_secret(secret.as_bytes()),
			verification: DecodingKey::from_secret(secret.as_bytes()),
		}
	}

	pub(super) fn issue(&self, user: &Profile) -> Result<String>
	{
		let iat = get_current_timestamp();
		let claims = Claims {
			sub: user.uid.clone(),
			role: user.kind,
			iat,
			exp: iat + LIFETIME,
		};
		encode(&Header::new(Algorithm::HS256), &claims, &self.signing)
			.map_err(|_| AppError::Internal)
	}

	pub(super) fn verify(&self, token: &str) -> Result<(String, Role)>
	{
		let mut policy = Validation::new(Algorithm::HS256);
		policy.leeway = 0;
		let claims = decode::<Claims>(token, &self.verification, &policy)
			.map_err(|_| AppError::Unauthorized)?
			.claims;
		let now = get_current_timestamp();
		if claims.exp <= now || claims.iat > now || claims.exp - claims.iat > LIFETIME
		{
			return Err(AppError::Unauthorized);
		}
		Ok((claims.sub, claims.role))
	}
}
