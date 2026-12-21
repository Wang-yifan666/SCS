use std::env;
use std::fmt;
use std::net::SocketAddr;

const DEFAULT_BIND_ADDR: &str = "127.0.0.1:8080";
const DEFAULT_LOG_LEVEL: &str = "info";

/// Runtime configuration loaded from environment variables and the `.env` file.
///
/// `DATABASE_URL` is required and may contain credentials, so `Debug` is
/// implemented manually to keep it out of logs.
#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub log_level: String,
}

impl Config {
    /// Load `.env` (searching the current directory and its parents) and then
    /// read the process environment. Existing environment variables take
    /// precedence over values in `.env`.
    pub fn load() -> Result<Self, ConfigError> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(error) if error.not_found() => {}
            Err(_) => return Err(ConfigError::InvalidEnvFile),
        }

        Self::from_env()
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    fn from_lookup<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let database_url = required(&get, "DATABASE_URL")?;

        let bind_addr = optional(&get, "BIND_ADDR")
            .unwrap_or_else(|| DEFAULT_BIND_ADDR.to_owned())
            .parse()
            .map_err(|_| ConfigError::Invalid {
                name: "BIND_ADDR",
                reason: "must be a valid socket address such as 127.0.0.1:8080",
            })?;

        let log_level = optional(&get, "LOG_LEVEL").unwrap_or_else(|| DEFAULT_LOG_LEVEL.to_owned());

        Ok(Self {
            database_url,
            bind_addr,
            log_level,
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Config")
            .field("database_url", &"<redacted>")
            .field("bind_addr", &self.bind_addr)
            .field("log_level", &self.log_level)
            .finish()
    }
}

fn required<F>(get: &F, name: &'static str) -> Result<String, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    optional(get, name).ok_or(ConfigError::Missing { name })
}

fn optional<F>(get: &F, name: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    get(name)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    Missing {
        name: &'static str,
    },
    Invalid {
        name: &'static str,
        reason: &'static str,
    },
    InvalidEnvFile,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing { name } => write!(formatter, "{name} is required"),
            Self::Invalid { name, reason } => write!(formatter, "{name} is invalid: {reason}"),
            Self::InvalidEnvFile => formatter.write_str("failed to load .env"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config_from(values: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let values: HashMap<&str, &str> = values.iter().copied().collect();
        Config::from_lookup(|key| values.get(key).map(|value| (*value).to_owned()))
    }

    #[test]
    fn uses_defaults_when_optional_values_are_missing() {
        let config = config_from(&[("DATABASE_URL", "mysql://root@127.0.0.1:3306/scs")]).unwrap();

        assert_eq!(config.bind_addr, "127.0.0.1:8080".parse().unwrap());
        assert_eq!(config.log_level, "info");
    }

    #[test]
    fn reads_and_trims_custom_values() {
        let config = config_from(&[
            ("DATABASE_URL", " mysql://user:pass@127.0.0.1:3307/scs "),
            ("BIND_ADDR", "0.0.0.0:9090"),
            ("LOG_LEVEL", "debug"),
        ])
        .unwrap();

        assert_eq!(config.database_url, "mysql://user:pass@127.0.0.1:3307/scs");
        assert_eq!(config.bind_addr, "0.0.0.0:9090".parse().unwrap());
        assert_eq!(config.log_level, "debug");
    }

    #[test]
    fn rejects_missing_or_blank_database_url() {
        assert_eq!(
            config_from(&[]).unwrap_err(),
            ConfigError::Missing {
                name: "DATABASE_URL"
            }
        );
        assert_eq!(
            config_from(&[("DATABASE_URL", "  ")]).unwrap_err(),
            ConfigError::Missing {
                name: "DATABASE_URL"
            }
        );
    }

    #[test]
    fn rejects_invalid_bind_addr_without_echoing_its_value() {
        let error = config_from(&[
            ("DATABASE_URL", "mysql://root@127.0.0.1:3306/scs"),
            ("BIND_ADDR", "not-an-address"),
        ])
        .unwrap_err();

        assert!(matches!(
            &error,
            ConfigError::Invalid {
                name: "BIND_ADDR",
                ..
            }
        ));
        assert!(!error.to_string().contains("not-an-address"));
    }

    #[test]
    fn debug_representation_redacts_database_credentials() {
        let config = config_from(&[(
            "DATABASE_URL",
            "mysql://user:super-secret@127.0.0.1:3306/scs",
        )])
        .unwrap();

        let rendered = format!("{config:?}");

        assert!(!rendered.contains("super-secret"));
        assert!(!rendered.contains("mysql://"));
        assert!(rendered.contains("<redacted>"));
    }
}
