use axum::{
    routing::get,
    Router,
    extract::ws::WebSocketUpgrade,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tokio::task;
use futures_util::stream::StreamExt;
use futures_util::sink::SinkExt;
use tracing::{debug, info};

use crate::handlers::jsonrpc_handler;
use crate::models::{AppState, JsonRpcRequest, JsonRpcResponse};

/// Start the WebSocket RPC server in the background
pub async fn start_server(ndb: nostrdb::Ndb, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app_state = Arc::new(AppState { ndb });

    let app = Router::new()
        .route("/", get(ws_handler))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
    tracing::info!("Notedeck JSON-RPC WebSocket server running on ws://127.0.0.1:{}", port);

    // Start the server in a background task
    task::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("WebSocket server error: {}", e);
        }
    });

    Ok(())
}

/// WebSocket handler
async fn ws_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

/// Handle WebSocket connection
async fn handle_socket(socket: axum::extract::ws::WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    while let Some(Ok(msg)) = receiver.next().await {
        if let axum::extract::ws::Message::Text(text) = msg {
            debug!("Received WebSocket message: {}", text);
            match serde_json::from_str::<JsonRpcRequest>(&text) {
                Ok(request) => {
                    let response = jsonrpc_handler::handle_request(&state, request).await;
                    let response_text = serde_json::to_string(&response).unwrap();
                    debug!("Sending WebSocket response: {}", response_text);
                    if sender.send(axum::extract::ws::Message::Text(response_text)).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to parse JSON-RPC request: {}", e);
                    // Send error response
                    let error_response = JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        result: None,
                        error: Some(crate::models::JsonRpcError {
                            code: -32700,
                            message: "Parse error".to_string(),
                            data: Some(serde_json::Value::String(e.to_string())),
                        }),
                        id: None,
                    };
                    let error_text = serde_json::to_string(&error_response).unwrap();
                    debug!("Sending parse error response: {}", error_text);
                    if sender.send(axum::extract::ws::Message::Text(error_text)).await.is_err() {
                        break;
                    }
                }
            }
        }
    }
    info!("WebSocket connection closed");
}


