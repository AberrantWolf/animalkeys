use crate::key_sounds::KeySounds;
use kira::effect::reverb::ReverbBuilder;
use kira::track::TrackBuilder;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend};
use std::sync::mpsc::Receiver;
use std::thread;

pub struct SoundThread;

impl SoundThread {
    pub fn start(rx: Receiver<rdev::Key>) {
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
}
