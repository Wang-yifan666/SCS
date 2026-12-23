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
async fn mysql_admin_academic_setup_flow()
{
	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let config = Config {
		database_url: url.clone(),
		jwt_secret: "k".repeat(32),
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
	let mid = format!("M{suffix:010}");
	let cid = format!("H{suffix:010}");
	let tid = format!("R{suffix:010}");
	let rid = format!("Z{suffix:010}");

	let (status, body) = request(
		&router,
		"POST",
		"/admin/majors",
		Some(&admin),
		Some(json!({"mid":mid,"mname":format!("测试专业{suffix}")})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["mid"], mid);
	let (status, body) = request(
		&router,
		"POST",
		"/admin/cohorts",
		Some(&admin),
		Some(json!({"cid":cid,"cname":"测试行政班","mid":mid,"advisor":"F01"})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["advisor"], "F01");
	let (status, body) = request(
		&router,
		"POST",
		"/admin/terms",
		Some(&admin),
		Some(json!({
			"tid":tid,
			"starts":"2027-01-04",
			"ends":"2027-06-30",
			"opens":"2026-12-01T00:00:00",
			"closes":"2027-01-15T23:59:59"
		})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["opens"], "2026-12-01T00:00:00");
	let (status, body) = request(
		&router,
		"PATCH",
		&format!("/admin/terms/{tid}"),
		Some(&admin),
		Some(json!({"ends":"2027-07-15"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["ends"], "2027-07-15");
	let (status, body) = request(
		&router,
		"POST",
		"/admin/rooms",
		Some(&admin),
		Some(json!({"rid":rid,"seats":30})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["seats"], 30);

	let offering = json!({
		"oid":oid,
		"code":"DB",
		"tid":tid,
		"section_no":1,
		"teacher":"T01",
		"capacity":20,
		"deadline":"2027-06-01T12:00:00"
	});
	let (status, body) = request(
		&router,
		"POST",
		"/admin/offerings",
		Some(&admin),
		Some(offering),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["oid"], oid);
	assert_eq!(body["data"]["section_no"], 1);
	assert_eq!(body["data"]["deadline"], "2027-06-01T12:00:00");
	let (status, body) = request(&router, "GET", "/admin/offerings", Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	assert!(
		body["data"]
			.as_array()
			.unwrap()
			.iter()
			.any(|item| item["oid"] == oid)
	);

	let slot_path = format!("/admin/offerings/{oid}/slots");
	let slot = json!({"lesson_day":"2027-01-04","period_no":1,"rid":rid});
	let (status, body) = request(
		&router,
		"POST",
		&slot_path,
		Some(&admin),
		Some(slot.clone()),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	assert_eq!(body["data"]["period_no"], 1);
	let (status, body) = request(&router, "POST", &slot_path, Some(&admin), Some(slot)).await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");
	let (status, body) = request(
		&router,
		"POST",
		&slot_path,
		Some(&admin),
		Some(json!({"lesson_day":"2027-08-01","period_no":2,"rid":rid})),
	)
	.await;
	assert_eq!(status, 400, "{body}");
	assert_eq!(body["code"], "SLOT_INVALID");
	let (status, body) = request(
		&router,
		"POST",
		&slot_path,
		Some(&admin),
		Some(json!({"lesson_day":"2027-01-05","period_no":2,"rid":rid})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	let (status, body) = request(&router, "GET", &slot_path, Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"].as_array().unwrap().len(), 2);

	let offering_path = format!("/admin/offerings/{oid}");
	let (status, body) = request(
		&router,
		"PATCH",
		&offering_path,
		Some(&admin),
		Some(json!({"capacity":40})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "OFFERING_CAPACITY_INVALID");
	let (status, body) = request(
		&router,
		"PATCH",
		&offering_path,
		Some(&admin),
		Some(json!({"code":"DS"})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "OFFERING_LOCKED");
	let (status, body) = request(
		&router,
		"PATCH",
		&offering_path,
		Some(&admin),
		Some(json!({"deadline":"2027-06-02T12:00:00"})),
	)
	.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["deadline"], "2027-06-02T12:00:00");
	let (status, body) = request(&router, "DELETE", &offering_path, Some(&admin), None).await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");

	let (status, body) = request(
		&router,
		"POST",
		"/admin/prereqs",
		Some(&admin),
		Some(json!({"code":"DB","required_code":"DS"})),
	)
	.await;
	assert_eq!(status, 201, "{body}");
	let (status, body) = request(
		&router,
		"POST",
		"/admin/prereqs",
		Some(&admin),
		Some(json!({"code":"DB","required_code":"DS"})),
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");
	let (status, body) = request(
		&router,
		"DELETE",
		"/admin/prereqs/DB/DS",
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");

	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/majors/{mid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/terms/{tid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/rooms/{rid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 409, "{body}");
	assert_eq!(body["code"], "RESOURCE_CONFLICT");

	for (day, period) in [("2027-01-04", 1), ("2027-01-05", 2)]
	{
		let (status, body) = request(
			&router,
			"DELETE",
			&format!("/admin/offerings/{oid}/slots/{day}/{period}"),
			Some(&admin),
			None,
		)
		.await;
		assert_eq!(status, 200, "{body}");
	}
	let (status, body) = request(&router, "DELETE", &offering_path, Some(&admin), None).await;
	assert_eq!(status, 200, "{body}");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/cohorts/{cid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/majors/{mid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/terms/{tid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	let (status, body) = request(
		&router,
		"DELETE",
		&format!("/admin/rooms/{rid}"),
		Some(&admin),
		None,
	)
	.await;
	assert_eq!(status, 200, "{body}");
	pool.close().await;
}
