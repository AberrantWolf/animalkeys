use animalkeys_shared::SoundSystem;
use rdev::grab;

mod stdin_sink;

fn main() {
    let system = SoundSystem::new();

    // Consume stdin (for the CLI app)
    stdin_sink::stdin_sink();

    // Start grabbing keyboard input and playing sounds using the system's callback
    grab_and_play(system);
}

fn grab_and_play(system: SoundSystem) {
    let system = Box::leak(Box::new(system));

    if let Err(error) = grab(system.callback()) {
        eprintln!("Error: {:?}", error);
    }
}
