use std::time::{SystemTime, UNIX_EPOCH};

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
#[ignore = "requires isolated MySQL schema scs_phase2_test with sample advisor F01, the v_advisees view and the v_advisees/v_ranked grants for final_adv"]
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
	let c1_students = body["data"]
		.as_array()
		.unwrap()
		.iter()
		.find(|item| item["cid"] == "C1")
		.expect("C1 should be listed")["students"]
		.as_i64()
		.unwrap();
	assert!(c1_students > 0);
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/current-term",
		Some(advisor.as_str()),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]["tid"].is_string(),
		"current term should be available: {body}"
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
	let roster = body["data"].as_array().unwrap();
	assert_eq!(c1_students as usize, roster.len(), "{body}");
	assert!(
		roster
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

#[tokio::test]
#[ignore = "requires isolated MySQL schema scs_phase2_test with sample advisor F02 (C2 and unenrolled student 2509), admin A01, the v_advisees view and the v_advisees/v_ranked grants for final_adv"]
async fn mysql_counselor_full_roster_includes_unenrolled_and_empty_class()
{
	const ADVISOR_PASSWORD: &str = "Advisor-pass-2026";
	const ADMIN_PASSWORD: &str = "Admin-pass-2026";
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "b".repeat(32),
		bind_addr: "127.0.0.1:0".parse().unwrap(),
		log_level: "info".into(),
	};
	let pool = create_pool(&url).unwrap();
	for (uid, password) in [("F02", ADVISOR_PASSWORD), ("A01", ADMIN_PASSWORD)]
	{
		sqlx::query("UPDATE account SET password_hash=?, must_change_password=0 WHERE uid=?")
			.bind(hash_password(password))
			.bind(uid)
			.execute(&pool)
			.await
			.unwrap();
	}
	let router = app(AppState::new(config, pool.clone()));

	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"F02","password":ADVISOR_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let advisor = body["data"]["access_token"].as_str().unwrap().to_owned();
	let (status, body) = request(
		&router,
		"POST",
		"/auth/login",
		None,
		Some(json!({"uid":"A01","password":ADMIN_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let admin = body["data"]["access_token"].as_str().unwrap().to_owned();

	// C2 同时有已选课的 2508 和未选课的 2509；完整名单应列出全部在籍学生。
	let (status, body) = request(&router, "GET", "/counselor/classes", Some(&advisor), None).await;
	assert_eq!(status, 200, "{body}");
	let c2_students = body["data"]
		.as_array()
		.unwrap()
		.iter()
		.find(|item| item["cid"] == "C2")
		.expect("C2 should be listed")["students"]
		.as_i64()
		.unwrap();
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C2/students",
		Some(&advisor),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let roster = body["data"].as_array().unwrap();
	assert_eq!(c2_students as usize, roster.len(), "{body}");
	assert!(
		roster
			.iter()
			.any(|item| item["sid"] == "2509" && item["full_name"] == "许乐"),
		"2509 has no enrollment but must be in the full roster: {body}"
	);
	assert!(roster.iter().any(|item| item["sid"] == "2508"), "{body}");

	// 本班未选课学生：成绩返回空数组而不是 403；非本班学生仍为 403。
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/students/2509/grades",
		Some(&advisor),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"], json!([]), "{body}");
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/students/2501/grades",
		Some(&advisor),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");
	let (status, body) = request(
		&router,
		"GET",
		"/counselor/classes/C1/students",
		Some(&advisor),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");

	// 新建空行政班：班级列表应显示 0 人，名单、统计和排名接口均应返回 200 空数组。
	let suffix = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_nanos()
		% 100_000_000;
	let empty_cid = format!("E{suffix}");
	let (status, body) = request(
		&router,
		"POST",
		"/admin/cohorts",
		Some(&admin),
		Some(json!({
			"cid": empty_cid.clone(),
			"cname": format!("空班{suffix}"),
			"mid": "CS",
			"advisor": "F02"
		})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	let (status, body) = request(&router, "GET", "/counselor/classes", Some(&advisor), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["cid"] == empty_cid.as_str() && item["students"] == 0),
		"{body}"
	);
	let (status, body) = request(
		&router,
		"GET",
		&format!("/counselor/classes/{empty_cid}/students"),
		Some(&advisor),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"], json!([]), "{body}");
	for path in [
		"stats",
		"term-stats",
		"warnings",
		"focus",
		"top-courses",
		"ranking",
		"scholars",
	]
	{
		let (status, body) = request(
			&router,
			"GET",
			&format!("/counselor/classes/{empty_cid}/{path}"),
			Some(&advisor),
			None,
		)
		.await;
		assert_eq!(status, 200, "{path}: {body}");
		assert_eq!(body["data"], json!([]), "{path}: {body}");
	}
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/cohorts/{empty_cid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	pool.close().await;
}
