use log::warn;
use std::fs;
use std::path::Path;

use super::PluginManifest;
use crate::error::AppError;
use crate::plugins::plugin::PluginDescription;

const MANIFEST_FILENAME: &str = "manifest.json";

/// Receives the plugin root folder (the folder that contains other plugin subfolders)
/// and returns all valid plugin descriptions found inside.
pub(crate) fn find_plugins(plugin_folder_root: &Path) -> Result<Vec<PluginDescription>, AppError> {
    let entries = fs::read_dir(&plugin_folder_root)?;

    let plugins = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter_map(|path| {
            let manifest_path = path.join(MANIFEST_FILENAME);

            let content = match fs::read_to_string(&manifest_path) {
                Ok(content) => content,
                Err(e) => {
                    warn!(
                        "Failed to read manifest file: '{}'\nReason: {}",
                        manifest_path.display(),
                        e
                    );
                    return None;
                }
            };

            match serde_json::from_str::<PluginManifest>(&content) {
                Ok(manifest) => {
                    let mut description = PluginDescription { manifest, path };
                    description.resolve_plugin_icon();
                    Some(description)
                }
                Err(e) => {
                    warn!(
                        "Failed to deserialize manifest file: '{}'\nReason: {}",
                        manifest_path.display(),
                        e
                    );
                    None
                }
            }
        })
        .collect();

    Ok(plugins)
}

pub fn base_command(python_path: &Path) -> Command {
    let mut cmd = Command::new(python_path);

    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONNOUSERSITE", "1");

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    // In release builds, set PYTHONHOME so the bundled interpreter finds its stdlib.
    #[cfg(not(debug_assertions))]
    {
        if let Some(parent) = python_path.parent() {
            if parent.file_name().and_then(|n| n.to_str()) == Some("bin") {
                if let Some(root) = parent.parent() {
                    cmd.env("PYTHONHOME", root.to_string_lossy().to_string());
                }
            }
        }
    }

    cmd
}
