use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use scs_backend::app;
use scs_backend::bootstrap;
use scs_backend::config::Config;
use scs_backend::db::create_pool;
use scs_backend::state::AppState;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn request(
	router: &Router,
	method: &str,
	path: &str,
	token: Option<&str>,
	body: Option<Value>,
) -> (u16, Value)
{
	let mut builder = Request::builder()
		.method(method)
		.uri(format!("/api/v1{path}"));
	if let Some(token) = token
	{
		builder = builder.header("authorization", format!("Bearer {token}"));
	}
	let body = if let Some(body) = body
	{
		builder = builder.header("content-type", "application/json");
		Body::from(body.to_string())
	}
	else
	{
		Body::empty()
	};
	let response = router
		.clone()
		.oneshot(builder.body(body).unwrap())
		.await
		.unwrap();
	let status = response.status().as_u16();
	let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
	(status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
#[ignore = "requires isolated MySQL schema scs_phase2_test with the final sample data and an app account"]
async fn mysql_admin_reports_and_grade_change_flow()
{
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "r".repeat(32),
		bind_addr: "127.0.0.1:0".parse().unwrap(),
		log_level: "info".into(),
	};
	let pool = create_pool(&url).unwrap();
	sqlx::query("UPDATE account SET password_hash=NULL WHERE uid='A01'")
		.execute(&pool)
		.await
		.unwrap();
	bootstrap::initialize(&url, "A01", "Admin-pass-2026".into())
		.await
		.unwrap();
	sqlx::query("UPDATE account SET must_change_password=0 WHERE uid='A01'")
		.execute(&pool)
		.await
		.unwrap();
	let router = app(AppState::new(config, pool.clone()));
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"A01","password":"Admin-pass-2026"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let admin = body["data"]["access_token"].as_str().unwrap().to_owned();

	for path in [
		"/admin/reports/choices",
		"/admin/reports/saturation",
		"/admin/reports/teacher-workload",
		"/admin/reports/room-usage",
		"/admin/reports/ratings",
	]
	{
		let (status, body) = request(&router, "GET", path, Some(admin.as_str()), None).await;
		assert_eq!(status, 200, "{path}: {body}");
		assert!(
			!body["data"].as_array().unwrap().is_empty(),
			"{path} should return rows"
		);
	}
	let (status, body) = request(
		&router,
		"GET",
		"/admin/reports/ratings",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["tid"] == "S2"
				&& item["oid"] == 101
				&& item["votes"].as_i64().unwrap() >= 2)
	);

	let (status, body) = request(
		&router,
		"GET",
		"/admin/grade-changes",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(body["data"].is_array());
	let (status, body) = request(
		&router,
		"GET",
		"/admin/grade-changes?sid=2507&oid=101",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	for change in body["data"].as_array().unwrap()
	{
		assert_eq!(change["sid"], "2507");
		assert_eq!(change["oid"], 101);
	}
	let (status, body) = request(
		&router,
		"GET",
		"/admin/grade-changes?sid=2507",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	for change in body["data"].as_array().unwrap()
	{
		assert_eq!(change["sid"], "2507");
	}
	let (status, body) = request(
		&router,
		"GET",
		"/admin/grade-changes?oid=0",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 400, "{body}");
	assert_eq!(body["code"], "INVALID_INPUT");
	let (status, body) = request(
		&router,
		"GET",
		"/admin/grade-changes?oid=abc",
		Some(admin.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 400, "{body}");
	pool.close().await;
}
