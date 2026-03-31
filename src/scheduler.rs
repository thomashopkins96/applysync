use std::time::Duration;

use anyhow::Result;

use crate::config::Config;
use crate::sync::run_sync;

pub async fn run_watch(config: &Config, interval: Duration) -> Result<()> {
    tracing::info!(
        interval_minutes = interval.as_secs() / 60,
        "starting watch mode"
    );

    loop {
        if let Err(e) = run_sync(config).await {
            tracing::error!(error = ?e, "sync failed, will retry next interval");
        }

        tracing::info!(
            next_sync_minutes = interval.as_secs() / 60,
            "sync complete, sleeping"
        );

        tokio::select! {
            _ = tokio::time::sleep(interval) => {},
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("received shutdown signal");
                break;
            }
        }
    }

    Ok(())
}
