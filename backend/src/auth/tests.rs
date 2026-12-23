use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::*;
use crate::{app, config::Config, db::create_pool, state::AppState};

struct Record
{
	account: Account,
	audit: Option<(String, SystemTime)>,
}

#[derive(Default)]
struct MockAccounts(Mutex<BTreeMap<String, Record>>);

fn active(rows: &BTreeMap<String, Record>, uid: &str, role: Role) -> Result<Profile>
{
	rows.get(uid)
		.map(|r| &r.account.profile)
		.filter(|p| p.state == Status::Active && p.kind == role)
		.cloned()
		.ok_or(AppError::Unauthorized)
}

#[async_trait]
impl Accounts for MockAccounts
{
	async fn activate(&self, uid: &str, hash: String) -> Result<Profile>
	{
		let mut rows = self.0.lock().unwrap();
		let target = rows.get_mut(uid).ok_or(AppError::AccountNotFound)?;
		if target.account.profile.kind == Role::Adm
			|| target.account.profile.state != Status::Pending
			|| target.account.password_hash.is_some()
		{
			return Err(AppError::AccountNotActivatable);
		}
		target.account.password_hash = Some(hash);
		Ok(target.account.profile.clone())
	}

	async fn credentials(&self, uid: &str) -> Result<Option<Account>>
	{
		Ok(self.0.lock().unwrap().get(uid).map(|r| Account {
			profile: r.account.profile.clone(),
			password_hash: r.account.password_hash.clone(),
		}))
	}

	async fn active(&self, uid: &str, role: Role) -> Result<Profile>
	{
		active(&self.0.lock().unwrap(), uid, role)
	}

	async fn change_password(
		&self,
		uid: &str,
		expected_hash: &str,
		new_hash: String,
	) -> Result<Profile>
	{
		let mut rows = self.0.lock().unwrap();
		let target = rows
			.get_mut(uid)
			.filter(|r| r.account.profile.state == Status::Active)
			.ok_or(AppError::Unauthorized)?;
		if target.account.password_hash.as_deref() != Some(expected_hash)
		{
			return Err(AppError::InvalidCurrentPassword);
		}
		target.account.password_hash = Some(new_hash);
		target.account.profile.must_change_password = false;
		Ok(target.account.profile.clone())
	}

	async fn pending(&self, admin: &AuthUser, f: Filter) -> Result<Page>
	{
		let rows = self.0.lock().unwrap();
		active(&rows, &admin.0.uid, Role::Adm)?;
		let matches = rows.values().map(|r| &r.account.profile).filter(|p| {
			p.state == Status::Pending
				&& rows
					.get(&p.uid)
					.is_some_and(|r| r.account.password_hash.is_some())
				&& p.kind != Role::Adm
				&& f.kind.is_none_or(|k| k == p.kind)
				&& f.q
					.as_ref()
					.is_none_or(|q| p.uid.contains(q) || p.full_name.contains(q))
		});
		let total = matches.clone().count() as u64;
		let items = matches
			.skip(f.offset() as usize)
			.take(f.page_size as usize)
			.cloned()
			.collect();
		Ok(Page {
			items,
			total,
			page: f.page,
			page_size: f.page_size,
		})
	}

	async fn review(&self, admin: &AuthUser, uid: &str, decision: Decision) -> Result<Profile>
	{
		tokio::task::yield_now().await;
		let mut rows = self.0.lock().unwrap();
		active(&rows, &admin.0.uid, Role::Adm)?;
		let target = rows.get_mut(uid).ok_or(AppError::NotFound)?;
		if target.account.profile.state != Status::Pending
		{
			return Err(AppError::AlreadyReviewed);
		}
		if target.account.profile.kind == Role::Adm
		{
			return Err(AppError::Forbidden);
		}
		if target.account.password_hash.is_none()
		{
			return Err(AppError::PasswordNotSet);
		}
		if matches!(decision, Decision::Approve) && target.account.profile.kind == Role::Stu
		{
			return Err(AppError::StudentIncomplete);
		}
		if admin.0.uid == "no_rights"
		{
			return Err(AppError::Forbidden);
		}
		target.account.profile.state = match decision
		{
			Decision::Approve => Status::Active,
			Decision::Reject => Status::Rejected,
		};
		target.audit = Some((admin.0.uid.clone(), SystemTime::now()));
		Ok(target.account.profile.clone())
	}
}

