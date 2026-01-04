use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use shadowpay_relayer::relayer::RelayerService;

#[derive(Debug, Deserialize)]
pub struct SubmitRequest {
    pub proof: String,
    pub recipient: String,
    pub amount: String,
    pub chain_id: u64,
}

#[derive(Debug, Serialize)]
pub struct SubmitResponse {
    pub tx_hash: String,
    pub status: String,
    pub estimated_confirmation: u64,
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub tx_hash: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_number: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmations: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn submit_transaction(
    State(relayer): State<Arc<RelayerService>>,
    Json(request): Json<SubmitRequest>,
) -> Result<Json<SubmitResponse>, StatusCode> {
    tracing::info!("Received transaction submission request");

    // Validate proof structure (without revealing user identity)
    if request.proof.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Submit transaction via relayer
    match relayer.submit_transaction(request.proof, request.recipient, request.amount).await {
        Ok(tx_hash) => {
            Ok(Json(SubmitResponse {
                tx_hash,
                status: "pending".to_string(),
                estimated_confirmation: 12, // Estimate based on chain
            }))
        }
        Err(e) => {
            tracing::error!("Failed to submit transaction: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_status(
    State(relayer): State<Arc<RelayerService>>,
    Path(tx_hash): Path<String>,
) -> Result<Json<StatusResponse>, StatusCode> {
    match relayer.get_transaction_status(&tx_hash).await {
        Ok(status) => Ok(Json(status)),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn metrics(
    State(relayer): State<Arc<RelayerService>>,
) -> Result<String, StatusCode> {
    match relayer.get_metrics().await {
        Ok(metrics) => Ok(metrics),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
