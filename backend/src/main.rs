use std::error::Error;

use scs_backend::app;
use scs_backend::config::Config;
use scs_backend::db;
use scs_backend::state::AppState;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main()
{
	let config = match Config::load()
	{
		Ok(config) => config,
		Err(error) =>
		{
			eprintln!("SCS backend configuration error: {error}");
			std::process::exit(1);
		}
	};

	if let Err(error) = init_tracing(&config.log_level)
	{
		eprintln!("SCS backend logging configuration error: {error}");
		std::process::exit(1);
	}

	if let Err(error) = run(config).await
	{
		tracing::error!(error = %error, "SCS backend startup failed");
		std::process::exit(1);
	}
}

fn init_tracing(log_level: &str) -> Result<(), Box<dyn Error + Send + Sync>>
{
	let filter = EnvFilter::try_new(log_level)?;
	tracing_subscriber::fmt()
		.with_env_filter(filter)
		.try_init()?;
	Ok(())
}

async fn run(config: Config) -> Result<(), Box<dyn Error>>
{
	let bind_addr = config.bind_addr;
	let pool = db::create_pool(&config.database_url)?;
	let state = AppState::new(config, pool);
	// 创建 MySQL 连接池，然后把 config 和 db 一起放进 AppState

	let listener = tokio::net::TcpListener::bind(bind_addr).await?; // TCP 监听器
	let local_addr = listener.local_addr()?;

	tracing::info!(
		%local_addr,
		version = env!("CARGO_PKG_VERSION"),
		"SCS backend listening"
	);

	axum::serve(listener, app(state)).await?; // 组装 Axum 应用
	Ok(())
}
