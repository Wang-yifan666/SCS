use crate::auth::validate_uid;
use crate::error::{AppError, from_database};

pub(crate) mod cohorts;
pub(crate) mod courses;
pub(crate) mod majors;
pub(crate) mod offerings;
pub(crate) mod people;
pub(crate) mod prereqs;
pub(crate) mod reports;
pub(crate) mod rights;
pub(crate) mod rooms;
pub(crate) mod slots;
pub(crate) mod terms;

pub(super) fn validate_text(value: &str, max_chars: usize) -> Result<String, AppError>
{
	let value = value.trim();
	if value.is_empty() || value.chars().count() > max_chars || value.chars().any(char::is_control)
	{
		return Err(AppError::InvalidInput);
	}
	Ok(value.to_owned())
}

pub(super) fn validate_account_uid(value: &str) -> Result<String, AppError>
{
	let value = value.trim();
	validate_uid(value)?;
	Ok(value.to_owned())
}

pub(super) fn validate_date(value: &str) -> Result<String, AppError>
{
	let value = value.trim();
	let bytes = value.as_bytes();
	if bytes.len() != 10
		|| bytes[4] != b'-'
		|| bytes[7] != b'-'
		|| !bytes
			.iter()
			.enumerate()
			.all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
	{
		return Err(AppError::InvalidInput);
	}
	let year: u32 = value[0..4].parse().map_err(|_| AppError::InvalidInput)?;
	let month: u32 = value[5..7].parse().map_err(|_| AppError::InvalidInput)?;
	let day: u32 = value[8..10].parse().map_err(|_| AppError::InvalidInput)?;
	if !(2000..=2100).contains(&year) || !(1..=12).contains(&month)
	{
		return Err(AppError::InvalidInput);
	}
	let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
	let days = match month
	{
		2 if leap => 29,
		2 => 28,
		4 | 6 | 9 | 11 => 30,
		_ => 31,
	};
	if day == 0 || day > days
	{
		return Err(AppError::InvalidInput);
	}
	Ok(value.to_owned())
}

pub(super) fn validate_datetime(value: &str) -> Result<String, AppError>
{
	let value = value.trim();
	if !value.is_ascii() || (value.len() != 16 && value.len() != 19)
	{
		return Err(AppError::InvalidInput);
	}
	let separator = value.as_bytes()[10];
	if separator != b'T' && separator != b' '
	{
		return Err(AppError::InvalidInput);
	}
	let date = validate_date(&value[..10])?;
	let time = &value[11..];
	let bytes = time.as_bytes();
	let short = time.len() == 5;
	if (bytes[2] != b':') || (!short && bytes[5] != b':')
	{
		return Err(AppError::InvalidInput);
	}
	if !bytes
		.iter()
		.enumerate()
		.all(|(index, byte)| index == 2 || (!short && index == 5) || byte.is_ascii_digit())
	{
		return Err(AppError::InvalidInput);
	}
	let hour: u32 = time[0..2].parse().map_err(|_| AppError::InvalidInput)?;
	let minute: u32 = time[3..5].parse().map_err(|_| AppError::InvalidInput)?;
	let second: u32 = if short
	{
		0
	}
	else
	{
		time[6..8].parse().map_err(|_| AppError::InvalidInput)?
	};
	if hour > 23 || minute > 59 || second > 59
	{
		return Err(AppError::InvalidInput);
	}
	Ok(format!("{date} {hour:02}:{minute:02}:{second:02}"))
}

pub(super) fn map_write_error(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
	{
		if database.is_unique_violation()
		{
			return AppError::ResourceConflict;
		}
		if database.is_foreign_key_violation()
		{
			return AppError::RecordNotFound;
		}
		if database.is_check_violation()
			|| matches!(
				database.kind(),
				sqlx::error::ErrorKind::NotNullViolation | sqlx::error::ErrorKind::CheckViolation
			)
		{
			return AppError::InvalidInput;
		}
	}
	from_database(error)
}

pub(super) fn map_delete_error(error: sqlx::Error) -> AppError
{
	if let sqlx::Error::Database(database) = &error
		&& database.is_foreign_key_violation()
	{
		return AppError::ResourceConflict;
	}
	if let sqlx::Error::Database(database) = &error
		&& (database.is_unique_violation())
	{
		return AppError::ResourceConflict;
	}
	from_database(error)
}

#[cfg(test)]
mod tests
{
	use super::*;

	#[test]
	fn text_validation_trims_and_rejects_empty_long_or_control_input()
	{
		assert_eq!(validate_text("  王老师  ", 40).unwrap(), "王老师");
		assert!(validate_text("   ", 40).is_err());
		assert!(validate_text("a".repeat(41).as_str(), 40).is_err());
		assert!(validate_text("王\n老师", 40).is_err());
	}

	#[test]
	fn date_and_datetime_validation_accepts_iso_input()
	{
		assert_eq!(validate_date("2026-02-28").unwrap(), "2026-02-28");
		assert_eq!(validate_date("2028-02-29").unwrap(), "2028-02-29");
		assert_eq!(
			validate_datetime("2027-01-04T08:30").unwrap(),
			"2027-01-04 08:30:00"
		);
		assert_eq!(
			validate_datetime("2027-01-04T08:30:15").unwrap(),
			"2027-01-04 08:30:15"
		);
		for value in [
			"2026-02-29",
			"2026-13-01",
			"2026-1-01",
			"2026-02-30",
			"1111-02-22",
			"1999-12-31",
			"2101-01-01",
		]
		{
			assert!(validate_date(value).is_err(), "{value}");
		}
		assert_eq!(validate_date("2000-01-01").unwrap(), "2000-01-01");
		assert_eq!(validate_date("2100-12-31").unwrap(), "2100-12-31");
		for value in [
			"2027-01-04T24:00:00",
			"2027-01-04T08:60:00",
			"2027-01-04T08:30:60",
			"2027-01-04 8:30",
			"2027-01-04",
		]
		{
			assert!(validate_datetime(value).is_err(), "{value}");
		}
	}
}
