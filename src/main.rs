mod config;
mod models;
mod rpc_client;
mod stake_processor;
mod stake_type;
mod vote_analyzer;

use std::time::Duration;

use anyhow::Result;
use chrono::Utc;
use clap::{Parser, Subcommand};

use crate::config::Config;

#[derive(Parser)]
#[command(name = "Solana Validator Analytics")]
#[command(author = "0xFave")]
#[command(about = "Real-time validator performance tracking")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start real-time-monitoring
    Run,
    /// backfill historical data
    Backfill {
        /// Start epoch for backfill
        #[arg(short, long)]
        start_epoch: Option<u64>,
        /// End epoch for backfill
        #[arg(short, long)]
        end_epoch: Option<u64>,
    },
    /// Process specific epoch
    ProcessEpoch {
        #[arg(short, long)]
        epoch: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();
    let config = Config::from_env()?;

    match cli.command {
        Commands::Run => run_realtime(&config).await,
        Commands::Backfill { start_epoch, end_epoch } => run_backfill(&config, start_epoch, end_epoch).await,
        Commands::ProcessEpoch { epoch } => process_single_epoch(&config, epoch).await,
    }
}

async fn run_realtime(config: &Config) -> Result<()> {
    log::info!("Starting real-time validator monitoring...");

    // Initialize clients
    let rpc_client = rpc_client::SolanaRpcClient::new_with_defaults(&config.rpc_url);
    let vote_analyzer = vote_analyzer::VoteAnalyzer;
    let stake_processor = stake_processor::StakeProcessor;

    loop {
        // Get current epoch info
        let epoch_info = rpc_client.get_epoch_info().await?;
        let current_epoch = epoch_info.epoch;

        log::info!("Current epoch: {}", current_epoch);

        // Process the previous epoch (it's complete)
        if current_epoch > 0 {
            let epoch_to_process = current_epoch - 1;

            // Calculate epoch timestamps (simplified - using current time)
            let epoch_end_time = Utc::now();
            let epoch_start_time = epoch_end_time - chrono::Duration::days(2); // Approx 2 days per epoch

            // 1. Analyze validator performance
            let performances =
                vote_analyzer.analyze_epoch(&rpc_client, epoch_to_process, epoch_start_time, epoch_end_time).await?;

            // 2. Process stake rewards
            let stake_rewards =
                stake_processor.process_stake_rewards(&rpc_client, epoch_to_process, epoch_end_time).await?;

            log::info!(
                "Processed epoch {}: {} validators, {} stake rewards",
                epoch_to_process,
                performances.len(),
                stake_rewards.len()
            );

            // TODO: Insert into ClickHouse (next step)
            // db_client.insert_validator_performance(&performances).await?;
            // db_client.insert_stake_rewards(&stake_rewards).await?;
        }

        // Wait before next iteration
        tokio::time::sleep(Duration::from_secs(60)).await; // Check every minute
    }
}
async fn run_backfill(config: &Config, start_epoch: Option<u64>, end_epoch: Option<u64>) -> Result<()> {
    log::info!("Starting historical backfill...");

    let start = start_epoch.unwrap_or(0);
    let end = end_epoch.unwrap_or_else(|| {
        // Default to current epoch - 1
        // We'll get current epoch from RPC in actual implementation
        1000 // Placeholder
    });

    log::info!("Backfilling epochs {} to {}", start, end);

    // TODO: Implement backfill logic
    // This will be filled in Day 3

    Ok(())
}

async fn process_single_epoch(config: &Config, epoch: u64) -> Result<()> {
    log::info!("Processing epoch {}...", epoch);

    // TODO: Process single epoch
    // This will be filled in Day 2

    Ok(())
}
