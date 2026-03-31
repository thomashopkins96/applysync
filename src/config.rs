use std::path::PathBuf;

use anyhow::Context;
use chrono::NaiveDate;

#[derive(Debug, Clone)]

pub struct Config {
    pub credentials_path: PathBuf,
    pub token_cache_path: PathBuf,
    pub db_path: PathBuf,
    pub search_config_path: PathBuf,
    pub extractor_config_path: PathBuf,
    pub gmail_query_after: NaiveDate,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let credentials_path = PathBuf::from(
            std::env::var("CREDENTIALS_PATH")
                .context("CREDENTIALS_PATH not set")?,
        );

        let token_cache_path = PathBuf::from(
            std::env::var("TOKEN_CACHE_PATH")
                .context("TOKEN_CACHE_PATH not set")?,
        );

        let db_path = resolve_path(
            std::env::var("DB_PATH").unwrap_or_else(|_| {
                dirs::data_local_dir()
                    .unwrap_or_else(|| PathBuf::from("/tmp"))
                    .join("job_tracker")
                    .join("jobs.db")
                    .to_string_lossy()
                    .to_string()
            }),
        );

        let search_config_path = PathBuf::from(
            std::env::var("SEARCH_CONFIG_PATH")
                .unwrap_or_else(|_| "search_config.toml".to_string()),
        );

        let extractor_config_path = PathBuf::from(
            std::env::var("EXTRACTOR_CONFIG_PATH")
                .unwrap_or_else(|_| "extract_config_path.toml".to_string()),
        );

        Ok(Self {
            credentials_path,
            token_cache_path,
            db_path,
            search_config_path,
            extractor_config_path,
            gmail_query_after: NaiveDate::from_ymd_opt(2026, 3, 14).unwrap(),
        })
    }
}

fn resolve_path(raw: String) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join(rest)
    } else {
        PathBuf::from(raw)
    }
}
