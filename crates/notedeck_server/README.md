# Notedeck Server

A HTTP server for notedeck that provides JSON-RPC endpoints for accessing nostrdb data.

## Features

This server implements the `IWindowNostrDB` interface with the following methods:

- `add(event)` - Add an event to the database
- `event(id)` - Get a single event by ID
- `replaceable(kind, author, identifier?)` - Get the latest version of a replaceable event
- `count(filters)` - Count the number of events matching filters
- `supports()` - Get supported features
- `filters(filters, handlers)` - Get events by filters (alias for subscribe)
- `subscribe(filters, handlers)` - Subscribe to events in the database based on filters
- `lookup(query, limit?)` - Lookup user profiles by search query

## Usage

### Running the Server

```bash
cargo run --bin notedeck-server
```

The server will start on `http://0.0.0.0:3000` by default.

### JSON-RPC API

All methods are accessed via POST requests to the root endpoint (`/`) with JSON-RPC format:

```json
{
  "jsonrpc": "2.0",
  "method": "event",
  "params": {
    "id": "event_id_hex"
  },
  "id": 1
}
```

### Example Requests

#### Get an event by ID
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "event",
    "params": {
      "id": "event_id_hex"
    },
    "id": 1
  }'
```

#### Search for profiles
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "lookup",
    "params": {
      "query": "username",
      "limit": 10
    },
    "id": 1
  }'
```

#### Add an event
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "add",
    "params": {
      "event": {
        "id": "event_id_hex",
        "pubkey": "pubkey_hex",
        "created_at": 1234567890,
        "kind": 1,
        "tags": [],
        "content": "Hello world!",
        "sig": "signature_hex"
      }
    },
    "id": 1
  }'
```

# Notedeck Server

A HTTP server for notedeck that provides JSON-RPC endpoints for accessing nostrdb data. This server is automatically started when the main notedeck application runs.

## Features

This server implements the `IWindowNostrDB` interface with the following methods:

- `add(event)` - Add an event to the database
- `event(id)` - Get a single event by ID
- `replaceable(kind, author, identifier?)` - Get the latest version of a replaceable event
- `count(filters)` - Count the number of events matching filters
- `supports()` - Get supported features
- `filters(filters, handlers)` - Get events by filters (alias for subscribe)
- `subscribe(filters, handlers)` - Subscribe to events in the database based on filters
- `lookup(query, limit?)` - Lookup user profiles by search query

## Usage

### Automatic Startup

The HTTP server is automatically started when you run the main notedeck application:

```bash
cargo run --release
```

The server will start on `http://127.0.0.1:3000` by default and run in the background.

### JSON-RPC API

All methods are accessed via POST requests to the root endpoint (`/`) with JSON-RPC format:

```json
{
  "jsonrpc": "2.0",
  "method": "event",
  "params": {
    "id": "event_id_hex"
  },
  "id": 1
}
```

### Example Requests

#### Get an event by ID
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "event",
    "params": {
      "id": "event_id_hex"
    },
    "id": 1
  }'
```

#### Search for profiles
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "lookup",
    "params": {
      "query": "username",
      "limit": 10
    },
    "id": 1
  }'
```

#### Add an event
```bash
curl -X POST http://localhost:3000/ \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "method": "add",
    "params": {
      "event": {
        "id": "event_id_hex",
        "pubkey": "pubkey_hex",
        "created_at": 1234567890,
        "kind": 1,
        "tags": [],
        "content": "Hello world!",
        "sig": "signature_hex"
      }
    },
    "id": 1
  }'
```

## Database

The server uses the same nostrdb instance as the main notedeck application, so it has access to all the same data.

## Dependencies

- `nostrdb` - Nostr database backend
- `axum` - HTTP server framework
- `tokio` - Async runtime
- `serde` - Serialization/deserialization
- `tracing` - Logging
