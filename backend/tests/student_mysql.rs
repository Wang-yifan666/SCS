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
#[ignore = "requires isolated MySQL schema scs_phase2_test with the final sample data and an app account"]
async fn mysql_student_enrollment_evaluation_and_contact_flow()
{
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "s".repeat(32),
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

	let nanos = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_nanos();
	let suffix = nanos % 10_000_000_000;
	let oid = (SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_millis()
		% 900_000_000
		+ 1_000_000_000) as i32;
	let student_uid = format!("ST{suffix:010}");
	let tid = format!("U{suffix:010}");
	let rid = format!("V{suffix:010}");

	let (starts, ends, opens, closes): (String, String, String, String) = sqlx::query_as(
		"SELECT DATE_FORMAT(CURDATE(),'%Y-%m-%d'),
            DATE_FORMAT(CURDATE() + INTERVAL 3 DAY,'%Y-%m-%d'),
            DATE_FORMAT(NOW() - INTERVAL 1 DAY,'%Y-%m-%dT%H:%i:%s'),
            DATE_FORMAT(NOW() + INTERVAL 1 DAY,'%Y-%m-%dT%H:%i:%s')",
	)
	.fetch_one(&pool)
	.await
	.unwrap();

	for (path, token, payload) in [
		(
			"/admin/terms",
			Some(admin.as_str()),
			json!({"tid":tid,"starts":starts,"ends":ends,"opens":opens,"closes":closes}),
		),
		(
			"/admin/rooms",
			Some(admin.as_str()),
			json!({"rid":rid,"seats":40}),
		),
		(
			"/admin/offerings",
			Some(admin.as_str()),
			json!({
				"oid":oid,"code":"DB","tid":tid,"section_no":1,
				"teacher":"T01","capacity":20,"deadline":closes
			}),
		),
	]
	{
		let (status, body) = request(&router, "POST", path, token, Some(payload)).await;
		assert_eq!(status, 201, "{body}");
	}
	let (status, body) = request(
		&router,
		"POST",
		&format!("/admin/offerings/{oid}/slots"),
		Some(&admin),
		Some(json!({"lesson_day":starts,"period_no":1,"rid":rid})),
	)
	.await;
	assert_eq!(status, 201, "{body}");

	let (status, body) = request(
		&router,
		"POST",
		"/admin/people",
		Some(&admin),
		Some(json!({"uid":student_uid,"full_name":"测试学生","kind":"STU","cid":"C1"})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["must_change_password"], true);
	const STUDENT_PASSWORD: &str = "Student-pass-2026";
	let initial_password = format!("STGU@{student_uid}");
	let (status, body) = request(
		&router,
		"POST",
		&format!("/admin/registrations/{student_uid}/approve"),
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
		Some(json!({"uid":student_uid,"password":initial_password})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["user"]["must_change_password"], true);
	let student = body["data"]["access_token"].as_str().unwrap().to_owned();
	let (status, body) = request(
		&router,
		"POST",
		"/auth/change-password",
		Some(&student),
		Some(json!({"new_password":STUDENT_PASSWORD})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], false);

	let (status, body) = request(&router, "GET", "/student/overview", Some(&student), None).await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["uid"], student_uid);
	assert_eq!(body["data"]["full_name"], "测试学生");
	assert_eq!(body["data"]["major"], "计算机科学与技术");
	assert_eq!(body["data"]["cohort"], "C1");
	assert_eq!(body["data"]["cohort_name"], "计算机一班");
	assert_eq!(body["data"]["advisor"], "F01");
	assert_eq!(body["data"]["advisor_name"], "白露");
	assert_eq!(body["data"]["current_term"]["tid"], tid);
	assert!(body["data"]["current_term"]["starts"].is_string());
	assert!(body["data"]["current_term"]["ends"].is_string());

	let (status, body) = request(
		&router,
		"GET",
		"/student/offerings/available",
		Some(&student),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["oid"] == oid && item["free_seats"].as_i64().unwrap() > 0)
	);

	let (status, body) = request(
		&router,
		"POST",
		"/student/enrollments",
		Some(&student),
		Some(json!({"oid":oid})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["oid"], oid);
	let (status, body) = request(&router, "GET", "/student/enrollments", Some(&student), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["oid"] == oid && item["stars"].is_null())
	);
	let (status, body) = request(&router, "GET", "/student/schedule", Some(&student), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["oid"] == oid && item["lesson_day"] == starts)
	);
	let (status, body) = request(
		&router,
		"POST",
		"/student/enrollments",
		Some(&student),
		Some(json!({"oid":oid})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "ENROLLMENT_DUPLICATE");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/student/enrollments/{oid}"),
		Some(&student),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let (status, body) = request(&router, "GET", "/student/enrollments", Some(&student), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.all(|item| item["oid"] != oid)
	);
	let (status, body) = request(
		&router,
		"POST",
		"/student/enrollments",
		Some(&student),
		Some(json!({"oid":oid})),
	)
	.await;
	assert_eq!(status, 201, "{body}");

	let (status, body) = request(
		&router,
		"POST",
		"/student/evaluations",
		Some(&student),
		Some(json!({"oid":oid,"stars":5,"remark":"课程有帮助"})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["stars"], 5);
	let (status, body) = request(
		&router,
		"POST",
		"/student/evaluations",
		Some(&student),
		Some(json!({"oid":oid,"stars":4,"remark":"重复评价"})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "ALREADY_EVALUATED");
	let (status, body) = request(
		&router,
		"POST",
		"/student/evaluations",
		Some(&student),
		Some(json!({"oid":101,"stars":4})),
	)
	.await;
	assert_eq!(status, 404, "{body}");
	assert_eq!(body["code"], "NOT_ENROLLED");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/student/enrollments/{oid}"),
		Some(&student),
		None,
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "DROP_NOT_ALLOWED");

	let (status, body) = request(
		&router,
		"PATCH",
		"/student/contact",
		Some(&student),
		Some(json!({"phone":"+8613800000000","email":"student@example.org"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["email"], "student@example.org");
	let (status, body) = request(&router, "GET", "/users/me", Some(&student), None).await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["phone"], "+8613800000000");
	let (status, body) = request(
		&router,
		"PATCH",
		"/student/contact",
		Some(&student),
		Some(json!({"email":""})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["email"], Value::Null);
	assert_eq!(body["data"]["phone"], "+8613800000000");

	let (status, body) = request(
		&router,
		"GET",
		"/student/offerings/available",
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 403, "{body}");
	pool.close().await;
}
