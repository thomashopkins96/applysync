use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("OAuth2 error: {0}")]
    Auth(String),

    #[error("Gmail API error: {0}")]
    Gmail(String),

    #[error("Sheets API error: {0}")]
    Sheets(String),

    #[error("Extraction failed: {0}")]
    Extraction(String),

    #[error("IO error: {0}")]
    IO(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
