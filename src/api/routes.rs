use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use shadowpay_relayer::relayer::RelayerService;
use crate::api::handlers;

pub fn create_routes(relayer: Arc<RelayerService>) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/v1/submit", post(handlers::submit_transaction))
        .route("/api/v1/status/:tx_hash", get(handlers::get_status))
        .route("/metrics", get(handlers::metrics))
        .with_state(relayer)
}
