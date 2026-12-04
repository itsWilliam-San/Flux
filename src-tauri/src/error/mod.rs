use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("A Tauri error occurred: {0}")]
    TauriError(#[from] tauri::Error),

    #[error("Python executable hasn't been found.")]
    NoPythonExecutableFound,

    #[error("Couldn't access the plugins root directory: {0}")]
    PluginsRootDirectoryNotFound(#[from] std::io::Error),
}
