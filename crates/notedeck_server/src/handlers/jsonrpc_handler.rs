use std::sync::Arc;
use tracing::{error, info};

use crate::handlers::methods::handle_method;
use crate::models::{AppState, JsonRpcRequest, JsonRpcResponse, JsonRpcError};

/// Handle a JSON-RPC request and return a response
pub async fn handle_request(state: &Arc<AppState>, request: JsonRpcRequest) -> JsonRpcResponse {
    info!("Received JSON-RPC request: method={}, id={:?}", request.method, request.id);

    // Validate JSON-RPC version
    if request.jsonrpc != "2.0" {
        return JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(JsonRpcError {
                code: -32600,
                message: "Invalid Request".to_string(),
                data: Some(serde_json::Value::String("jsonrpc version must be 2.0".to_string())),
            }),
            id: request.id,
        };
    }

    // Handle the method
    let params = request.params.as_ref().unwrap_or(&serde_json::Value::Null);
    match handle_method(state, &request.method, params).await {
        Ok(result) => {
            info!("JSON-RPC method {} succeeded", request.method);
            JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: Some(result),
                error: None,
                id: request.id,
            }
        }
        Err(err) => {
            error!("Error handling method {}: {}", request.method, err);
            JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: -32603,
                    message: "Internal error".to_string(),
                    data: Some(serde_json::Value::String(err.to_string())),
                }),
                id: request.id,
            }
        }
    }
}
