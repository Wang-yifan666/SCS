use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, SaltString};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use rand_core::{OsRng, RngCore};
use scs_backend::app;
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

fn hash_password(password: &str) -> String
{
	let mut salt_bytes = [0u8; 16];
	OsRng.fill_bytes(&mut salt_bytes);
	let salt = SaltString::encode_b64(&salt_bytes).unwrap();
	Argon2::default()
		.hash_password(password.as_bytes(), &salt)
		.unwrap()
		.to_string()
}

#[tokio::test]
#[ignore = "requires isolated MySQL schema scs_phase2_test with sample advisor F01 and the v_ranked grant for final_adv"]
async fn mysql_counselor_class_tracking_and_ranking_flow()
{
	const ADVISOR_PASSWORD: &str = "Advisor-pass-2026";
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "a".repeat(32),
		bind_addr: "127.0.0.1:0".parse().unwrap(),
		log_level: "info".into(),
	};
	let pool = create_pool(&url).unwrap();
	sqlx::query("UPDATE account SET password_hash=?, must_change_password=0 WHERE uid='F01'")
		.bind(hash_password(ADVISOR_PASSWORD))
		.execute(&pool)
		.await
		.unwrap();
	let router = app(AppState::new(config, pool.clone()));
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"F01","password":ADVISOR_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let advisor = body["data"]["access_token"].as_str().unwrap().to_owned();

	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["cid"] == "C1" && item["students"].as_i64().unwrap() > 0)
	);
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C1/students",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["sid"] == "2501" && item["cid"] == "C1")
	);
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/students/2501/grades",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["sid"] == "2501" && item["tid"] == "S2")
	);

	for path in [
		"/counselor/classes/C1/stats",
		"/counselor/classes/C1/term-stats",
		"/counselor/classes/C1/warnings",
		"/counselor/classes/C1/focus",
		"/counselor/classes/C1/top-courses",
		"/counselor/classes/C1/ranking",
		"/counselor/classes/C1/scholars",
	]
	{
		let (status, body) = request(&router, "GET", path, Some(advisor.as_str()), None).await;
		assert_eq!(status, 200, "{path}: {body}");
		assert!(
			!body["data"].as_array().unwrap().is_empty(),
			"{path} should return rows"
		);
	}
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C1/warnings",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["sid"] == "2505" && item["fail_n"] == 2)
	);
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C1/ranking",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["sid"] == "2501" && item["pos"].as_i64().unwrap() >= 1)
	);
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C1/scholars",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["sid"] == "2501" && item["fail_n"] == 0)
	);

	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C2/stats",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/students/9999/grades",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	pool.close().await;
}
