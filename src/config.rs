use anyhow::{Context, Result};
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub imap_config: ImapConfig,
    pub llm_config: LlmConfig,
    pub database_url: String,
}

#[derive(Debug, Clone)]
pub struct ImapConfig {
    pub server: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub endpoint: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            imap_config: ImapConfig {
                server: env::var("IMAP_SERVER")
                    .context("IMAP_SERVER not set")?,
                port: env::var("IMAP_PORT")
                    .unwrap_or_else(|_| "993".to_string())
                    .parse()
                    .context("Invalid IMAP_PORT")?,
                username: env::var("IMAP_USERNAME")
                    .context("IMAP_USERNAME not set")?,
                password: env::var("IMAP_PASSWORD")
                    .context("IMAP_PASSWORD not set")?,
            },
            llm_config: LlmConfig {
                endpoint: env::var("LLM_ENDPOINT")
                    .unwrap_or_else(|_| "http://localhost:11434/api/generate".to_string()),
                model: env::var("LLM_MODEL")
                    .unwrap_or_else(|_| "llama2".to_string()),
                api_key: env::var("LLM_API_KEY").ok(),
            },
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://data.db".to_string()),
        })
    }
}
