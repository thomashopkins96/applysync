use std::collections::HashMap;

use anyhow::{Context, Result};
use google_sheets4::api::{ValueRange};

use crate::extractor_config::ColumnConfig;
use crate::model::JobApplication;

use super::SheetsHub;

pub async fn upsert_rows(hub: &SheetsHub, spreadsheet_id: &str, applications: &[JobApplication], columns: &[&ColumnConfig]) -> Result<()> {
    if applications.is_empty() {
        return Ok(());
    }

    let existing = read_thread_index(hub, spreadsheet_id, columns.len()).await?;

    let mut updates: Vec<(usize, Vec<String>)> = Vec::new();
    let mut inserts: Vec<Vec<String>> = Vec::new();

    for app in applications {
        let row = application_to_row(app, columns);
        if let Some(&row_index) = existing.get(&app.thread_id) {
            updates.push((row_index, row));
        } else {
            inserts.push(row);
        }
    }

    if !updates.is_empty() {
        batch_update(hub, spreadsheet_id, updates).await?;
    }

    if !inserts.is_empty() {
        batch_insert(hub, spreadsheet_id, inserts).await?;
    }

    Ok(())
}

async fn batch_update(hub: &SheetsHub, spreadsheet_id: &str, updates: Vec<(usize, Vec<String>)>) -> Result<()> {
    let data: Vec<google_sheets4::api::ValueRange> = updates
        .into_iter()
        .map(|(row_index, values)| google_sheets4::api::ValueRange {
            range: Some(format!("Sheet1!A{row_index}")),
            values: Some(vec![values.into_iter().map(json_str).collect()]),
            ..google_sheets4::api::ValueRange::default()
        })
        .collect();

    let request = google_sheets4::api::BatchUpdateValuesRequest {
        data: Some(data),
        value_input_option: Some("RAW".to_string()),
        ..Default::default()
    };

    hub.spreadsheets()
        .values_batch_update(request, spreadsheet_id)
        .doit()
        .await
        .context("failed to batch update rows")?;

    Ok(())
}

async fn read_thread_index(hub: &SheetsHub, spreadsheet_id: &str, num_columns: usize) -> Result<HashMap<String, usize>> {
    let last_col = col_letter(num_columns);
    let range = format!("Sheet1!A:{last_col}");

    let (_, response) = hub
        .spreadsheets()
        .values_get(spreadsheet_id, &range)
        .doit()
        .await
        .context("failed to read sheet values")?;

    let mut index = HashMap::new();
    let rows = response.values.unwrap_or_default();

    for (i, row) in rows.iter().enumerate().skip(1) {
        if let Some(thread_id) = row.last().and_then(|v| v.as_str()) {
            if !thread_id.is_empty() {
                index.insert(thread_id.to_string(), i + 1);
            }
        }
    }

    Ok(index)
}

async fn batch_insert(hub: &SheetsHub, spreadsheet_id: &str, inserts: Vec<Vec<String>>) -> Result<()> {
    let rows: Vec<Vec<serde_json::Value>> = inserts
        .into_iter()
        .map(|row| row.into_iter().map(json_str).collect())
        .collect();

    let value_range = ValueRange {
        range: Some("Sheet1!A1".to_string()),
        values: Some(rows),
        ..google_sheets4::api::ValueRange::default()
    };

    hub.spreadsheets()
        .values_append(value_range, spreadsheet_id, "Sheet1!A1")
        .value_input_option("RAW")
        .insert_data_option("INSERT_ROWS")
        .doit()
        .await
        .context("failed to append rows")?;

    Ok(())
}

pub fn application_to_row(app: &JobApplication, columns: &[&ColumnConfig]) -> Vec<String> {
    columns.iter().map(|col| field_value(app, &col.field)).collect()
}

fn field_value(app: &JobApplication, field: &str) -> String {
    match field {
        "job_title" => opt(&app.job_title),
        "company" => opt(&app.company),
        "position_role" => opt(&app.position_role),
        "where_applied" => opt(&app.where_applied),
        "date_applied" => app.date_applied.map(|d| d.to_string()).unwrap_or_default(),
        "status" => app.status.as_str().to_string(),
        "status_context" => opt(&app.status_context),
        "last_contact_date" => app.last_contact_date.map(|d| d.to_string()).unwrap_or_default(),
        "last_correspondence_summary" => opt(&app.last_correspondence_summary),
        "point_of_contact" => app.point_of_contact.as_ref().map(|c| {
            format!(
                "{}{}",
                c.name.as_deref().unwrap_or(""),
                c.email.as_ref().map(|e| format!(" <{e}>")).unwrap_or_default()
            )
        }).unwrap_or_default(),
        "follow_up_tasks" => app.follow_up_tasks.join("; "),
        "thread_id" => app.thread_id.clone(),
        _ => String::new(),
    }
}

fn opt(v: &Option<String>) -> String {
    v.clone().unwrap_or_default()
}

fn col_letter(n: usize) -> String {
    let mut result = String::new();
    let mut n = n;
    while n > 0 {
        n -= 1;
        result.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    result
}

fn json_str(s: String) -> serde_json::Value {
    serde_json::Value::String(s)
}
