mod auth;
mod config;
mod error;
mod extractor;
mod gmail;
mod model;
mod scheduler;
mod extractor_config;
mod search_config;
mod sheets;
mod sync;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

use config::Config;

#[derive(Parser)]
#[command(name = "job_tracker", about = "Sync Gmail job application to Google Sheets")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Sync,
    Watch {
        #[arg(long, default_value_t = 300)]
        interval_minutes: u64,
    },
    Reset,
    Status,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let config = Config::from_env()?;

    match cli.command {
        Command::Sync => sync::run_sync(&config).await?,
        Command::Watch { interval_minutes } => {
            let interval = std::time::Duration::from_secs(interval_minutes * 60);
            scheduler::run_watch(&config, interval).await?;
        }
        Command::Reset => sync::reset_state(&config)?,
        Command::Status => sync::print_status(&config)?,
    }

    Ok(())
}
