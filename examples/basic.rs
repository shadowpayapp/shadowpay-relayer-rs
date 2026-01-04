// Basic example of using shadowpay-relayer
// This demonstrates how to submit a transaction through the relayer

use shadowpay_relayer::RelayerService;
use shadowpay_relayer::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = Config::load()?;

    // Create relayer service
    let relayer = RelayerService::new(config).await?;

    // Start the relayer
    relayer.start().await?;

    // In a real application, you would submit transactions here
    // Example:
    // let tx_hash = relayer.submit_transaction(
    //     "base64_encoded_proof".to_string(),
    //     "0x...".to_string(),
    //     "1000000000000000000".to_string(),
    // ).await?;

    println!("Relayer is running. Press Ctrl+C to stop.");

    // Keep the service running
    tokio::signal::ctrl_c().await?;
    println!("Shutting down...");

    Ok(())
}
