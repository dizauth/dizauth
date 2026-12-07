use std::{env, net::SocketAddr, str::FromStr};

use anyhow::{Context, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub rest_addr: SocketAddr,
    pub log_filter: String,
    pub log_format: LogFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFormat {
    Json,
    Pretty,
}

impl FromStr for LogFormat {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "json" => Ok(Self::Json),
            "pretty" => Ok(Self::Pretty),
            _ => anyhow::bail!("DIZAUTH_LOG_FORMAT must be `json` or `pretty`, got `{value}`"),
        }
    }
}

impl Config {
    /// Loads daemon configuration from `DIZAUTH_*` environment variables.
    pub fn from_env() -> Result<Self> {
        let rest_addr = read("DIZAUTH_REST_ADDR", "127.0.0.1:8080")
            .parse()
            .context("invalid DIZAUTH_REST_ADDR; expected HOST:PORT")?;
        let log_filter = read("DIZAUTH_LOG_FILTER", "info");
        let log_format = read("DIZAUTH_LOG_FORMAT", "pretty").parse()?;

        Ok(Self {
            rest_addr,
            log_filter,
            log_format,
        })
    }
}

fn read(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

#[cfg(test)]
mod tests {
    use super::LogFormat;
    use std::str::FromStr;

    #[test]
    fn parses_supported_log_formats() {
        assert_eq!(LogFormat::from_str("json").unwrap(), LogFormat::Json);
        assert_eq!(LogFormat::from_str("pretty").unwrap(), LogFormat::Pretty);
    }

    #[test]
    fn rejects_unknown_log_format() {
        assert!(LogFormat::from_str("plain").is_err());
    }
}
