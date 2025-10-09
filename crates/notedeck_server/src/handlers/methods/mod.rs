use std::sync::Arc;
use serde_json::Value;
use tracing::error;

use crate::models::{
    AppState,
    AddParams, EventParams, ReplaceableParams, CountParams, LookupParams, SubscribeParams,
};
mod handlers;

use handlers::{
    handle_add, handle_event, handle_replaceable, handle_count,
    handle_supports, handle_filters, handle_subscribe, handle_lookup,
};

pub async fn handle_method(
    state: &Arc<AppState>,
    method: &str,
    params: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    match method {
        "add" => {
            let params: AddParams = serde_json::from_value(params.clone())?;
            let result = handle_add(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "event" => {
            let params: EventParams = serde_json::from_value(params.clone())?;
            let result = handle_event(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "replaceable" => {
            let params: ReplaceableParams = serde_json::from_value(params.clone())?;
            let result = handle_replaceable(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "count" => {
            let params: CountParams = serde_json::from_value(params.clone())?;
            let result = handle_count(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "supports" => {
            let result = handle_supports().await?;
            Ok(serde_json::to_value(result)?)
        }
        "filters" => {
            let params: SubscribeParams = serde_json::from_value(params.clone())?;
            let result = handle_filters(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "subscribe" => {
            let params: SubscribeParams = serde_json::from_value(params.clone())?;
            let result = handle_subscribe(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        "lookup" => {
            let params: LookupParams = serde_json::from_value(params.clone())?;
            let result = handle_lookup(state, params).await?;
            Ok(serde_json::to_value(result)?)
        }
        _ => {
            error!("Unknown method: {}", method);
            Err(format!("Unknown method: {}", method).into())
        }
    }
}
