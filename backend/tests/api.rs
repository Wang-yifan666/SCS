use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use scs_backend::app;
use scs_backend::config::Config;
use scs_backend::db::create_pool;
use scs_backend::state::AppState;
use serde_json::{Value, json};
use tower::ServiceExt;

const UNREACHABLE_DATABASE_URL: &str = "mysql://test:test@127.0.0.1:1/test";

fn test_app() -> Router {
    let config = Config {
        database_url: UNREACHABLE_DATABASE_URL.to_owned(),
        bind_addr: "127.0.0.1:0".parse().expect("valid socket address"),
        log_level: "info".to_owned(),
    };
    let pool = create_pool(UNREACHABLE_DATABASE_URL).expect("valid MySQL URL");

    app(AppState::new(config, pool))
}

async fn get(router: Router, path: &str) -> (StatusCode, Value) {
    let response = router
        .oneshot(
            Request::builder()
                .uri(path)
                .body(Body::empty())
                .expect("valid request"),
        )
        .await
        .expect("request should complete");

    let status = response.status();
    let body = to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body should be readable");
    let body = serde_json::from_slice(&body).expect("response body should be JSON");

    (status, body)
}

#[tokio::test]
async fn health_is_live_even_when_database_is_unreachable() {
    let (status, body) = get(test_app(), "/api/v1/health").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["code"], "OK");
    assert_eq!(body["message"], "Success");
    assert_eq!(body["data"]["status"], "ok");
    assert_eq!(body["data"]["service"], "scs-backend");
    assert_eq!(body["data"]["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn ready_reports_unavailable_when_database_is_unreachable() {
    let (status, body) = get(test_app(), "/api/v1/ready").await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body,
        json!({
            "code": "DATABASE_UNAVAILABLE",
            "message": "数据库暂时不可用",
            "data": null
        })
    );
}
