use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::SystemTime;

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
	async fn insert_pending(&self, p: &Profile, hash: String) -> Result<()>
	{
		use std::collections::btree_map::Entry;
		let mut rows = self.0.lock().unwrap();
		let Entry::Vacant(entry) = rows.entry(p.uid.clone())
		else
		{
			return Err(AppError::DuplicateUid);
		};
		entry.insert(Record {
			account: Account {
				profile: p.clone(),
				password_hash: Some(hash),
			},
			audit: None,
		});
		Ok(())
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

	async fn pending(&self, admin: &AuthUser, f: Filter) -> Result<Page>
	{
		let rows = self.0.lock().unwrap();
		active(&rows, &admin.0.uid, Role::Adm)?;
		let matches = rows.values().map(|r| &r.account.profile).filter(|p| {
			p.state == Status::Pending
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
		let profile = &mut target.account.profile;
		if profile.state != Status::Pending
		{
			return Err(AppError::AlreadyReviewed);
		}
		if profile.kind == Role::Adm || admin.0.uid == "no_rights"
		{
			return Err(AppError::Forbidden);
		}
		profile.state = match decision
		{
			Decision::Approve if profile.kind == Role::Stu =>
			{
				return Err(AppError::StudentIncomplete);
			}
			Decision::Approve => Status::Active,
			Decision::Reject => Status::Rejected,
		};
		target.audit = Some((admin.0.uid.clone(), SystemTime::now()));
		Ok(profile.clone())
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

	fn seed(&self, uid: &str, kind: Role, status: Status) -> String
	{
		let profile = Profile {
			uid: uid.into(),
			full_name: "王老师".into(),
			kind,
			state: status,
			phone: None,
			email: None,
		};
		let token = token::Tokens::new(&self.secret).issue(&profile).unwrap();
		self.db.0.lock().unwrap().insert(
			uid.into(),
			Record {
				account: Account {
					profile,
					password_hash: None,
				},
				audit: None,
			},
		);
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
		assert!(!body.to_string().contains("password") && !body.to_string().contains(PASSWORD));
		assert!(!body.to_string().contains("$argon2"));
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

fn registration(uid: &str) -> Value
{
	json!({"uid":uid,"password":PASSWORD,"kind":"TEA","full_name":"王老师","phone":"+8613800000000","email":"a@example.org"})
}

fn login(uid: &str) -> Value
{
	json!({"uid":uid,"password":PASSWORD})
}

#[tokio::test]
async fn mysql_review_stays_closed_without_procedure_contract()
{
	let c = Client::new();
	c.seed("a", Role::Adm, Status::Active);
	let admin = AuthUser(c.db.active("a", Role::Adm).await.unwrap());
	let repo = mysql::MySqlAccounts(create_pool("mysql://test@localhost:1/test").unwrap());
	for decision in [Decision::Approve, Decision::Reject]
	{
		assert!(matches!(
			repo.review(&admin, "pending", decision).await,
			Err(AppError::AuditUnavailable)
		));
	}
}

#[tokio::test]
async fn registration_rejects_invalid_fields_and_privilege_injection()
{
	let client = Client::new();
	for (key, val) in [
		("kind", "ADM"),
		("kind", "ABC"),
		("password", "short"),
		("password", &"p".repeat(129)),
		("uid", "123456789012345678901"),
		("uid", "a/b"),
		("uid", ""),
		("phone", "abc"),
		("email", "bad@"),
		("full_name", " "),
		("state", "ACTIVE"),
	]
	{
		let mut input = registration("test");
		input[key] = json!(val);
		assert_eq!(client.post(REGISTER, input).await.0, 400);
	}
	assert!(client.db.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn concurrent_and_repeated_registration()
{
	let c = Client::new();
	let (a, b) = tokio::join!(
		c.post(REGISTER, registration("t")),
		c.post(REGISTER, registration("t"))
	);
	let mut statuses = [a.0, b.0];
	statuses.sort();
	assert_eq!(statuses, [201, 409]);
	let success = if a.0 == 201
	{
		a
	}
	else
	{
		b
	};
	assert_eq!(success.1["data"]["state"], "PENDING");
	assert!(success.1["data"].get("access_token").is_none());
	assert_eq!(
		c.post(REGISTER, registration("t")).await.1["code"],
		"UID_EXISTS"
	);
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
	let c = Client::new();
	let admin = c.seed("a", Role::Adm, Status::Active);
	let invalid = c.post(LOGIN, login("missing")).await;
	assert_eq!(invalid.0, 401);
	assert_eq!(c.post(LOGIN, login("a")).await, invalid);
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
		assert_eq!(c.post(REGISTER, registration(uid)).await.0, 201);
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
async fn registration_pool_is_filtered_sorted_and_bounded()
{
	let c = Client::new();
	let admin = c.seed("a", Role::Adm, Status::Active);
	c.seed("z", Role::Tea, Status::Pending);
	c.seed("t", Role::Tea, Status::Pending);
	c.seed("s", Role::Stu, Status::Pending);
	c.seed("x", Role::Tea, Status::Rejected);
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