const PASSWORD: &str = "only-for-http-tests";
const REGISTER: &str = "/auth/register";
const LOGIN: &str = "/auth/login";
const ME: &str = "/users/me";
const LIST: &str = "/admin/registrations";

struct Client
{
	router: Router,
	db: Arc<MockAccounts>,
	secret: String,
}

impl Client
{
	fn new() -> Self
	{
		let db = Arc::new(MockAccounts::default());
		let secret = "t".repeat(32);
		let config = Config {
			database_url: "mysql://test@localhost:1/test".into(),
			bind_addr: "127.0.0.1:0".parse().unwrap(),
			log_level: "info".into(),
			jwt_secret: secret.clone(),
		};
		let pool = create_pool(&config.database_url).unwrap();
		let mut state = AppState::new(config, pool);
		state.auth = AuthService::new(db.clone(), &secret);
		Self {
			router: app(state),
			db,
			secret,
		}
	}

	fn seed_account(
		&self,
		uid: &str,
		kind: Role,
		status: Status,
		password_hash: Option<String>,
	) -> String
	{
		let profile = Profile {
			uid: uid.into(),
			full_name: "王老师".into(),
			kind,
			state: status,
			phone: None,
			email: None,
			must_change_password: false,
		};
		let token = token::Tokens::new(&self.secret).issue(&profile).unwrap();
		self.db.0.lock().unwrap().insert(
			uid.into(),
			Record {
				account: Account {
					profile,
					password_hash,
				},
				audit: None,
			},
		);
		token
	}

	fn seed(&self, uid: &str, kind: Role, status: Status) -> String
	{
		self.seed_account(uid, kind, status, Some("seed-hash".into()))
	}

	fn seed_unactivated(&self, uid: &str, kind: Role, status: Status) -> String
	{
		self.seed_account(uid, kind, status, None)
	}

	async fn seed_with_password(
		&self,
		uid: &str,
		kind: Role,
		password: &str,
		must_change_password: bool,
	) -> String
	{
		let hash = password::hash(password.to_owned()).await.unwrap();
		let token = self.seed_account(uid, kind, Status::Active, Some(hash));
		let mut rows = self.db.0.lock().unwrap();
		rows.get_mut(uid)
			.unwrap()
			.account
			.profile
			.must_change_password = must_change_password;
		drop(rows);
		token
	}

	async fn request(&self, method: &str, path: &str, token: &str, body: Value) -> (u16, Value)
	{
		let mut req = Request::builder()
			.method(method)
			.uri(format!("/api/v1{path}"))
			.header("content-type", "application/json");
		if !token.is_empty()
		{
			req = req.header("authorization", format!("Bearer {token}"));
		}
		let response = self
			.router
			.clone()
			.oneshot(req.body(Body::from(body.to_string())).unwrap())
			.await
			.unwrap();
		let status = response.status().as_u16();
		let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
		let body: Value = serde_json::from_slice(&bytes).unwrap();
		let serialized = body.to_string();
		assert!(!serialized.contains(PASSWORD));
		assert!(!serialized.contains("$argon2"));
		assert!(!serialized.contains("password_hash"));
		assert!(!serialized.contains("old_password"));
		assert!(!serialized.contains("new_password"));
		if status >= 400
		{
			assert_eq!(body["data"], Value::Null);
		}
		(status, body)
	}

	async fn post(&self, path: &str, body: Value) -> (u16, Value)
	{
		self.request("POST", path, "", body).await
	}

	async fn get(&self, path: &str, token: &str) -> (u16, Value)
	{
		self.request("GET", path, token, Value::Null).await
	}

