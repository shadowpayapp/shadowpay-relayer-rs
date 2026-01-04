use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub blockchain: BlockchainConfig,
    pub relayer: RelayerConfig,
    pub api: ApiConfig,
    pub privacy: PrivacyConfig,
    pub metrics: MetricsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainConfig {
    pub rpc_url: String,
    pub chain_id: u64,
    pub backup_rpc_urls: Vec<String>,
    pub gas_limit_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayerConfig {
    pub private_key: String,
    pub address: String,
    pub max_gas_price: Option<String>,
    pub max_priority_fee: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub host: IpAddr,
    pub port: u16,
    pub max_request_size: usize,
    pub rate_limit_per_minute: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyConfig {
    pub batch_size: usize,
    pub batch_delay_ms: u64,
    pub randomize_delays: bool,
    pub max_delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub port: u16,
    pub path: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        dotenvy::dotenv().ok();

        // Try to load from environment, fallback to defaults
        Ok(Self::default())
    }

    pub fn default() -> Self {
        Self {
            database: DatabaseConfig {
                url: std::env::var("DATABASE_URL")
                    .unwrap_or_else(|_| "postgresql://localhost/shadowpay_relayer".to_string()),
                max_connections: 10,
                min_connections: 2,
            },
            blockchain: BlockchainConfig {
                rpc_url: std::env::var("ETH_RPC_URL")
                    .unwrap_or_else(|_| "http://localhost:8545".to_string()),
                chain_id: std::env::var("ETH_CHAIN_ID")
                    .unwrap_or_else(|_| "1".to_string())
                    .parse()
                    .unwrap_or(1),
                backup_rpc_urls: vec![],
                gas_limit_multiplier: 1.2,
            },
            relayer: RelayerConfig {
                private_key: std::env::var("RELAYER_PRIVATE_KEY")
                    .expect("RELAYER_PRIVATE_KEY must be set"),
                address: std::env::var("RELAYER_ADDRESS")
                    .expect("RELAYER_ADDRESS must be set"),
                max_gas_price: std::env::var("MAX_GAS_PRICE").ok(),
                max_priority_fee: std::env::var("MAX_PRIORITY_FEE").ok(),
            },
            api: ApiConfig {
                host: std::env::var("API_HOST")
                    .unwrap_or_else(|_| "0.0.0.0".to_string())
                    .parse()
                    .unwrap_or_else(|_| "0.0.0.0".parse().unwrap()),
                port: std::env::var("API_PORT")
                    .unwrap_or_else(|_| "8080".to_string())
                    .parse()
                    .unwrap_or(8080),
                max_request_size: 1024 * 1024, // 1MB
                rate_limit_per_minute: 60,
            },
            privacy: PrivacyConfig {
                batch_size: 10,
                batch_delay_ms: 1000,
                randomize_delays: true,
                max_delay_ms: 5000,
            },
            metrics: MetricsConfig {
                enabled: true,
                port: 9090,
                path: "/metrics".to_string(),
            },
        }
    }
}
