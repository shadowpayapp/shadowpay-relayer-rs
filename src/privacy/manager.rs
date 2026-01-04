use anyhow::Result;
use shadowpay_relayer::blockchain::QueuedTransaction;
use shadowpay_relayer::config::Config;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};
use tracing::info;
use uuid::Uuid;

// Use fastrand for randomization
use fastrand;

pub struct PrivacyManager {
    config: Arc<Config>,
    tx_sender: mpsc::Sender<QueuedTransaction>,
    tx_receiver: Arc<tokio::sync::Mutex<mpsc::Receiver<QueuedTransaction>>>,
}

impl PrivacyManager {
    pub fn new(config: Arc<Config>) -> Self {
        let (tx_sender, tx_receiver) = mpsc::channel(1000);
        
        Self {
            config,
            tx_sender,
            tx_receiver: Arc::new(tokio::sync::Mutex::new(tx_receiver)),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn queue_transaction(
        &self,
        proof: String,
        recipient: String,
        amount: String,
    ) -> Result<String> {
        let tx_id = Uuid::new_v4().to_string();
        
        // Add randomized delay to prevent timing analysis
        if self.config.privacy.randomize_delays {
            let delay = fastrand::u64(0..=self.config.privacy.max_delay_ms);
            sleep(Duration::from_millis(delay)).await;
        }

        let tx = QueuedTransaction {
            proof,
            recipient,
            amount,
        };

        self.tx_sender
            .send(tx)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to queue transaction: {}", e))?;

        info!("Transaction queued with privacy delay: {}", tx_id);
        Ok(tx_id)
    }

    pub async fn get_next_batch(&self) -> Option<Vec<QueuedTransaction>> {
        let mut receiver = self.tx_receiver.lock().await;
        let mut batch = Vec::new();
        let batch_size = self.config.privacy.batch_size;

        // Collect transactions up to batch size
        while batch.len() < batch_size {
            match tokio::time::timeout(
                Duration::from_millis(100),
                receiver.recv(),
            ).await {
                Ok(Some(tx)) => batch.push(tx),
                Ok(None) => break, // Channel closed
                Err(_) => break, // Timeout
            }
        }

        if batch.is_empty() {
            None
        } else {
            Some(batch)
        }
    }
}
