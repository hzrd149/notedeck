use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use tracing::{error, info};

use crate::handlers::methods::handle_method;
use crate::models::{AppState, JsonRpcRequest, JsonRpcResponse, JsonRpcError};

#[axum::debug_handler]
pub async fn jsonrpc_handler(
    State(state): State<Arc<AppState>>,
    Json(request): Json<JsonRpcRequest>,
) -> Result<Json<JsonRpcResponse>, StatusCode> {
    info!("Received JSON-RPC request: method={}", request.method);

    // Validate JSON-RPC version
    if request.jsonrpc != "2.0" {
        return Ok(Json(JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(JsonRpcError {
                code: -32600,
                message: "Invalid Request".to_string(),
                data: Some(serde_json::Value::String("jsonrpc version must be 2.0".to_string())),
            }),
            id: request.id,
        }));
    }

    // Handle the method
    match handle_method(&state, &request.method, &request.params).await {
        Ok(result) => Ok(Json(JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(result),
            error: None,
            id: request.id,
        })),
        Err(err) => {
            error!("Error handling method {}: {}", request.method, err);
            Ok(Json(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: -32603,
                    message: "Internal error".to_string(),
                    data: Some(serde_json::Value::String(err.to_string())),
                }),
                id: request.id,
            }))
        }
    }
}
