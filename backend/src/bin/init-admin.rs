use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode
{
	let args: Vec<_> = std::env::args().collect();
	let (Ok(url), [_, uid]) = (std::env::var("SCS_BOOTSTRAP_DATABASE_URL"), args.as_slice())
	else
	{
		eprintln!("Set SCS_BOOTSTRAP_DATABASE_URL and run init-admin <uid>.");
		return ExitCode::FAILURE;
	};
	let Ok(password) = rpassword::prompt_password("New administrator password: ")
	else
	{
		return ExitCode::FAILURE;
	};
	if !rpassword::prompt_password("Confirm password: ").is_ok_and(|s| s == password)
	{
		eprintln!("Password confirmation failed.");
		return ExitCode::FAILURE;
	}
	match scs_backend::bootstrap::initialize(&url, uid, password).await
	{
		Ok(()) => ExitCode::SUCCESS,
		Err(error) =>
		{
			eprintln!("Administrator initialization failed ({})", error.code());
			ExitCode::FAILURE
		}
	}
}
