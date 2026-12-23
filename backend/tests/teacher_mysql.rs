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
#[ignore = "requires isolated MySQL schema scs_phase2_test with the final sample data and an app account"]
async fn mysql_teacher_roster_stats_and_grade_flow()
{
	const TEACHER_PASSWORD: &str = "Teacher-pass-2026";
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "t".repeat(32),
		bind_addr: "127.0.0.1:0".parse().unwrap(),
		log_level: "info".into(),
	};
	let pool = create_pool(&url).unwrap();
	sqlx::query("UPDATE account SET password_hash=?, must_change_password=0 WHERE uid='T01'")
		.bind(hash_password(TEACHER_PASSWORD))
		.execute(&pool)
		.await
		.unwrap();
	let router = app(AppState::new(config, pool.clone()));
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"T01","password":TEACHER_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let teacher = body["data"]["access_token"].as_str().unwrap().to_owned();

	let (status, body) = request(
		&router,
		"GET",
		"/teacher/offerings",
		Some(teacher.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["oid"] == 101)
	);
	let (status, body) = request(
		&router,
		"GET",
		"/teacher/offerings/101/roster",
		Some(teacher.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let roster = body["data"].as_array().unwrap();
	let student = roster
		.iter()
		.find(|item| item["sid"] == "2507")
		.expect("sample student 2507");
	let current = student["score"].as_f64();
	let target1 = if current == Some(70.0)
	{
		71.0
	}
	else
	{
		70.0
	};
	let target2 = if current == Some(85.0)
	{
		84.0
	}
	else
	{
		85.0
	};
	if current.is_none()
	{
		let (status, body) = request(
			&router,
			"PATCH",
			"/teacher/offerings/101/grades/2507",
			Some(teacher.as_str()),
			Some(json!({"score":target1})),
		)
		.await;
		assert_eq!(status, 200, "{body}");
		assert_eq!(body["data"]["score"], target1);
	}
	let (status, body) = request(
		&router,
		"PATCH",
		"/teacher/offerings/101/grades/2507",
		Some(teacher.as_str()),
		Some(json!({"score":target2})),
	)
	.await;
	assert_eq!(status, 400, "{body}");
	assert_eq!(body["code"], "GRADE_REASON_REQUIRED");
	let (status, body) = request(
		&router,
		"PATCH",
		"/teacher/offerings/101/grades/2507",
		Some(teacher.as_str()),
		Some(json!({"score":target2,"reason":"测试复核"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["sid"], "2507");
	assert_eq!(body["data"]["score"], target2);

	let (status, body) = request(
		&router,
		"GET",
		"/teacher/offerings/101/stats",
		Some(teacher.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["oid"], 101);
	let (status, body) = request(
		&router,
		"GET",
		"/teacher/offerings/101/ratings",
		Some(teacher.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["oid"], 101);
	let (status, body) = request(
		&router,
		"GET",
		"/teacher/offerings/102/stats",
		Some(teacher.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");
	pool.close().await;
}
