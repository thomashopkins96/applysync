use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::Config;

pub async fn run_sync(config: &Config) -> Result<()> {
    let _ = config;
    todo!("Phase 2: rewrite to SQLite")
}

pub fn reset_state(config: &Config) -> Result<()> {
    let _ = config;
    todo!("Phase 2: rewrite to SQLite")
}

pub fn print_status(config: &Config) -> Result<()> {
    let _ = config;
    todo!("Phase 2: rewrite to SQLite")
}
