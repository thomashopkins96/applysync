use anyhow::{Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, TimeZone, Utc};
use google_gmail1::api::MessagePart;

use super::GmailHub;

#[derive(Debug, Clone)]
pub struct RawMessage {
    pub message_id: String,
    pub subject: String,
    pub from: String,
    pub date: Option<DateTime<Utc>>,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct RawThread {
    pub thread_id: String,
    pub messages: Vec<RawMessage>,
}

pub async fn fetch_thread(hub: &GmailHub, thread_id: &str) -> Result<RawThread> {
    let (_, thread) = hub
        .users()
        .threads_get("me", thread_id)
        .format("full")
        .doit()
        .await
        .with_context(|| format!("failed to fetch thread {thread_id}"))?;

    let messages = thread
        .messages
        .unwrap_or_default()
        .into_iter()
        .map(parse_message)
        .collect::<Result<Vec<_>>>()?;

    Ok(RawThread {
        thread_id: thread_id.to_string(),
        messages,
    })
}

fn parse_message(msg: google_gmail1::api::Message) -> Result<RawMessage> {
    let message_id = msg.id.unwrap_or_default();
    let internal_date = msg.internal_date.unwrap_or(0);
    let date = Utc.timestamp_millis_opt(internal_date).single();

    let headers = msg
        .payload
        .as_ref()
        .and_then(|p| p.headers.as_ref())
        .map(|h| h.as_slice())
        .unwrap_or_default();

    let subject = find_header(headers, "Subject").unwrap_or_default();
    let from = find_header(headers, "From").unwrap_or_default();

    let body = msg.payload.map(|p| extract_body(&p)).unwrap_or_default();

    Ok(RawMessage { message_id, subject, from, date, body })
}

fn find_header(headers: &[google_gmail1::api::MessagePartHeader], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|h| {
            h.name
                .as_deref()
                .map(|n| n.eq_ignore_ascii_case(name))
                .unwrap_or(false)
        })
        .and_then(|h| h.value.clone())
}

fn extract_body(part: &MessagePart) -> String {
    if let Some(mime) = &part.mime_type {
        if mime == "text/plain" {
            return decode_part(part);
        }
        if mime == "text/html" {
            return strip_html(&decode_part(part));
        }
    }

    if let Some(parts) = &part.parts {
        for child in parts {
            if child.mime_type.as_deref() == Some("text/plain") {
                return decode_part(child);
            }
        }
        for child in parts {
            let text = extract_body(child);
            if !text.is_empty() {
                return text;
            }
        }
    }

    String::new()
}

fn decode_part(part: &MessagePart) -> String {
    part.body
        .as_ref()
        .and_then(|b| b.data.as_ref())
        .and_then(|data| URL_SAFE_NO_PAD.decode(data).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

fn strip_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}
