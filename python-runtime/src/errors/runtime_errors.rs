use thiserror::Error;

/// Top-level errors managing the Python execution lifecycle.
#[derive(Error, Debug)]
pub enum PythonRuntimeError {
    #[error("The plugin with id '{0}' could not be found.")]
    PluginNotFound(String),

    #[error("Plugin structure or execution error: {0}")]
    Plugin(#[from] PluginError),

    #[error("Plugin execution timed out.")]
    ScriptTimeOut,

    #[error("Error waiting for Python process: {0}")]
    PythonProcessWaitingError(String),

    #[error("Process I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Couldn't find a valid Python Executable.")]
    PythonExecutableNotFound,
}