	async fn review(&self, uid: &str, action: &str, token: &str) -> (u16, Value)
	{
		self.request("POST", &format!("{LIST}/{uid}/{action}"), token, json!({}))
			.await
	}
}

async fn serial_hash() -> tokio::sync::MutexGuard<'static, ()>
{
	static GATE: std::sync::LazyLock<tokio::sync::Mutex<()>> =
		std::sync::LazyLock::new(|| tokio::sync::Mutex::new(()));
	GATE.lock().await
}

fn registration(uid: &str) -> Value
{
	json!({"uid":uid,"password":PASSWORD})
}

fn login(uid: &str) -> Value
{
	json!({"uid":uid,"password":PASSWORD})
}

#[test]
fn default_initial_password_uses_stgu_prefix()
{
	assert_eq!(initial_password("2501"), "STGU@2501");
	assert_eq!(initial_password("A01"), "STGU@A01");
	let short_uid_default = initial_password("x");
	assert_eq!(short_uid_default, "STGU@x");
	assert!(password::validate_login(&short_uid_default).is_ok());
	assert!(password::validate(&short_uid_default).is_err());
}

#[tokio::test]
async fn registration_only_activates_existing_pending_accounts()
{
	let _hash = serial_hash().await;
	let c = Client::new();
	c.seed_unactivated("pending", Role::Tea, Status::Pending);
	c.seed("with_hash", Role::Tea, Status::Pending);
	c.seed("active", Role::Tea, Status::Active);
	c.seed("admin", Role::Adm, Status::Pending);
	c.seed("rejected", Role::Tea, Status::Rejected);

	for input in [
		json!({"uid":"", "password":PASSWORD}),
		json!({"uid":"a/b", "password":PASSWORD}),
		json!({"uid":"pending", "password":"short"}),
		json!({"uid":"pending", "password":"        "}),
		json!({"uid":"pending", "password":"p".repeat(129)}),
	]
	{
		assert_eq!(c.post(REGISTER, input).await.0, 400);
	}
	for (key, value) in [
		("kind", json!("TEA")),
		("full_name", json!("王老师")),
		("phone", json!("+8613800000000")),
		("email", json!("a@example.org")),
		("state", json!("ACTIVE")),
		("password_hash", json!("injected")),
	]
	{
		let mut input = registration("pending");
		input[key] = value;
		assert_eq!(c.post(REGISTER, input).await.0, 400);
	}

	let missing = c.post(REGISTER, registration("missing")).await;
	assert_eq!(missing.0, 404);
	assert_eq!(missing.1["code"], "ACCOUNT_NOT_FOUND");
	for uid in ["with_hash", "active", "admin", "rejected"]
	{
		let response = c.post(REGISTER, registration(uid)).await;
		assert_eq!(response.0, 409);
		assert_eq!(response.1["code"], "ACCOUNT_NOT_ACTIVATABLE");
	}
	{
		let rows = c.db.0.lock().unwrap();
		assert_eq!(rows.len(), 5);
		assert!(rows["pending"].account.password_hash.is_none());
	}

	let (status, body) = c.post(REGISTER, registration("pending")).await;
	assert_eq!(status, 200);
	assert_eq!(body["data"]["uid"], "pending");
	assert_eq!(body["data"]["state"], "PENDING");
	assert!(body["data"].get("access_token").is_none());
	let rows = c.db.0.lock().unwrap();
	assert!(
		rows["pending"]
			.account
			.password_hash
			.as_ref()
			.is_some_and(|h| h.starts_with("$argon2id$"))
	);
	assert!(rows["pending"].audit.is_none());
}

