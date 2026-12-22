use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;

use crate::auth::{AuthUser, Role};
use crate::error::AppError;
use crate::state::AppState;

pub(crate) async fn authenticate(
	State(state): State<AppState>,
	mut request: Request,
	next: Next,
) -> Result<Response, AppError>
{
	let mut headers = request.headers().get_all(AUTHORIZATION).iter();
	let (scheme, token) = headers
		.next()
		.and_then(|h| h.to_str().ok())
		.and_then(|s| s.split_once(' '))
		.ok_or(AppError::Unauthorized)?;
	if headers.next().is_some()
		|| !scheme.eq_ignore_ascii_case("Bearer")
		|| token.is_empty()
		|| token.len() > 2048
	{
		return Err(AppError::Unauthorized);
	}
	let user = state.auth.authenticate(token).await?;
	request.extensions_mut().insert(user);
	Ok(next.run(request).await)
}

pub(crate) async fn require_role(
	State(role): State<Role>,
	request: Request,
	next: Next,
) -> Result<Response, AppError>
{
	request
		.extensions()
		.get::<AuthUser>()
		.ok_or(AppError::Unauthorized)?
		.require(role)?;
	Ok(next.run(request).await)
}
