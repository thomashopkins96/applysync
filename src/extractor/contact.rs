use crate::extractor_config::ExtractorRuntime;
use crate::model::ContactInfo;

pub fn extract(from: &str, body: &str, runtime: &ExtractorRuntime) -> Option<ContactInfo> {
    let p = &runtime.patterns;
    let email = p.email.find(from).map(|m| m.as_str().to_string());
    let name = p.name_before_email
        .captures(from)
        .map(|c| c[1].trim().to_string())
        .or_else(|| {
            p.signature_name
                .captures(body)
                .map(|c| c[1].trim().to_string())
        });

    if name.is_none() && email.is_none() {
        return None;
    }
    Some(ContactInfo { name, email })
}
