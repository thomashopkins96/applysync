use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct TermGroup {
    pub subject_terms: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchTerms {
    pub general: TermGroup,
    pub applied: TermGroup,
    pub screening: TermGroup,
    pub interview: TermGroup,
    pub offer: TermGroup,
    pub rejected: TermGroup,
    pub withdrawn: TermGroup,
}

impl SearchTerms {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        toml::from_str(&raw).context("failed to parse search_config.toml")
    }

    pub fn all_subject_terms(&self) -> Vec<&str> {
        [
            &self.general,
            &self.applied,
            &self.screening,
            &self.interview,
            &self.offer,
            &self.rejected,
            &self.withdrawn,
        ]
        .iter()
        .flat_map(|g| g.subject_terms.iter().map(String::as_str))
        .collect()
    }
}
