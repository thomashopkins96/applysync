use anyhow::{Context, Result};
use chrono::NaiveDate;

use crate::search_config::SearchTerms;
use super::GmailHub;

pub async fn list_all_thread_ids(
    hub: &GmailHub,
    query: &str,
) -> Result<Vec<String>> {
    let mut thread_ids = Vec::new();
    let mut page_token: Option<String> = None;

    loop {
        let mut call = hub
            .users()
            .threads_list("me")
            .q(query)
            .max_results(100);

        if let Some(ref token) = page_token {
            call = call.page_token(token);
        }

        let (_, response) = call
            .doit()
            .await
            .context("failed to list Gmail threads")?;

        if let Some(threads) = response.threads {
            for t in threads {
                if let Some(id) = t.id {
                    thread_ids.push(id);
                }
            }
        }

        match response.next_page_token {
            Some(token) => page_token = Some(token),
            None => break,
        }
    }

    tracing::info!(count = thread_ids.len(), "found threads matching query");
    Ok(thread_ids)
}

pub fn build_query(after_date: &NaiveDate, terms: &SearchTerms) -> String {
    let after = after_date.format("%Y/%m/%d");
    let subjects: Vec<String> = terms
        .all_subject_terms()
        .iter()
        .map(|t| format!("subject:\"{}\"", t))
        .collect();

    format!("after:{} ({})", after, subjects.join(" OR "))
}
