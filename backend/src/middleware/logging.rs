use std::time::Instant;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

/// Log one structured line per request.
///
/// Only the path is logged, not the query string, headers, or body, so
/// credentials and tokens cannot leak through access logs.
pub(crate) async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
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
