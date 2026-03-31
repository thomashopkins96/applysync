use anyhow::Result;
use google_apis_common::GetToken;
use google_gmail1::Gmail;
use hyper_rustls::HttpsConnector;
use hyper_util::{
    client::legacy::{connect::HttpConnector, Client},
    rt::TokioExecutor,
};

pub type GmailHub = Gmail<HttpsConnector<HttpConnector>>;

pub fn build_gmail_hub(
    auth: impl GetToken + 'static,
) -> Result<GmailHub> {
    let connector = hyper_rustls::HttpsConnectorBuilder::new()
        .with_webpki_roots()
        .https_or_http()
        .enable_http1()
        .enable_http2()
        .build();

    let client = Client::builder(TokioExecutor::new()).build(connector);
    Ok(Gmail::new(client, auth))
}
