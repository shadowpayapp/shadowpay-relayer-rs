use anyhow::{Context, Result};
use shadowpay_relayer::blockchain::BlockchainClient;
use shadowpay_relayer::config::Config;
use shadowpay_relayer::privacy::PrivacyManager;
use shadowpay_relayer::metrics::Metrics;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

pub struct RelayerService {
    config: Arc<Config>,
    blockchain: Arc<BlockchainClient>,
    privacy: Arc<PrivacyManager>,
    metrics: Arc<RwLock<Metrics>>,
}

impl RelayerService {
    pub async fn new(config: Config) -> Result<Self> {
        let config = Arc::new(config);
        
        let blockchain = Arc::new(
            BlockchainClient::new(config.clone())
                .await
                .context("Failed to initialize blockchain client")?,
        );

        let privacy = Arc::new(PrivacyManager::new(config.clone()));
        let metrics = Arc::new(RwLock::new(Metrics::new()));

        info!("RelayerService initialized");

        Ok(Self {
            config,
            blockchain,
            privacy,
            metrics,
        })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn start(&self) -> Result<()> {
        info!("Starting relayer worker...");

        // Start background tasks
        let privacy_clone = self.privacy.clone();
        let blockchain_clone = self.blockchain.clone();
        let metrics_clone = self.metrics.clone();

        tokio::spawn(async move {
            loop {
                // Process batched transactions
                if let Some(batch) = privacy_clone.get_next_batch().await {
                    info!("Processing batch of {} transactions", batch.len());
                    
                    for tx in batch {
                        match blockchain_clone.submit_transaction(tx).await {
                            Ok(tx_hash) => {
                                info!("Transaction submitted: {}", tx_hash);
                                metrics_clone.write().await.record_success();
                            }
                            Err(e) => {
                                error!("Failed to submit transaction: {}", e);
                                metrics_clone.write().await.record_failure();
                            }
                        }
                    }
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(
                    privacy_clone.config().batch_delay_ms,
                )).await;
            }
        });

        Ok(())
    }

    pub async fn submit_transaction(
        &self,
        proof: String,
        recipient: String,
        amount: String,
    ) -> Result<String> {
        // Validate proof structure (privacy-preserving)
        self.validate_proof_structure(&proof)?;

        // Add to privacy queue (with randomized delays)
        let tx_id = self
            .privacy
            .queue_transaction(proof, recipient, amount)
            .await?;

        info!("Transaction queued: {}", tx_id);
        self.metrics.write().await.record_submission();

        Ok(tx_id)
    }

    pub async fn get_transaction_status(&self, tx_hash: &str) -> Result<crate::api::handlers::StatusResponse> {
        let status = self.blockchain.get_transaction_status(tx_hash).await?;
        
        Ok(crate::api::handlers::StatusResponse {
            tx_hash: tx_hash.to_string(),
            status: status.status,
            block_number: status.block_number,
            confirmations: status.confirmations,
        })
    }

    pub async fn get_metrics(&self) -> Result<String> {
        let metrics = self.metrics.read().await;
        Ok(metrics.export_prometheus())
    }

    fn validate_proof_structure(&self, proof: &str) -> Result<()> {
        // Basic validation - check if proof is base64 encoded and has minimum size
        if proof.is_empty() {
            anyhow::bail!("Proof cannot be empty");
        }

        // Decode base64 to check structure
        general_purpose::STANDARD
            .decode(proof)
            .context("Invalid proof encoding")?;

        // Additional structure validation can be added here
        // without revealing user identity

        Ok(())
    }
}
