use crate::extractor_config::ExtractorRuntime;

pub fn extract(subject: &str, body: &str, runtime: &ExtractorRuntime) -> Option<String> {
    runtime.patterns.job_title
        .captures(subject)
        .or_else(|| runtime.patterns.job_title.captures(body))
        .map(|c| clean(&c[1]))
}

fn clean(raw: &str) -> String {
    let trimmed = raw
        .split(" at ")
        .next()
        .unwrap_or(raw)
        .split(" with ")
        .next()
        .unwrap_or(raw);
    trimmed.trim().to_string()
}
