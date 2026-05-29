mod config;
pub mod key_sounds;
pub use key_sounds::KeySounds;

mod sound_thread;
pub use sound_thread::SoundSystem;

/// Resolve the sounds directory path.
///
/// Priority:
/// 1. `ANIMALKEYS_SOUNDS_DIR` environment variable (for dev/custom paths)
/// 2. User data directory via `dirs` crate (for installed apps)
pub fn resolve_sounds_dir() -> std::path::PathBuf {
    if let Some(dir) = std::env::var_os("ANIMALKEYS_SOUNDS_DIR") {
        return std::path::PathBuf::from(dir);
    }

    if let Some(data_dir) = dirs::data_local_dir() {
        return data_dir.join("animalkeys").join("sounds");
    }

    // Fallback to current directory (e.g., dev)
    std::env::current_dir().unwrap_or_default()
}

/// Resolve the config file path.
///
/// Priority:
/// 1. `ANIMALKEYS_CONFIG_PATH` environment variable
/// 2. `animalkeys.yaml` in the sounds directory
/// 3. `animalkeys.yaml` in the user's config directory
pub fn resolve_config_path() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("ANIMALKEYS_CONFIG_PATH") {
        return std::path::PathBuf::from(path);
    }

    let sounds_dir = resolve_sounds_dir();
    if sounds_dir.join("animalkeys.yaml").exists() {
        return sounds_dir.join("animalkeys.yaml");
    }

    if let Some(config_dir) = dirs::config_dir() {
        return config_dir.join("animalkeys").join("animalkeys.yaml");
    }

    sounds_dir.join("animalkeys.yaml")
}
