use std::time::{SystemTime, UNIX_EPOCH};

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
#[ignore = "requires isolated MySQL schema scs_phase2_test with the updated sample data and an app account"]
async fn mysql_initial_password_forced_change_and_reset_flow()
{
	const ADMIN_PASSWORD: &str = "Admin-pass-2026";
	const TEACHER_PASSWORD: &str = "Teacher-pass-2026";
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "p".repeat(32),
		bind_addr: "127.0.0.1:0".parse().unwrap(),
		log_level: "info".into(),
	};
	let pool = create_pool(&url).unwrap();

	// 让部署初始化命令把 A01 和所有仍为空哈希的样例账号初始化为 STGU@uid。
	sqlx::query("UPDATE account SET password_hash=NULL, must_change_password=0 WHERE uid='A01'")
		.execute(&pool)
		.await
		.unwrap();
	let initialized = bootstrap::initialize_accounts(&url).await.unwrap();
	assert!(initialized >= 1, "A01 must be initialized");
	assert_eq!(bootstrap::initialize_accounts(&url).await.unwrap(), 0);

	let router = app(AppState::new(config, pool.clone()));

	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"A01","password":"STGU@A01"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], true);
	let admin = body["data"]["access_token"].as_str().unwrap().to_owned();

	let (status, body) = request(&router, "GET", "/admin/people", Some(&admin), None).await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "PASSWORD_CHANGE_REQUIRED");
	let (status, body) = request(&router, "GET", "/users/me", Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], true);

	let (status, body) = request(
		&router,
		"POST",
		"/auth/change-password",
		Some(&admin),
		Some(json!({"new_password":ADMIN_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], false);
	let (status, body) = request(&router, "GET", "/admin/people", Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");

	let suffix = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_nanos()
		% 10_000_000_000;
	let teacher_uid = format!("P{suffix:010}");
	let initial_password = format!("STGU@{teacher_uid}");
	let (status, body) = request(
		&router,
		"POST",
		"/admin/people",
		Some(&admin),
		Some(json!({"uid":teacher_uid,"full_name":"初始密码测试教师","kind":"TEA"})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["state"], "PENDING");
	assert_eq!(body["data"]["must_change_password"], true);

	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":initial_password})),
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "ACCOUNT_PENDING");

	let (status, body) = request(
		&router,
		"POST",
		&format!("/admin/registrations/{teacher_uid}/approve"),
		Some(&admin),
		Some(json!({})),
	)
	.await;
	assert_eq!(status, 200, "{body}");

	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":initial_password})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], true);
	let teacher = body["data"]["access_token"].as_str().unwrap().to_owned();

	let (status, body) = request(&router, "GET", "/teacher/offerings", Some(&teacher), None).await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "PASSWORD_CHANGE_REQUIRED");

	for (new_password, expected_code) in [
		(initial_password.as_str(), "PASSWORD_UNCHANGED"),
		("short", "INVALID_INPUT"),
	]
	{
		let (status, body) = request(
			&router,
			"POST",
			"/auth/change-password",
			Some(&teacher),
			Some(json!({"new_password":new_password})),
		)
		.await;
		assert_eq!(status, 400, "{body}");
		assert_eq!(body["code"], expected_code);
	}
	let (status, body) = request(
		&router,
		"POST",
		"/auth/change-password",
		Some(&teacher),
		Some(json!({"new_password":TEACHER_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], false);
	let (status, body) = request(&router, "GET", "/teacher/offerings", Some(&teacher), None).await;
	assert_eq!(status, 200, "{body}");
	// 完成首次改密后，主动改密仍然必须提供当前密码。
	let (status, body) = request(
		&router,
		"POST",
		"/auth/change-password",
		Some(&teacher),
		Some(json!({"new_password":"Teacher-pass-2027"})),
	)
	.await;
	assert_eq!(status, 400, "{body}");
	assert_eq!(body["code"], "INVALID_CURRENT_PASSWORD");
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":initial_password})),
	)
	.await;
	assert_eq!(status, 401, "{body}");
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":TEACHER_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], false);

	let (status, body) = request(
		&router,
		"POST",
		&format!("/admin/people/{teacher_uid}/reset-password"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], true);
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":TEACHER_PASSWORD})),
	)
	.await;
	assert_eq!(status, 401, "{body}");
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":teacher_uid,"password":initial_password})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], true);

	let (status, body) = request(
		&router,
		"POST",
		"/admin/people/A01/reset-password",
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");

	// 可选的自定义管理员初始化命令同样要求首次改密。
	sqlx::query("UPDATE account SET password_hash=NULL, must_change_password=0 WHERE uid='A03'")
		.execute(&pool)
		.await
		.unwrap();
	bootstrap::initialize(&url, "A03", "Admin3-pass-2026".into())
		.await
		.unwrap();
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"A03","password":"Admin3-pass-2026"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], true);
	let admin3 = body["data"]["access_token"].as_str().unwrap().to_owned();
	let (status, body) = request(&router, "GET", "/admin/people", Some(&admin3), None).await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "PASSWORD_CHANGE_REQUIRED");
	pool.close().await;
}
