use crate::extractor_config::{CompanyConfig, ExtractorRuntime};

pub fn extract(from: &str, subject: &str, body: &str, runtime: &ExtractorRuntime) -> Option<String> {
    let cfg = &runtime.config.company;
    let p = &runtime.patterns;

    from_display_name(from, cfg)
        .or_else(|| from_domain(from, cfg))
        .or_else(|| p.company_from_subject.captures(subject).map(|c| normalize(&c[1], cfg)))
        .or_else(|| p.company_from_body.captures(body).map(|c| normalize(&c[1], cfg)))
}

fn from_display_name(from: &str, cfg: &CompanyConfig) -> Option<String> {
    let name = from.find('<').map(|i| from[..i].trim())?;
    if name.is_empty() { return None; }
    Some(normalize(name, cfg))
}

fn from_domain(from: &str, cfg: &CompanyConfig) -> Option<String> {
    let email = match (from.find('<'), from.find('>')) {
        (Some(s), Some(e)) => &from[s + 1..e],
        _ => from.trim(),
    };

    let lower = email.to_lowercase();
    if cfg.strip_email_suffixes.iter().any(|p| lower.starts_with(p.as_str())) {
        return None;
    }

    let label = email.split('@').nth(1)?.split('.').next()?;
    let mut name = label.to_string();
    name.get_mut(0..1)?.make_ascii_uppercase();
    Some(name)
}

fn normalize(raw: &str, cfg: &CompanyConfig) -> String {
    let lower = raw.to_lowercase();
    let trimmed = cfg
        .strip_display_suffixes
        .iter()
        .fold(lower.as_str(), |s, suffix| {
            s.strip_suffix(suffix.as_str()).unwrap_or(s)
        })
        .trim();

    let mut result = trimmed.to_string();
    if let Some(first) = result.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    result
}