#[tokio::test]
async fn concurrent_and_repeated_activation()
{
	let _hash = serial_hash().await;
	let c = Client::new();
	c.seed_unactivated("t", Role::Tea, Status::Pending);
	let (a, b) = tokio::join!(
		c.post(REGISTER, registration("t")),
		c.post(
			REGISTER,
			json!({"uid":"t","password":"another-valid-password"})
		)
	);
	let mut statuses = [a.0, b.0];
	statuses.sort();
	assert_eq!(statuses, [200, 409]);
	let success = if a.0 == 200
	{
		a
	}
	else
	{
		b
	};
	assert_eq!(success.1["data"]["state"], "PENDING");
	assert!(success.1["data"].get("access_token").is_none());
	let repeated = c.post(REGISTER, registration("t")).await;
	assert_eq!(repeated.0, 409);
	assert_eq!(repeated.1["code"], "ACCOUNT_NOT_ACTIVATABLE");
	let rows = c.db.0.lock().unwrap();
	assert_eq!(rows.len(), 1);
	assert!(rows["t"].audit.is_none());
	assert!(
		rows["t"]
			.account
			.password_hash
			.as_ref()
			.unwrap()
			.starts_with("$argon2id$")
	);
}

#[tokio::test]
async fn lifecycle_password_states_and_revocation()
{
	let _hash = serial_hash().await;
	let c = Client::new();
	let admin = c.seed("a", Role::Adm, Status::Active);
	let invalid = c.post(LOGIN, login("missing")).await;
	assert_eq!(invalid.0, 401);
	assert_eq!(c.post(LOGIN, login("a")).await, invalid);
	for malformed in [
		json!({"uid":"STGU@2501","password":PASSWORD}),
		json!({"uid":"a","password":"12345"}),
		json!({"uid":"","password":PASSWORD}),
	]
	{
		assert_eq!(c.post(LOGIN, malformed).await, invalid);
	}
	c.db.0
		.lock()
		.unwrap()
		.get_mut("a")
		.unwrap()
		.account
		.password_hash = Some("malformed".into());
	assert_eq!(c.post(LOGIN, login("a")).await, invalid);
	for uid in ["yes", "no"]
	{
		c.seed_unactivated(uid, Role::Tea, Status::Pending);
		assert_eq!(c.post(REGISTER, registration(uid)).await.0, 200);
		assert_eq!(
			c.post(LOGIN, json!({"uid":uid,"password":"incorrect"}))
				.await,
			invalid
		);
		assert_eq!(c.post(LOGIN, login(uid)).await.1["code"], "ACCOUNT_PENDING");
	}
	assert_ne!(
		c.db.credentials("yes")
			.await
			.unwrap()
			.unwrap()
			.password_hash,
		c.db.credentials("no").await.unwrap().unwrap().password_hash
	);
	assert_eq!(
		c.review("no", "reject", &admin).await.1["data"]["state"],
		"REJECTED"
	);
	assert_eq!(
		c.post(LOGIN, login("no")).await.1["code"],
		"ACCOUNT_REJECTED"
	);
	assert_eq!(c.review("yes", "approve", &admin).await.0, 200);
	let (status, data) = c.post(LOGIN, login("yes")).await;
	assert_eq!(status, 200);
	let jwt = data["data"]["access_token"].as_str().unwrap();
	assert_eq!(c.get(ME, jwt).await.1["data"]["uid"], "yes");
	assert_eq!(c.get(LIST, jwt).await.0, 403);
	c.db.0
		.lock()
		.unwrap()
		.get_mut("yes")
		.unwrap()
		.account
		.profile
		.kind = Role::Adv;
	assert_eq!(c.get(ME, jwt).await.0, 401);
	{
		let mut rows = c.db.0.lock().unwrap();
		let p = &mut rows.get_mut("yes").unwrap().account.profile;
		p.kind = Role::Tea;
		p.state = Status::Disabled;
	}
	assert_eq!(c.get(ME, jwt).await.0, 401);
	assert_eq!(
		c.post(LOGIN, login("yes")).await.1["code"],
		"ACCOUNT_DISABLED"
	);
}

