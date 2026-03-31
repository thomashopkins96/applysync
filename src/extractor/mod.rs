pub mod company;
pub mod contact;
pub mod date;
pub mod status;
pub mod title;

use crate::extractor_config::ExtractorRuntime;
use crate::gmail::thread::RawThread;
use crate::model::JobApplication;
use crate::search_config::SearchTerms;

pub fn extract(
    thread: &RawThread,
    terms: &SearchTerms,
    runtime: &ExtractorRuntime,
) -> JobApplication {
    let first = thread.messages.first();
    let last = thread.messages.last();

    let from = last.map(|m| m.from.as_str()).unwrap_or_default();
    let subject = last.map(|m| m.subject.as_str()).unwrap_or_default();
    let body = last.map(|m| m.body.as_str()).unwrap_or_default();

    let status_match = status::classify(subject, body, terms);

    JobApplication {
        id: None,
        thread_id: thread.thread_id.clone(),
        job_title: title::extract(subject, body, runtime),
        company: company::extract(from, subject, body, runtime),
        position_role: title::extract(subject, body, runtime),
        where_applied: detect_platform(from, body, runtime),
        date_applied: first.and_then(|m| m.date).map(|dt| dt.date_naive()),
        status: status_match.status,
        status_context: status_match.context,
        last_contact_date: last.and_then(|m| m.date).map(|dt| dt.date_naive()),
        last_correspondence_summary: last.map(|m| summarize(&m.body)),
        point_of_contact: contact::extract(from, body, runtime),
        follow_up_tasks: extract_follow_ups(body, runtime),
    }
}

fn detect_platform(from: &str, body: &str, runtime: &ExtractorRuntime) -> Option<String> {
    let haystack = format!("{} {}", from.to_lowercase(), body.to_lowercase());
    runtime
        .config
        .platforms
        .iter()
        .find(|(domain, _)| haystack.contains(domain.as_str()))
        .map(|(_, label)| label.clone())
}

fn extract_follow_ups(body: &str, runtime: &ExtractorRuntime) -> Vec<String> {
    runtime
        .follow_up_regex
        .find_iter(body)
        .map(|m| m.as_str().trim().to_string())
        .collect()
}

fn summarize(body: &str) -> String {
    body.lines()
        .filter(|l| !l.trim_start().starts_with('>'))
        .filter(|l| !l.trim().is_empty())
        .take(6)
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(300)
        .collect()
}
