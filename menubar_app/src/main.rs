mod icon;

use animalkeys_shared::SoundSystem;
use icon::load_icon;

fn main() {
    // Build the event loop (required for tray-icon to work)
    let event_loop = tao::event_loop::EventLoopBuilder::new().build();

    // Create the menu with quit item
    let menu = tray_icon::menu::Menu::new();
    let item_quit = tray_icon::menu::MenuItem::new("Quit", true, None);
    menu.append(&item_quit).unwrap();

    // Build the tray icon
    let tray_icon = tray_icon::TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("AnimalKeys")
        .with_icon(load_icon())
        .build()
        .expect("Failed to build tray icon");

    // Event channel for menu clicks
    let menu_channel = tray_icon::menu::MenuEvent::receiver();

    // Create the sound system - this handles both callback and sound threading
    let system = Box::leak(Box::new(SoundSystem::new()));

    // Start grabbing keyboard input and playing sounds (in background)
    std::thread::spawn(move || {
        if let Err(error) = rdev::grab(system.callback()) {
            eprintln!("Error during key capture: {:?}", error);
        }
    });

    // Run the event loop for tray icon management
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
}