#[tokio::test]
async fn pending_pool_is_filtered_sorted_and_bounded()
{
	let c = Client::new();
	let admin = c.seed("a", Role::Adm, Status::Active);
	c.seed("z", Role::Tea, Status::Pending);
	c.seed("t", Role::Tea, Status::Pending);
	c.seed("s", Role::Stu, Status::Pending);
	c.seed("x", Role::Tea, Status::Rejected);
	c.seed_unactivated("u", Role::Tea, Status::Pending);
	let (status, data) = c
		.get(
			"/admin/registrations?kind=TEA&page=2&page_size=1&q=%E7%8E%8B",
			&admin,
		)
		.await;
	assert_eq!(status, 200);
	assert_eq!(data["data"]["total"], 2);
	assert_eq!(data["data"]["items"][0]["uid"], "z");
	assert_eq!(
		c.get("/admin/registrations?q=s", &admin).await.1["data"]["total"],
		1
	);
	assert_eq!(
		c.get("/admin/registrations?page_size=101", &admin).await.0,
		400
	);
	assert_eq!(c.get("/admin/registrations?page=0", &admin).await.0, 400);
	assert_eq!(c.get(LIST, &admin).await.1["data"]["total"], 3);
}

#[tokio::test]
async fn review_is_authorized_atomic_and_once_only()
{
	let c = Client::new();
	let a = c.seed("a", Role::Adm, Status::Active);
	let b = c.seed("b", Role::Adm, Status::Active);
	let limited = c.seed("no_rights", Role::Adm, Status::Active);
	let teacher = c.seed("t", Role::Tea, Status::Active);
	c.seed("v", Role::Adv, Status::Pending);
	c.seed("s", Role::Stu, Status::Pending);
	assert_eq!(c.review("v", "reject", "").await.0, 401);
	assert_eq!(c.review("v", "approve", &teacher).await.0, 403);
	assert_eq!(c.review("v", "approve", &limited).await.0, 403);
	assert_eq!(c.review("s", "approve", &a).await.0, 409);
	assert_eq!(c.review("missing", "approve", &a).await.0, 404);
	assert_eq!(
		c.request(
			"POST",
			"/admin/registrations/v/approve",
			&a,
			json!({"reviewer":"b"})
		)
		.await
		.0,
		400
	);
	for uid in ["s", "v"]
	{
		let rows = c.db.0.lock().unwrap();
		assert!(rows[uid].audit.is_none());
		assert_eq!(rows[uid].account.profile.state, Status::Pending);
	}
	let (one, two) = tokio::join!(c.review("v", "approve", &a), c.review("v", "reject", &b));
	assert!(matches!((one.0, two.0), (200, 409) | (409, 200)));
	assert_eq!(c.review("v", "reject", &b).await.0, 409);
	let rows = c.db.0.lock().unwrap();
	let (expected, reviewer) = if one.0 == 200
	{
		(Status::Active, "a")
	}
	else
	{
		(Status::Rejected, "b")
	};
	assert_eq!(rows["v"].account.profile.state, expected);
	assert_eq!(rows["v"].audit.as_ref().unwrap().0, reviewer);
}

#[tokio::test]
async fn review_requires_password_and_rejects_admin_targets()
{
	let c = Client::new();
	let admin = c.seed("a", Role::Adm, Status::Active);
	c.seed_unactivated("u", Role::Tea, Status::Pending);
	c.seed("adm", Role::Adm, Status::Pending);
	let u = c.review("u", "approve", &admin).await;
	assert_eq!(u.0, 409);
	assert_eq!(u.1["code"], "PASSWORD_NOT_SET");
	let adm = c.review("adm", "approve", &admin).await;
	assert_eq!(adm.0, 403);
	assert_eq!(adm.1["code"], "FORBIDDEN");
}

