use sqlx::postgres::PgConnectOptions;
use std::str::FromStr;
use url::Url;

pub struct RuntimeConfig {
    pub database_options: PgConnectOptions,
    pub agent_id: String,
}

impl RuntimeConfig {
    pub fn from_env() -> Result<Self, &'static str> {
        let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required")?;
        let agent_id = std::env::var("KNOWX_AGENT_ID").map_err(|_| "KNOWX_AGENT_ID is required")?;
        if !valid_agent_id(&agent_id) {
            return Err(
                "KNOWX_AGENT_ID must be 1-64 characters, starting with a lowercase letter and followed by lowercase letters, digits, _ or -",
            );
        }
        Ok(Self {
            database_options: database_options(&url)?,
            agent_id,
        })
    }
}

pub fn migration_database_options() -> Result<PgConnectOptions, &'static str> {
    let url = std::env::var("MIGRATION_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .map_err(|_| "MIGRATION_DATABASE_URL or DATABASE_URL is required")?;
    database_options(&url)
}

fn database_options(raw: &str) -> Result<PgConnectOptions, &'static str> {
    let parsed = Url::parse(raw).map_err(|_| "invalid PostgreSQL connection URL")?;
    if !matches!(parsed.scheme(), "postgres" | "postgresql")
        || parsed.host_str().is_none()
        || parsed.username().is_empty()
        || parsed.path().trim_matches('/').is_empty()
    {
        return Err("PostgreSQL URL needs scheme, host, user, and database name");
    }
    let local = matches!(parsed.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    let mut ssl_mode = None;
    for (key, value) in parsed.query_pairs() {
        match key.as_ref() {
            "sslmode" if ssl_mode.is_none() => ssl_mode = Some(value.into_owned()),
            "sslmode" | "ssl-mode" | "host" | "hostaddr" | "port" | "dbname" | "user"
            | "password" => return Err("PostgreSQL URL contains an overriding connection option"),
            _ => {}
        }
    }
    if !matches!(
        ssl_mode.as_deref(),
        Some("require" | "verify-ca" | "verify-full")
    ) && !(local && ssl_mode.as_deref() == Some("disable"))
    {
        return Err(
            "PostgreSQL URL must include sslmode=require or stronger (or disable for loopback)",
        );
    }
    PgConnectOptions::from_str(raw).map_err(|_| "invalid PostgreSQL connection options")
}

fn valid_agent_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    (1..=64).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_agent_ids() {
        assert!(valid_agent_id("claude-code"));
        assert!(valid_agent_id("codex_2"));
        assert!(!valid_agent_id(""));
        assert!(!valid_agent_id("A"));
        assert!(!valid_agent_id("agent with spaces"));
        assert!(!valid_agent_id(&"a".repeat(65)));
    }

    #[test]
    fn validates_database_url_without_revealing_it() {
        assert!(database_options("postgresql://user:secret@localhost/db?sslmode=require").is_ok());
        assert!(database_options("postgresql://user:secret@localhost/db?sslmode=disable").is_ok());
        assert!(
            database_options("postgresql://user:secret@example.com/db?sslmode=disable").is_err()
        );
        assert!(
            database_options(
                "postgresql://user:secret@example.com/db?sslmode=require&sslmode=disable"
            )
            .is_err()
        );
        assert!(
            database_options(
                "postgresql://user:secret@localhost/db?sslmode=disable&host=example.com"
            )
            .is_err()
        );
        assert!(database_options("postgresql://user:secret@localhost/db").is_err());
        assert!(database_options("https://user:secret@localhost/db?sslmode=require").is_err());
        assert!(database_options("postgresql://user:secret@localhost/?sslmode=require").is_err());
    }

    #[test]
    fn rejects_tls_downgrades_and_connection_overrides() {
        assert!(
            database_options("postgresql://user:secret@example.com/db?sslmode=verify-ca").is_ok()
        );
        assert!(
            database_options("postgresql://user:secret@example.com/db?sslmode=verify-full").is_ok()
        );
        assert!(
            database_options("postgresql://user:secret@example.com/db?sslmode=prefer").is_err()
        );
        assert!(
            database_options(
                "postgresql://user:secret@example.com/db?sslmode=require&ssl-mode=disable"
            )
            .is_err()
        );
        assert!(
            database_options(
                "postgresql://user:secret@example.com/db?sslmode=require&hostaddr=127.0.0.1"
            )
            .is_err()
        );
        assert!(database_options("postgresql://user:secret@[::1]/db?sslmode=disable").is_ok());
        assert!(
            database_options("postgresql://user:secret@localhost.example.com/db?sslmode=disable")
                .is_err()
        );

        let error = database_options(
            "postgresql://user:sensitive@example.com/db?sslmode=require&port=6543",
        )
        .err();
        assert!(error.is_some_and(|message| !message.contains("sensitive")));
    }
}
