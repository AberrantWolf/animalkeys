use serde::Deserialize;
use std::collections::HashMap;

/// A single sound entry from the config.
#[derive(Debug, Deserialize)]
pub struct SoundEntry {
    pub id: String,
    pub path: String,
}

/// A mapping from a rdev::Key to a sound id.
#[derive(Debug, Deserialize)]
pub struct KeyMapping {
    pub key: String,
    pub sound: String,
}

/// The top-level config loaded from a YAML file.
#[derive(Debug, Deserialize)]
pub struct SoundConfig {
    pub sounds: Vec<SoundEntry>,
    pub mappings: Vec<KeyMapping>,
}

impl SoundConfig {
    /// Build a lookup from sound id to relative path.
    pub fn sound_paths(&self) -> HashMap<&str, &str> {
        self.sounds
            .iter()
            .map(|s| (s.id.as_str(), s.path.as_str()))
            .collect()
    }

    /// Build a lookup from key name to sound id.
    pub fn key_map(&self) -> HashMap<&str, &str> {
        self.mappings
            .iter()
            .map(|m| (m.key.as_str(), m.sound.as_str()))
            .collect()
    }
}

/// Load the sound config from a YAML file.
pub fn load_config(path: &std::path::Path) -> SoundConfig {
    let content = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!("Failed to read config file {path:?}: {e}");
    });

    serde_yaml::from_str(&content).unwrap_or_else(|e| {
        panic!("Failed to parse config file {path:?}: {e}");
    })
}
