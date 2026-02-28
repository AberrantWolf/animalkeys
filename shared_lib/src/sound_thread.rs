use crate::key_sounds::KeySounds;
use kira::effect::reverb::ReverbBuilder;
use kira::track::TrackBuilder;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend};
use std::sync::mpsc;
use std::thread;

/// Encapsulates both the keyboard callback logic and sound playback threading.
///
/// This is the core of animalkeys - it handles:
/// 1. Capturing key presses from rdev::grab()
/// 2. Sending them through a channel for sound playback
/// 3. Playing the appropriate sounds with randomized pitch and reverb effects
pub struct SoundSystem {
    tx: mpsc::Sender<rdev::Key>,
}

impl SoundSystem {
    /// Creates a new `SoundSystem` and starts the sound playback thread.
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();

        // Start sound playback thread in background
        Self::start_sound_thread(rx);

        Self { tx }
    }

    /// Starts the sound playback thread in a separate thread.
    fn start_sound_thread(rx: mpsc::Receiver<rdev::Key>) {
        thread::spawn(move || {
            let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
                .expect("Failed to create audio manager");

            let mut track = manager
                .add_sub_track({
                    let mut builder = TrackBuilder::new();
                    builder.add_effect(ReverbBuilder::new().damping(0.05).feedback(0.2));
                    builder
                })
                .expect("Failed to build track");

            let mut key_sounds = KeySounds::new();

            loop {
                match rx.recv() {
                    Err(_) => break,
                    Ok(key_press) => match key_sounds.sound_for_key(key_press) {
                        Some(sound) => {
                            let _ = track.play(sound);
                        }
                        None => {}
                    },
                }
            }
        });
    }

    /// Returns a callback closure that can be passed to rdev::grab().
    pub fn callback(&self) -> impl Fn(rdev::Event) -> Option<rdev::Event> + '_ {
        let tx = self.tx.clone();

        move |event: rdev::Event| -> Option<rdev::Event> {
            match event.event_type {
                rdev::EventType::KeyPress(key_press) => {
                    let _ = tx.send(key_press);
                }
                rdev::EventType::KeyRelease(_) => {}
                _ => {}
            }

            Some(event)
        }
    }

    /// Convenience method to start grabbing input and playing sounds immediately.
    pub fn start_grab_and_play() {
        let system = Box::leak(Box::new(Self::new()));

        thread::spawn(move || {
            if let Err(error) = rdev::grab(system.callback()) {
                eprintln!("Error during key capture: {:?}", error);
            }
        });
    }

    /// Creates a callback closure for use with rdev::grab().
    pub fn create_callback(
        tx: mpsc::Sender<rdev::Key>,
    ) -> impl Fn(rdev::Event) -> Option<rdev::Event> {
        move |event: rdev::Event| -> Option<rdev::Event> {
            match event.event_type {
                rdev::EventType::KeyPress(key_press) => {
                    let _ = tx.send(key_press);
                }
                rdev::EventType::KeyRelease(_) => {}
                _ => {}
            }

            Some(event)
        }
    }
}
