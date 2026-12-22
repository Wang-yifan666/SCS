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
async fn mysql_admin_people_rights_and_course_flow()
{
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "j".repeat(32),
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

	let suffix = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_nanos()
		% 1_000_000_000_000;
	let teacher_uid = format!("T{suffix}");
	let student_uid = format!("S{suffix}");
	let bad_student_uid = format!("B{suffix}");
	let missing_cohort_uid = format!("M{suffix}");
	let course_code = format!("X{suffix}");

	let tea = json!({"uid":teacher_uid,"full_name":"测试教师","kind":"TEA"});
	let student = json!({"uid":student_uid,"full_name":"测试学生","kind":"STU","cid":"C1"});
	let (status, body) = request(&router, "POST", "/admin/people", Some(&admin), Some(tea)).await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["kind"], "TEA");
	assert_eq!(body["data"]["state"], "PENDING");
	assert_eq!(body["data"]["cid"], Value::Null);
	let (status, body) = request(
		&router,
		"POST",
		"/admin/people",
		Some(&admin),
		Some(student),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["cid"], "C1");

	for (body, expected_status, code) in [
		(
			json!({"uid":bad_student_uid.clone(),"full_name":"缺班学生","kind":"STU"}),
			400,
			"INVALID_INPUT",
		),
		(
			json!({"uid":bad_student_uid.clone(),"full_name":"管理员","kind":"ADM"}),
			400,
			"INVALID_INPUT",
		),
		(
			json!({"uid":missing_cohort_uid,"full_name":"缺班学生","kind":"STU","cid":"NOPE"}),
			404,
			"COHORT_NOT_FOUND",
		),
	]
	{
		let (status, body) =
			request(&router, "POST", "/admin/people", Some(&admin), Some(body)).await;
		assert_eq!(status, expected_status, "{body}");
		assert_eq!(body["code"], code, "{body}");
	}
	let (status, body) = request(
		&router,
		"POST",
		"/admin/people",
		Some(&admin),
		Some(json!({"uid":teacher_uid,"full_name":"重复教师","kind":"TEA"})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "UID_EXISTS");

	for uid in [&teacher_uid, &student_uid]
	{
		let (status, body) = request(
			&router,
			"POST",
			"/auth/register",
			None,
			Some(json!({"uid":uid,"password":"User-pass-2026"})),
		)
		.await;
		assert_eq!(status, 200, "{body}");
		assert_eq!(body["data"]["state"], "PENDING");
	}
	let (status, body) = request(
		&router,
		"GET",
		&format!("/admin/people?q={suffix}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["total"], 2);
	for uid in [&teacher_uid, &student_uid]
	{
		let (status, body) = request(
			&router,
			"POST",
			&format!("/admin/registrations/{uid}/approve"),
			Some(&admin),
			Some(json!({})),
		)
		.await;
		assert_eq!(status, 200, "{body}");
		assert_eq!(body["data"]["state"], "ACTIVE");
	}
	let (status, body) = request(
		&router,
		"PATCH",
		&format!("/admin/people/{teacher_uid}"),
		Some(&admin),
		Some(json!({"full_name":"测试教师改"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["full_name"], "测试教师改");
	let (status, body) = request(
		&router,
		"PATCH",
		&format!("/admin/people/{student_uid}"),
		Some(&admin),
		Some(json!({"cid":"C2"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["cid"], "C2");
	let (status, body) = request(
		&router,
		"POST",
		&format!("/admin/people/{teacher_uid}/disable"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["state"], "DISABLED");

	let (status, body) = request(&router, "GET", "/admin/rights", Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(body["data"].is_array());
	let (status, body) = request(
		&router,
		"PUT",
		"/admin/rights/A01/STU",
		Some(&admin),
		Some(json!({"can_add":true,"can_edit":true,"can_del":true})),
	)
	.await;
	assert_eq!(status, 403, "{body}");
	assert_eq!(body["code"], "FORBIDDEN");
	let (status, body) = request(
		&router,
		"PUT",
		&format!("/admin/rights/{student_uid}/STU"),
		Some(&admin),
		Some(json!({"can_add":true,"can_edit":true,"can_del":true})),
	)
	.await;
	assert_eq!(status, 400, "{body}");
	assert_eq!(body["code"], "INVALID_INPUT");

	let (status, body) = request(&router, "GET", "/admin/courses", Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(body["data"].is_array());
	let create_course = json!({"code":course_code,"title":"测试课程","credits":2.5});
	let (status, body) = request(
		&router,
		"POST",
		"/admin/courses",
		Some(&admin),
		Some(create_course.clone()),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["credits"], 2.5);
	let (status, body) = request(
		&router,
		"POST",
		"/admin/courses",
		Some(&admin),
		Some(create_course),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "COURSE_EXISTS");
	let (status, body) = request(
		&router,
		"PATCH",
		&format!("/admin/courses/{course_code}"),
		Some(&admin),
		Some(json!({"title":"测试课程改"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["title"], "测试课程改");
	assert_eq!(body["data"]["credits"], 2.5);
	let (status, body) = request(
		&router,
		"PATCH",
		"/admin/courses/MISSING",
		Some(&admin),
		Some(json!({"title":"不存在"})),
	)
	.await;
	assert_eq!(status, 404, "{body}");
	assert_eq!(body["code"], "COURSE_NOT_FOUND");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/courses/{course_code}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["code"], course_code);
	pool.close().await;
}
