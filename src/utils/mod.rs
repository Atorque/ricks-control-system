// Utility functions module

#![allow(dead_code)]

use std::path::PathBuf;

/// Get the configuration directory path
pub fn get_config_dir() -> PathBuf {
    PathBuf::from("config")
}

/// Get the assets directory path
pub fn get_assets_dir() -> PathBuf {
    PathBuf::from("assets")
}

/// Get the sprites directory path
pub fn get_sprites_dir() -> PathBuf {
    get_assets_dir().join("sprites")
}

/// Load a sprite from the assets directory
pub fn load_sprite(name: &str) -> Option<PathBuf> {
    let path = get_sprites_dir().join(name);
    if path.exists() {
        Some(path)
    } else {
        None
    }
}

/// Calculate percentage-based dimensions
pub fn calculate_percentage_size(total: u32, percentage: f32) -> u32 {
    (total as f32 * (percentage / 100.0)) as u32
}

/// Raspberry Pi detection
pub fn is_raspberry_pi() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/proc/device-tree/model")
            .map(|s| s.contains("Raspberry Pi"))
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}
