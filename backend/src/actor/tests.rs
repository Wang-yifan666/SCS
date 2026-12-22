use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::{Mutex, OwnedMutexGuard};

use super::*;

#[derive(Default)]
struct Physical
{
	uid: Option<String>,
	role: Option<DbRole>,
	expired: bool,
	grade_reason: Option<String>,
	fail_reset: bool,
}

impl Physical
{
	fn current(&self) -> Result<&str>
	{
		self.uid
			.as_deref()
			.filter(|_| !self.expired)
			.ok_or(AppError::Unauthorized)
	}
}

#[derive(Default, Clone)]
struct OneConnection
{
	physical: Arc<Mutex<Physical>>,
	discarded: Arc<AtomicBool>,
}

struct Checkout
{
	physical: OwnedMutexGuard<Physical>,
	discarded: Arc<AtomicBool>,
}

impl OneConnection
{
	async fn acquire(&self) -> Checkout
	{
		let mut physical = self.physical.clone().lock_owned().await;
		if self.discarded.swap(false, Ordering::SeqCst)
		{
			*physical = Physical::default();
		}
		Checkout {
			physical,
			discarded: self.discarded.clone(),
		}
	}
}

#[async_trait]
impl Session for Checkout
{
	async fn reset(&mut self) -> Result<()>
	{
		if self.physical.fail_reset
		{
			return Err(AppError::DatabaseUnavailable);
		}
		*self.physical = Physical::default();
		Ok(())
	}
	async fn bind(&mut self, uid: &str, role: DbRole) -> Result<()>
	{
		assert!(self.physical.uid.is_none());
		assert!(self.physical.role.is_none());
		self.physical.uid = Some(uid.to_owned());
		self.physical.role = Some(role);
		if uid == "bind_error"
		{
			return Err(AppError::DatabaseUnavailable);
		}
		Ok(())
	}
	fn discard(&mut self)
	{
		self.discarded.store(true, Ordering::SeqCst);
	}
}

#[tokio::test]
async fn binding_failure_cleans_partial_session()
{
	let pool = OneConnection::default();
	let result = run(
		pool.acquire().await,
		Some(("bind_error", DbRole::Stu)),
		|_| {
			Box::pin(async {
				panic!("work must not run after a failed binding");
			})
		},
	)
	.await;
	assert_eq!(result, Err::<(), _>(AppError::DatabaseUnavailable));
	let c = pool.acquire().await;
	assert!(c.physical.uid.is_none() && c.physical.role.is_none());
}

#[tokio::test]
async fn reuse_after_success_and_failure()
{
	let pool = OneConnection::default();
	for uid in ["A", "B"]
	{
		let role = if uid == "A"
		{
			DbRole::Stu
		}
		else
		{
			DbRole::Tea
		};
		let result = run(pool.acquire().await, Some((uid, role)), move |c| {
			Box::pin(async move {
				assert_eq!(c.physical.current()?, uid);
				assert_eq!(c.physical.role, Some(role));
				assert!(c.physical.grade_reason.is_none());
				c.physical.grade_reason = Some("sensitive".into());
				if uid == "B"
				{
					return Err(AppError::DatabaseUnavailable);
				}
				Ok(())
			})
		})
		.await;
		assert_eq!(result.is_ok(), uid == "A");
		assert!(!pool.discarded.load(Ordering::SeqCst));
		let c = pool.acquire().await;
		assert!(
			c.physical.uid.is_none()
				&& c.physical.role.is_none()
				&& c.physical.grade_reason.is_none()
		);
	}
}

#[tokio::test]
async fn expiry_denies_access()
{
	let pool = OneConnection::default();
	let result = run(pool.acquire().await, Some(("A", DbRole::Stu)), |c| {
		Box::pin(async move {
			c.physical.expired = true;
			c.physical.current().map(|_| ())
		})
	})
	.await;
	assert_eq!(result, Err(AppError::Unauthorized));
}

