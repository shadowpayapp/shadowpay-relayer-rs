use anyhow::Result;
use shadowpay_relayer::config::Config;
use shadowpay_relayer::relayer::RelayerService;
use std::sync::Arc;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .init();

    info!("Starting ShadowPay Relayer...");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");

    // Initialize relayer service
    let relayer = Arc::new(RelayerService::new(config).await?);
    info!("Relayer service initialized");

    // Start the API server
    let api_handle = {
        let relayer_clone = relayer.clone();
        tokio::spawn(async move {
            if let Err(e) = shadowpay_relayer::api::start_server(relayer_clone).await {
                error!("API server error: {}", e);
            }
        })
    };

    // Start the relayer worker
    let worker_handle = {
        let relayer_clone = relayer.clone();
        tokio::spawn(async move {
            if let Err(e) = relayer_clone.start().await {
                error!("Relayer worker error: {}", e);
            }
        })
    };

    info!("ShadowPay Relayer is running");
    info!("API server: http://{}:{}", config.api.host, config.api.port);

    // Wait for either task to complete
    tokio::select! {
        result = api_handle => {
            if let Err(e) = result {
                error!("API server task error: {}", e);
            }
        }
        result = worker_handle => {
            if let Err(e) = result {
                error!("Relayer worker task error: {}", e);
            }
        }
    }

    Ok(())
}
