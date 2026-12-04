use thiserror::Error;

/// Errors specific to the JSON-RPC communication protocol.
#[derive(Error, Debug)]
pub enum JsonRpcError {
    #[error("Not a valid RPC parameters structure.")]
    NotValidRPCParams,

    #[error("Not a valid JSON-RPC response message: {0}")]
    NotValidRPCResponse(String),

    #[error("RPC bridge connection was closed.")]
    BridgeConnectionClosed,
}

/// Handles raw network transport, socket reads, and initial payload parsing.
#[derive(Error, Debug)]
pub enum TransportError {
    #[error("Network I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Connection closed prematurely by peer (0 bytes read).")]
    ConnectionClosed,

    #[error("Failed to deserialize JSON payload: {0}")]
    Json(#[from] serde_json::Error),
}
