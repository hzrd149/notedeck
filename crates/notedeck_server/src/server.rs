use axum::{
    routing::post,
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tokio::task;

use crate::handlers::jsonrpc_handler;
use crate::models::AppState;

/// Start the HTTP server in the background
pub async fn start_server(ndb: nostrdb::Ndb, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app_state = Arc::new(AppState { ndb });

    let app = Router::new()
        .route("/", post(jsonrpc_handler))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
    tracing::info!("Notedeck JSON-RPC server running on http://127.0.0.1:{}", port);

    // Start the server in a background task
    task::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("HTTP server error: {}", e);
        }
    });

    Ok(())
}


