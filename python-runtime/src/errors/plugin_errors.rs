use thiserror::Error;

/// Errors relating to individual plugin operations.
#[derive(Error, Debug)]
pub enum PluginError {
    #[error("Failed to execute an action because the plugin hasn't been started yet.")]
    PluginNotStarted,

    #[error("Handshake error: {0}")]
    Handshake(#[from] TransportError),

    #[error("RPC communication error: {0}")]
    Rpc(#[from] JsonRpcError),

    #[error("The requested plugin '{0}' is disconnected.")]
    PluginDisconnected(String),

    #[error("Action requires a loaded hydraulic system first.")]
    RequiredNetworkDataNotFound,

    #[error("The 'value' data is not a valid network data object: {0}")]
    NotANetworkData(String),

    #[error("Internal error while executing plugin: {0}")]
    InternalError(String),

    #[error("The received network data is not in the correct format: {0}")]
    IncorrectNetworkData(String),

    #[error("Couldn't find main.py file.")]
    MainFileNotFound,

    #[error("Manifest not found.")]
    ManifestNotFound,

    #[error("Plugin not found.")]
    PluginNotFound,

    #[error("Requested action was not found in the manifest.")]
    ActionNotFound,

    #[error("The received manifest is not correct. {0}")]
    InvalidManifest(String),
}
