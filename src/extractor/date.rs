use chrono::{NaiveDate, TimeZone, Utc};

use crate::extractor_config::ExtractorRuntime;

const MONTHS: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

pub fn from_internal_date(millis: i64) -> Option<NaiveDate> {
    Utc.timestamp_millis_opt(millis)
        .single()
        .map(|dt| dt.date_naive())
}

pub fn from_text(text: &str, runtime: &ExtractorRuntime) -> Option<NaiveDate> {
    let p = &runtime.patterns;

    if let Some(caps) = p.date_iso.captures(text) {
        let y = caps[1].parse().ok()?;
        let m = caps[2].parse().ok()?;
        let d = caps[3].parse().ok()?;
        return NaiveDate::from_ymd_opt(y, m, d);
    }

    if let Some(caps) = p.date_us_long.captures(text) {
        let month_idx = MONTHS
            .iter()
            .position(|&mo| mo == caps[1].to_lowercase())?;
        let m = (month_idx + 1) as u32;
        let d: u32 = caps[2].parse().ok()?;
        let y: i32 = caps[3].parse().ok()?;
        return NaiveDate::from_ymd_opt(y, m, d);
    }

    None
}
