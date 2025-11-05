use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub download_dir: PathBuf,
}

impl Config {
    pub fn load() -> Self {
        // Try to find config file in order of preference
        if let Some(config) = Self::try_load_from_path(&Self::get_harvestrc_path()) {
            return config;
        }
        if let Some(config) = Self::try_load_from_path(&Self::get_config_dir_path()) {
            return config;
        }

        // Use default if no config found
        Self::default()
    }

    fn try_load_from_path(path: &Path) -> Option<Self> {
        match fs::read_to_string(path) {
            Ok(content) => {
                match toml::from_str(&content) {
                    Ok(config) => Some(config),
                    Err(e) => {
                        eprintln!("Warning: Failed to parse config {}: {}", path.display(), e);
                        None
                    }
                }
            }
            Err(_) => None,
        }
    }

    fn get_harvestrc_path() -> PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".harvestrc")
        } else {
            PathBuf::from(".harvestrc")
        }
    }

    fn get_config_dir_path() -> PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home)
                .join(".config")
                .join("harvest")
                .join("harvestrc")
        } else {
            PathBuf::from(".config/harvest/harvestrc")
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let download_dir = if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join("Downloads")
        } else {
            PathBuf::from("Downloads")
        };

        Config { download_dir }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.download_dir.ends_with("Downloads"));
    }

    #[test]
    fn test_harvestrc_path() {
        let path = Config::get_harvestrc_path();
        assert!(path.ends_with(".harvestrc"));
    }

    #[test]
    fn test_config_dir_path() {
        let path = Config::get_config_dir_path();
        assert!(path.ends_with("harvestrc"));
        assert!(path.to_string_lossy().contains(".config/harvest"));
    }
}
