use std::time::Instant;

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;

/// Log one structured line per request.
///
/// Only log the route template, excluding client-provided path segments.
pub(crate) async fn log_requests(request: Request, next: Next) -> Response
{
	let method = request.method().clone();
	let path = request
		.extensions()
		.get::<MatchedPath>()
		.map(|p| p.as_str().to_owned())
		.unwrap_or_default();
	let started = Instant::now();
	let response = next.run(request).await;

	tracing::info!(
		%method,
		%path,
		status = response.status().as_u16() as u64,
		elapsed_ms = started.elapsed().as_millis() as u64,
		"request completed"
	);

	response
}
