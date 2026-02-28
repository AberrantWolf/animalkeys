use animalkeys_lib::KeySounds;
use kira::effect::reverb::ReverbBuilder;
use kira::track::TrackBuilder;
use kira::{AudioManager, AudioManagerSettings, DefaultBackend};
use rdev::grab;
use std::sync::mpsc::channel;
use std::thread;

fn main() {
    // Build the event loop (required for tray-icon to work)
    let event_loop = tao::event_loop::EventLoopBuilder::new().build();

    // Create the menu with quit item
    let menu = tray_icon::menu::Menu::new();
    let item_quit = tray_icon::menu::MenuItem::new("Quit", true, None);
    menu.append(&item_quit).unwrap();

    // Create green square icon programmatically
    let icon = load_icon();

    // Build the tray icon
    let tray_icon = tray_icon::TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("AnimalKeys")
        .with_icon(icon)
        .build()
        .expect("Failed to build tray icon");

    // Event channel for menu clicks
    let menu_channel = tray_icon::menu::MenuEvent::receiver();

    // Set up key capture and sound playback
    let (tx, rx) = channel();

    // Start the key capture callback in background
    let callback = move |event: rdev::Event| -> Option<rdev::Event> {
        if let rdev::EventType::KeyPress(key_press) = event.event_type {
            let _ = tx.send(key_press);
        }
        // Return Some(event) to let it pass through, None to consume it
        Some(event)
    };

    // Start sound playback thread
    let _sound_thread = thread::spawn(move || {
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
                Ok(key_press) => {
                    if let Some(sound) = key_sounds.sound_for_key(key_press) {
                        let _ = track.play(sound);
                    }
                }
                Err(_) => break,
            }
        }
    });

    // Run the event loop for tray icon management
    let _callback_thread = thread::spawn(move || {
        if let Err(error) = grab(callback) {
            eprintln!("Error during key capture: {:?}", error);
        }
    });

    event_loop.run(move |_event, _tray_icon_handle, control_flow| {
        *control_flow = tao::event_loop::ControlFlow::Wait;

        // Handle menu item clicks
        if let Ok(event) = menu_channel.try_recv() {
            if event.id == item_quit.id() {
                tray_icon.set_visible(false).ok();
                *control_flow = tao::event_loop::ControlFlow::Exit;
            }
        }

        // Note: thread.join() calls are unreachable because event_loop.run() never returns
    });

    // Cleanup: wait for threads to finish (unreachable, but kept for completeness)
    // let _ = _callback_thread.join();
    // let _ = _sound_thread.join();
}

fn load_icon() -> tray_icon::Icon {
    // Create a simple 32x32 green square icon for testing
    let width = 32;
    let height = 32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for pixel in rgba.chunks_mut(4) {
        pixel[0] = 0; // R
        pixel[1] = 200; // G - green square
        pixel[2] = 0; // B
        pixel[3] = 255; // A - fully opaque
    }

    tray_icon::Icon::from_rgba(rgba, width, height).unwrap()
}