#[tokio::test]
async fn cancellation_and_cleanup_failure_discard_the_connection()
{
	let pool = OneConnection::default();
	let timed = tokio::time::timeout(
		std::time::Duration::from_millis(10),
		run::<_, ()>(pool.acquire().await, Some(("A", DbRole::Stu)), |_| {
			Box::pin(std::future::pending())
		}),
	)
	.await;
	assert!(timed.is_err());
	assert!(pool.discarded.load(Ordering::SeqCst));
	let c = pool.acquire().await;
	assert!(c.physical.uid.is_none() && c.physical.role.is_none());
	let result = run(c, Some(("B", DbRole::Tea)), |c| {
		Box::pin(async move {
			c.physical.fail_reset = true;
			Ok(())
		})
	})
	.await;
	assert_eq!(result, Err(AppError::DatabaseUnavailable));
	assert!(pool.discarded.load(Ordering::SeqCst));
	assert!(pool.acquire().await.physical.uid.is_none());
}

// Requires a disposable MySQL 8 schema with the real identity procedure, the
// final_* roles and two distinct ACTIVE student fixtures. Never fall back to
// the application URL.
#[tokio::test]
#[ignore = "requires isolated MySQL schema scs_phase2_test and two ACTIVE student fixtures"]
async fn mysql_actor_isolation()
{
	use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};

	let url = std::env::var("SCS_TEST_DATABASE_URL").unwrap();
	let opts: MySqlConnectOptions = url.parse().unwrap();
	assert_eq!(opts.get_database(), Some("scs_phase2_test"));
	assert!(!opts.get_username().eq_ignore_ascii_case("root"));
	let a = std::env::var("SCS_TEST_ACTOR_A").unwrap();
	let b = std::env::var("SCS_TEST_ACTOR_B").unwrap();
	assert_ne!(a, b);
	let pool = MySqlPoolOptions::new()
		.max_connections(1)
		.connect_with(opts)
		.await
		.unwrap();
	let id: u64 = with_actor(&pool, &a, DbRole::Stu, |c| {
		Box::pin(async move {
			let active_role: String = sqlx::query_scalar("SELECT CAST(CURRENT_ROLE() AS CHAR)")
				.fetch_one(&mut **c)
				.await?;
			assert!(active_role.contains("final_stu"), "{active_role}");
			sqlx::query("SET @grade_reason = ?")
				.bind("private")
				.execute(&mut **c)
				.await?;
			Ok(sqlx::query_scalar("SELECT CONNECTION_ID()")
				.fetch_one(&mut **c)
				.await?)
		})
	})
	.await
	.unwrap();
	let check_clean = || async {
		let (conn_id, actor, role, reason): (u64, Option<String>, String, Option<String>) =
			sqlx::query_as(
				"SELECT CONNECTION_ID(), (SELECT uid FROM v_me), CAST(CURRENT_ROLE() AS CHAR), CAST(@grade_reason AS CHAR)",
			)
			.fetch_one(&pool)
			.await
			.unwrap();
		assert_eq!(conn_id, id);
		assert_eq!(role, "NONE");
		assert!(actor.is_none() && reason.is_none());
	};
	check_clean().await;
	let failed = with_actor(&pool, &b, DbRole::Stu, |c| {
		Box::pin(async move {
			sqlx::query("SELECT * FROM intentionally_missing_scs_test_table")
				.execute(&mut **c)
				.await?;
			Ok(())
		})
	})
	.await;
	assert_eq!(failed, Err(AppError::DatabaseUnavailable));
	check_clean().await;
	let (tx, rx) = tokio::sync::oneshot::channel();
	let waiting = with_actor::<()>(&pool, &a, DbRole::Stu, move |_| {
		Box::pin(async move {
			tx.send(()).unwrap();
			std::future::pending().await
		})
	});
	tokio::select! {
		result=waiting=>panic!("unexpected completion {result:?}"),
		ready=rx=>ready.unwrap(),
	}
	let replacement: u64 = sqlx::query_scalar("SELECT CONNECTION_ID()")
		.fetch_one(&pool)
		.await
		.unwrap();
	assert_ne!(replacement, id);
	pool.close().await;
}
