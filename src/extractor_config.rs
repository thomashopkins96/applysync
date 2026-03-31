use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use regex::Regex;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PatternsConfig {
    pub email: String,
    pub name_before_email: String,
    pub signature_name: String,
    pub job_title: String,
    pub company_from_subject: String,
    pub company_from_body: String,
    pub date_iso: String,
    pub date_us_long: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CompanyConfig {
    pub strip_display_suffixes: Vec<String>,
    pub strip_email_suffixes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FollowUpConfig {
    pub trigger_words: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColumnConfig {
    pub header: String,
    pub field: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SheetConfig {
    pub columns: Vec<ColumnConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractorConfig {
    pub patterns: PatternsConfig,
    pub company: CompanyConfig,
    pub platforms: HashMap<String, String>,
    pub follow_up: FollowUpConfig,
    pub sheet: SheetConfig,
}

impl ExtractorConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        toml::from_str(&raw).context("failed to parse extract_config.toml")
    }
}

pub struct CompiledPatterns {
    pub email: Regex,
    pub name_before_email: Regex,
    pub signature_name: Regex,
    pub job_title: Regex,
    pub company_from_subject: Regex,
    pub company_from_body: Regex,
    pub date_iso: Regex,
    pub date_us_long: Regex,
}

impl CompiledPatterns {
    pub fn new(cfg: &PatternsConfig) -> Result<Self> {
        Ok(Self {
            email: compile(&cfg.email, "email")?,
            name_before_email: compile(&cfg.name_before_email, "name_before_email")?,
            signature_name: compile(&cfg.signature_name, "signature_name")?,
            job_title: compile(&cfg.job_title, "job_title")?,
            company_from_subject: compile(&cfg.company_from_subject, "company_from_subject")?,
            company_from_body: compile(&cfg.company_from_body, "company_from_body")?,
            date_iso: compile(&cfg.date_iso, "date_iso")?,
            date_us_long: compile(&cfg.date_us_long, "date_us_long")?,
        })
    }
}

fn compile(pattern: &str, name: &str) -> Result<Regex> {
    Regex::new(pattern)
        .with_context(|| format!("invalid regex for pattern '{name}': {pattern}"))
}

pub struct ExtractorRuntime {
    pub config: ExtractorConfig,
    pub patterns: CompiledPatterns,
    pub follow_up_regex: Regex,
}

impl ExtractorRuntime {
    pub fn new(config: ExtractorConfig) -> Result<Self> {
        let patterns = CompiledPatterns::new(&config.patterns)?;
        let follow_up_regex = build_follow_up_regex(&config.follow_up)?;
        Ok(Self { config, patterns, follow_up_regex })
    }

    pub fn enabled_columns(&self) -> impl Iterator<Item = &ColumnConfig> {
        self.config.sheet.columns.iter().filter(|c| c.enabled)
    }
}

fn build_follow_up_regex(cfg: &FollowUpConfig) -> Result<Regex> {
    let escaped: Vec<String> = cfg
        .trigger_words
        .iter()
        .map(|w| regex::escape(w))
        .collect();

    let pattern = format!(
        r"(?i)(?:{})[^.!?\n]{{0,120}}[.!?]",
        escaped.join("|")
    );

    Regex::new(&pattern).with_context(|| {
        format!("invalid follow-up regex build from config: {pattern}")
    })
}



