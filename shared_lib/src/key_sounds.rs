use crate::config::{load_config, SoundConfig};
use crate::resolve_config_path;
use kira::sound::static_sound::StaticSoundData;
use rand::prelude::*;
use rdev::Key;
use std::collections::HashMap;

const VOICE_RANGE: std::ops::Range<f64> = 1.3_f64..1.4_f64;

/// Maps keyboard keys to preloaded sound files.
///
/// Loads its configuration from a YAML file (see `config` module).
/// The YAML must define `sounds` (id → file path) and `mappings` (key → sound id).
pub struct KeySounds {
    rng: ThreadRng,
    sounds: HashMap<Key, StaticSoundData>,
}

impl KeySounds {
    pub fn new(sounds_dir: &std::path::Path) -> Self {
        let config_path = resolve_config_path();
        let config = load_config(&config_path);
        Self::from_config(sounds_dir, config)
    }

    /// Build a `KeySounds` from a pre-loaded config.
    pub fn from_config(sounds_dir: &std::path::Path, config: SoundConfig) -> Self {
        let key_map = config.key_map();
        let mut sounds = HashMap::new();

        for (key_name, sound_id) in key_map {
            let sound = load_sound(sounds_dir, &config, sound_id);
            let key = parse_key(key_name).unwrap_or_else(|| {
                panic!("Unknown key name in config: {key_name:?}");
            });
            sounds.insert(key, sound);
        }

        Self {
            rng: rand::rng(),
            sounds,
        }
    }

    pub fn sound_for_key(&mut self, key_press: Key) -> Option<StaticSoundData> {
        let sound = self.sounds.get(&key_press)?;
        let rate = self.rng.random_range(VOICE_RANGE);
        Some(sound.playback_rate(rate))
    }
}

fn load_sound(
    sounds_dir: &std::path::Path,
    config: &SoundConfig,
    sound_id: &str,
) -> StaticSoundData {
    let relative_path = config
        .sounds
        .iter()
        .find(|s| s.id == sound_id)
        .map(|s| s.path.as_str())
        .unwrap_or_else(|| panic!("Sound id {sound_id:?} not found in config"));

    let path = sounds_dir.join(relative_path);
    StaticSoundData::from_file(&path).unwrap_or_else(|e| {
        panic!("Failed to load sound '{sound_id}' from {path:?}: {e}");
    })
}

/// Parse a key name string (e.g. `"KeyA"`, `"Num0"`) into an `rdev::Key`.
fn parse_key(name: &str) -> Option<Key> {
    match name {
        "KeyA" => Some(Key::KeyA),
        "KeyB" => Some(Key::KeyB),
        "KeyC" => Some(Key::KeyC),
        "KeyD" => Some(Key::KeyD),
        "KeyE" => Some(Key::KeyE),
        "KeyF" => Some(Key::KeyF),
        "KeyG" => Some(Key::KeyG),
        "KeyH" => Some(Key::KeyH),
        "KeyI" => Some(Key::KeyI),
        "KeyJ" => Some(Key::KeyJ),
        "KeyK" => Some(Key::KeyK),
        "KeyL" => Some(Key::KeyL),
        "KeyM" => Some(Key::KeyM),
        "KeyN" => Some(Key::KeyN),
        "KeyO" => Some(Key::KeyO),
        "KeyP" => Some(Key::KeyP),
        "KeyQ" => Some(Key::KeyQ),
        "KeyR" => Some(Key::KeyR),
        "KeyS" => Some(Key::KeyS),
        "KeyT" => Some(Key::KeyT),
        "KeyU" => Some(Key::KeyU),
        "KeyV" => Some(Key::KeyV),
        "KeyW" => Some(Key::KeyW),
        "KeyX" => Some(Key::KeyX),
        "KeyY" => Some(Key::KeyY),
        "KeyZ" => Some(Key::KeyZ),
        "Num0" => Some(Key::Num0),
        "Num1" => Some(Key::Num1),
        "Num2" => Some(Key::Num2),
        "Num3" => Some(Key::Num3),
        "Num4" => Some(Key::Num4),
        "Num5" => Some(Key::Num5),
        "Num6" => Some(Key::Num6),
        "Num7" => Some(Key::Num7),
        "Num8" => Some(Key::Num8),
        "Num9" => Some(Key::Num9),
        _ => None,
    }
}
