use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode
{
	let Ok(url) = std::env::var("SCS_BOOTSTRAP_DATABASE_URL")
	else
	{
		eprintln!("Set SCS_BOOTSTRAP_DATABASE_URL and run init-accounts.");
		return ExitCode::FAILURE;
	};
	match scs_backend::bootstrap::initialize_accounts(&url).await
	{
		Ok(count) =>
		{
			println!(
				"Initialized {count} account(s) with default initial password STGU@<uid>; password change is required at first login."
			);
			ExitCode::SUCCESS
		}
		Err(error) =>
		{
			eprintln!("Account initialization failed ({})", error.code());
			ExitCode::FAILURE
		}
	}
}
