use anyhow::{Context, Result};
use google_sheets4::api::{
    Sheet,
    SheetProperties,
    Spreadsheet,
    SpreadsheetProperties,
};

use super::SheetsHub;

pub async fn create_spreadsheet(hub: &SheetsHub, headers: &[&str]) -> Result<String> {
    let spreadsheet = Spreadsheet {
        properties: Some(SpreadsheetProperties {
            title: Some("Job Applications".to_string()),
            ..SpreadsheetProperties::default()
        }),
        sheets: Some(vec![Sheet {
            properties: Some(SheetProperties {
                title: Some("Sheet1".to_string()),
                sheet_id: Some(0),
                ..SheetProperties::default()
            }),
            ..Sheet::default()
        }]),
        ..Spreadsheet::default()
    };

    let (_, created): (_, google_sheets4::api::Spreadsheet) = hub
        .spreadsheets()
        .create(spreadsheet)
        .doit()
        .await
        .context("failed to create spreadsheet")?;

    let spreadsheet_id = created
        .spreadsheet_id
        .context("spreadsheet created by ID missing")?;

    write_header_row(hub, &spreadsheet_id, headers).await?;

    tracing::info!(spreadsheet_id, "spreadsheet created");
    Ok(spreadsheet_id)
}

async fn write_header_row(hub: &SheetsHub, spreadsheet_id: &str, headers: &[&str]) -> Result<()> {
    let row: Vec<serde_json::Value> = headers
        .iter()
        .map(|h| serde_json::Value::String(h.to_string()))
        .collect();

    let value_range = google_sheets4::api::ValueRange {
        values: Some(vec![row]),
        ..google_sheets4::api::ValueRange::default()
    };

    hub.spreadsheets()
        .values_append(value_range, spreadsheet_id, "Sheet1!A1")
        .value_input_option("RAW")
        .insert_data_option("INSERT_ROWS")
        .doit()
        .await
        .context("failed to write header row")?;

    Ok(())
}
