use anyhow::Result;
use google_sheets4::Sheets;
use hyper_rustls::HttpsConnector;
use hyper_util::{
    client::legacy::{connect::HttpConnector, Client},
    rt::TokioExecutor,
};

use crate::auth::Auth;

pub type SheetsHub = Sheets<HttpsConnector<HttpConnector>>;

pub fn build_sheets_hub(auth: Auth) -> Result<SheetsHub> {
    let connector = hyper_rustls::HttpsConnectorBuilder::new()
        .with_webpki_roots()
        .https_or_http()
        .enable_http1()
        .enable_http2()
        .build();

    let client = Client::builder(TokioExecutor::new()).build(connector);
    Ok(Sheets::new(client, auth))
}
