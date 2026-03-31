use crate::model::Status;
use crate::search_config::SearchTerms;

pub struct StatusMatch {
    pub status: Status,
    pub context: Option<String>,
}

pub fn classify(subject: &str, body: &str, terms: &SearchTerms) -> StatusMatch {
    let groups: &[(&[String], Status)] = &[
        (&terms.rejected.subject_terms, Status::Rejected),
        (&terms.offer.subject_terms, Status::Offer),
        (&terms.interview.subject_terms, Status::Interview),
        (&terms.screening.subject_terms, Status::Screening),
        (&terms.withdrawn.subject_terms, Status::Withdrawn),
        (&terms.applied.subject_terms, Status::Applied),
    ];

    for (term_list, status) in groups {
        for term in *term_list {
            if let Some(ctx) = find_sentence_containing(subject, term) {
                return StatusMatch { status: status.clone(), context: Some(ctx) };
            }
            if let Some(ctx) = find_sentence_containing(body, term) {
                return StatusMatch { status: status.clone(), context: Some(ctx) };
            }
        }
    }

    StatusMatch { status: Status::Unknown, context: None }
}

fn find_sentence_containing(text: &str, term: &str) -> Option<String> {
    let lower_text = text.to_lowercase();
    let lower_term = term.to_lowercase();

    let match_pos = lower_text.find(&lower_term)?;

    let start = text[..match_pos]
        .rfind(|c| matches!(c, '.' | '!' | '?' | '\n'))
        .map(|i| i + 1)
        .unwrap_or(0);

    let end = text[match_pos..]
        .find(|c| matches!(c, '.' | '!' | '?' | '\n'))
        .map(|i| match_pos + i + 1)
        .unwrap_or(text.len());

    let sentence = text[start..end].trim().to_string();

    if sentence.is_empty() {
        None
    } else {
        Some(sentence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_sentence_mid_paragraph() {
        let body = "We reviewed your profile. Unfortunately, we won't be moving forward. Thank you.";
        let result = find_sentence_containing(body, "unfortunately");
        assert_eq!(result, Some("Unfortunately, we won't be moving forward.".to_string()));
    }

    #[test]
    fn returns_none_when_absent() {
        let body = "Looking forward to speaking with you.";
        assert!(find_sentence_containing(body, "unfortunately").is_none());
    }

    #[test]
    fn handles_terms_at_start_of_text() {
        let body = "Interview scheduled for Monday at 3pm.";
        let result = find_sentence_containing(body, "interview");
        assert_eq!(result, Some("Interview scheduled for Monday at 3pm".to_string()));
    }
}
