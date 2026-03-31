use std::path::Path;

use anyhow::{Context, Result};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use yup_oauth2::{
    InstalledFlowAuthenticator, InstalledFlowReturnMethod,
};

pub type Auth = yup_oauth2::authenticator::Authenticator<HttpsConnector<HttpConnector>>;

const SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/gmail.readonly",
    "https://www.googleapis.com/auth/spreadsheets",
];

pub async fn build_authenticator(
    credentials_path: &Path,
    token_cache_path: &Path,
) -> Result<Auth> {
    let secret = yup_oauth2::read_application_secret(credentials_path)
        .await
        .context("failed to read client_secret.json")?;

    let auth = InstalledFlowAuthenticator::builder(
        secret,
        InstalledFlowReturnMethod::HTTPRedirect,
    )
        .persist_tokens_to_disk(token_cache_path)
        .build()
        .await
        .context("failed to build authenticator")?;

    auth.token(SCOPES)
        .await
        .context("failed to acquire initial token")?;

    Ok(auth)
}
