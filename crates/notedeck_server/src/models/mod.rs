pub mod app_state;

use serde::{Deserialize, Serialize};
use enostr::Note;

pub use app_state::AppState;

/// NostrEvent represents a Nostr event in JSON format
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NostrEvent {
    pub id: String,
    pub pubkey: String,
    pub created_at: u64,
    pub kind: u16,
    pub tags: Vec<Vec<String>>,
    pub content: String,
    pub sig: String,
}

impl From<&Note> for NostrEvent {
    fn from(note: &Note) -> Self {
        Self {
            id: note.id.hex(),
            pubkey: note.pubkey.hex(),
            created_at: note.created_at,
            kind: note.kind as u16,
            tags: note.tags.clone(),
            content: note.content.clone(),
            sig: note.sig.clone(),
        }
    }
}

impl<'a> From<&'a nostrdb::Note<'a>> for NostrEvent {
    fn from(note: &nostrdb::Note) -> Self {
        Self {
            id: hex::encode(note.id()),
            pubkey: hex::encode(note.pubkey()),
            created_at: note.created_at(),
            kind: note.kind() as u16,
            tags: vec![], // TODO: fix tags
            content: note.content().to_string(),
            sig: hex::encode(note.sig()),
        }
    }
}

/// ProfilePointer represents a profile search result
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProfilePointer {
    pub pubkey: String,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub about: Option<String>,
    pub picture: Option<String>,
    pub banner: Option<String>,
    pub nip05: Option<String>,
    pub lud06: Option<String>,
    pub lud16: Option<String>,
}

/// Features that the database backend supports
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Features {
    Search,
    ReplaceableEvents,
    Count,
    Subscribe,
}

/// Stream handlers for subscriptions
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StreamHandlers {
    pub on_event: Option<String>, // callback function name
    pub on_eose: Option<String>,  // callback function name
}

/// Subscription handle
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Subscription {
    pub id: String,
    pub filters: Vec<serde_json::Value>,
}

/// JSON-RPC request structure
#[derive(Serialize, Deserialize, Debug)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub params: serde_json::Value,
    pub id: Option<serde_json::Value>,
}

/// JSON-RPC response structure
#[derive(Serialize, Deserialize, Debug)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<JsonRpcError>,
    pub id: Option<serde_json::Value>,
}

/// JSON-RPC error structure
#[derive(Serialize, Deserialize, Debug)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// Parameters for the add method
#[derive(Serialize, Deserialize, Debug)]
pub struct AddParams {
    pub event: NostrEvent,
}

/// Parameters for the event method
#[derive(Serialize, Deserialize, Debug)]
pub struct EventParams {
    pub id: String,
}

/// Parameters for the replaceable method
#[derive(Serialize, Deserialize, Debug)]
pub struct ReplaceableParams {
    pub kind: u16,
    pub author: String,
    pub identifier: Option<String>,
}

/// Parameters for the count method
#[derive(Serialize, Deserialize, Debug)]
pub struct CountParams {
    pub filters: Vec<serde_json::Value>,
}

/// Parameters for the lookup method
#[derive(Serialize, Deserialize, Debug)]
pub struct LookupParams {
    pub query: String,
    pub limit: Option<u64>,
}

/// Parameters for the subscribe/filters method
#[derive(Serialize, Deserialize, Debug)]
pub struct SubscribeParams {
    pub filters: Vec<serde_json::Value>,
    pub handlers: StreamHandlers,
}
