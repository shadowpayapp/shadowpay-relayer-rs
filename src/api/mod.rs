pub mod handlers;
pub mod routes;

use anyhow::Result;
use axum::Router;
use shadowpay_relayer::relayer::RelayerService;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

pub async fn start_server(relayer: Arc<RelayerService>) -> Result<()> {
    let config = relayer.config();
    let app = create_app(relayer);

    let addr = format!("{}:{}", config.api.host, config.api.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("API server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

fn create_app(relayer: Arc<RelayerService>) -> Router {
    Router::new()
        .merge(routes::create_routes(relayer))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
        )
}