#[tokio::test]
#[ignore = "requires isolated MySQL schema scs_phase2_test with the final sample data and an app account"]
async fn mysql_registration_activation_and_audit_flow()
{
	use crate::actor::{DbRole, with_actor};

	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let pool = create_pool(&url).unwrap();
	let service = AuthService::new(
		Arc::new(mysql::MySqlAccounts(pool.clone())),
		&"m".repeat(32),
	);

	const ADMIN_PASSWORD: &str = "Admin-pass-2026";
	let hash = password::hash(ADMIN_PASSWORD.to_owned()).await.unwrap();
	sqlx::query("UPDATE account SET password_hash=? WHERE uid='A01'")
		.bind(hash)
		.execute(&pool)
		.await
		.unwrap();
	let admin_session = service
		.login(Login {
			uid: "A01".into(),
			password: ADMIN_PASSWORD.into(),
		})
		.await
		.unwrap();
	let admin = service
		.authenticate(&admin_session.access_token)
		.await
		.unwrap();

	let suffix = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.unwrap()
		.as_nanos()
		% 1_000_000_000_000;
	let tea_uid = format!("T{suffix}");
	let student_uid = format!("S{suffix}");
	let inactive_uid = format!("U{suffix}");
	for (uid, kind, class) in [
		(tea_uid.clone(), "TEA", None),
		(student_uid.clone(), "STU", Some("C1")),
		(inactive_uid.clone(), "STU", Some("C1")),
	]
	{
		with_actor(&pool, "A01", DbRole::Adm, move |conn| {
			Box::pin(async move {
				sqlx::query("CALL sp_person('ADD', ?, ?, ?, ?, ?)")
					.bind(uid.as_str())
					.bind(kind)
					.bind("测试用户")
					.bind(class)
					.bind("placeholder-hash")
					.execute(&mut **conn)
					.await?;
				Ok(())
			})
		})
		.await
		.unwrap();
	}
	// 模拟旧的“无初始密码、等待本人首次设密”账号。
	for uid in [&tea_uid, &student_uid, &inactive_uid]
	{
		sqlx::query("UPDATE account SET password_hash=NULL, must_change_password=0 WHERE uid=?")
			.bind(uid)
			.execute(&pool)
			.await
			.unwrap();
	}

	const USER_PASSWORD: &str = "User-pass-2026";
	for uid in [&tea_uid, &student_uid]
	{
		service
			.register(Register {
				uid: uid.clone(),
				password: USER_PASSWORD.into(),
			})
			.await
			.unwrap();
	}

	let page = service
		.pending(
			&admin,
			Filter {
				page: 1,
				page_size: 100,
				kind: None,
				q: Some(suffix.to_string()),
			},
		)
		.await
		.unwrap();
	assert_eq!(page.total, 2);
	assert!(matches!(
		service
			.review(&admin, &inactive_uid, Decision::Approve)
			.await,
		Err(AppError::PasswordNotSet)
	));
	let state: String = sqlx::query_scalar("SELECT state FROM account WHERE uid=?")
		.bind(&inactive_uid)
		.fetch_one(&pool)
		.await
		.unwrap();
	assert_eq!(state, "PENDING");
	assert_eq!(
		service
			.review(&admin, &tea_uid, Decision::Approve)
			.await
			.unwrap()
			.state,
		Status::Active
	);
	assert_eq!(
		service
			.review(&admin, &student_uid, Decision::Approve)
			.await
			.unwrap()
			.state,
		Status::Active
	);
	assert!(matches!(
		service.review(&admin, &tea_uid, Decision::Approve).await,
		Err(AppError::AlreadyReviewed)
	));
	for uid in [&tea_uid, &student_uid]
	{
		let session = service
			.login(Login {
				uid: uid.clone(),
				password: USER_PASSWORD.into(),
			})
			.await
			.unwrap();
		assert_eq!(session.user.state, Status::Active);
	}
	pool.close().await;
}

