// Integration tests for shadowpay-relayer

#[cfg(test)]
mod tests {
    use shadowpay_relayer::config::Config;

    #[tokio::test]
    async fn test_config_loading() {
        // Test that config can be loaded with defaults
        let config = Config::default();
        assert_eq!(config.api.port, 8080);
        assert_eq!(config.blockchain.chain_id, 1);
    }

    #[tokio::test]
    async fn test_privacy_manager() {
        use shadowpay_relayer::privacy::PrivacyManager;
        use std::sync::Arc;

        let config = Arc::new(Config::default());
        let privacy = PrivacyManager::new(config);

        // Test queuing a transaction
        let tx_id = privacy
            .queue_transaction(
                "test_proof".to_string(),
                "0x1234".to_string(),
                "1000".to_string(),
            )
            .await
            .unwrap();

        assert!(!tx_id.is_empty());
    }
}