#[tokio::test]
async fn must_change_password_gate_and_change_flow()
{
	let _hash = serial_hash().await;
	const NEW_PASSWORD: &str = "new-password-2026";
	let c = Client::new();
	let admin = c.seed_with_password("a", Role::Adm, PASSWORD, true).await;

	let (status, body) = c.get(LIST, &admin).await;
	assert_eq!(status, 403);
	assert_eq!(body["code"], "PASSWORD_CHANGE_REQUIRED");
	let (status, body) = c.get(ME, &admin).await;
	assert_eq!(status, 200);
	assert_eq!(body["data"]["uid"], "a");
	assert_eq!(body["data"]["must_change_password"], true);

	let change = |old_password: &str, new_password: &str| json!({"old_password": old_password, "new_password": new_password});
	let new_only = |new_password: &str| json!({"new_password": new_password});

	// 首次登录/重置后的强制改密：不要求当前密码，但仍禁止沿用当前密码。
	let (status, body) = c
		.request("POST", "/auth/change-password", &admin, new_only(PASSWORD))
		.await;
	assert_eq!(status, 400);
	assert_eq!(body["code"], "PASSWORD_UNCHANGED");
	let (status, body) = c
		.request("POST", "/auth/change-password", &admin, new_only("short"))
		.await;
	assert_eq!(status, 400);
	assert_eq!(body["code"], "INVALID_INPUT");

	let (status, body) = c
		.request(
			"POST",
			"/auth/change-password",
			&admin,
			new_only(NEW_PASSWORD),
		)
		.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], false);
	assert_eq!(c.get(LIST, &admin).await.0, 200);

	// 已完成首次改密后的主动改密：仍必须提供并验证当前密码。
	const FINAL_PASSWORD: &str = "final-password-2026";
	let (status, body) = c
		.request(
			"POST",
			"/auth/change-password",
			&admin,
			new_only(FINAL_PASSWORD),
		)
		.await;
	assert_eq!(status, 400);
	assert_eq!(body["code"], "INVALID_CURRENT_PASSWORD");
	let (status, body) = c
		.request(
			"POST",
			"/auth/change-password",
			&admin,
			change("wrong-password-2026", FINAL_PASSWORD),
		)
		.await;
	assert_eq!(status, 400);
	assert_eq!(body["code"], "INVALID_CURRENT_PASSWORD");
	let (status, body) = c
		.request(
			"POST",
			"/auth/change-password",
			&admin,
			change(NEW_PASSWORD, NEW_PASSWORD),
		)
		.await;
	assert_eq!(status, 400);
	assert_eq!(body["code"], "PASSWORD_UNCHANGED");
	let (status, body) = c
		.request(
			"POST",
			"/auth/change-password",
			&admin,
			change(NEW_PASSWORD, FINAL_PASSWORD),
		)
		.await;
	assert_eq!(status, 200, "{body}");
	assert_eq!(body["data"]["must_change_password"], false);

	for (password, expected_status) in [(PASSWORD, 401), (NEW_PASSWORD, 401), (FINAL_PASSWORD, 200)]
	{
		let (status, body) = c.post(LOGIN, json!({"uid":"a","password":password})).await;
		assert_eq!(status, expected_status, "{body}");
		if status == 200
		{
			assert_eq!(body["data"]["user"]["must_change_password"], false);
		}
		else
		{
			assert_eq!(body["code"], "INVALID_CREDENTIALS");
		}
	}
}

#[tokio::test]
async fn jwt_is_required_signed_unexpired_and_algorithm_pinned()
{
	use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, get_current_timestamp};
	let c = Client::new();
	c.seed("a", Role::Adm, Status::Active);
	assert_eq!(c.get(ME, "").await.0, 401);
	let now = get_current_timestamp();
	for (algorithm, key, exp) in [
		(Algorithm::HS256, c.secret.as_str(), now - 1),
		(Algorithm::HS256, "wrong key", now + 60),
		(Algorithm::HS384, c.secret.as_str(), now + 60),
	]
	{
		let claims = json!({"sub":"a","role":"ADM","iat":now-60,"exp":exp});
		let jwt = encode(
			&Header::new(algorithm),
			&claims,
			&EncodingKey::from_secret(key.as_bytes()),
		)
		.unwrap();
		assert_eq!(c.get(ME, &jwt).await.0, 401);
	}
}
