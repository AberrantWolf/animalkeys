use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::{
    TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

fn main() {
    // Build the event loop (required for tray-icon to work)
    let event_loop = EventLoopBuilder::new().build();

    // Create the menu with some items
    let menu = Menu::new();
    let item_hello = MenuItem::new("Say Hello", true, None);
    let item_quit = MenuItem::new("Quit", true, None);

    menu.append(&item_hello).unwrap();
    menu.append(&PredefinedMenuItem::separator()).unwrap();
    menu.append(&item_quit).unwrap();

    // Load or create an icon (32x32 PNG recommended)
    // For this example, create a simple colored square icon programmatically
    let icon = load_icon();

    // Build the tray icon
    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Hello Tray!")
        .with_icon(icon)
        .build()
        .unwrap();

    // Event channel for menu clicks
    let menu_channel = MenuEvent::receiver();

    // Run the event loop
    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        // Handle menu item clicks
        if let Ok(event) = menu_channel.try_recv() {
            if event.id == item_hello.id() {
                println!("Hello from the tray!");
            } else if event.id == item_quit.id() {
                tray_icon.set_visible(false).ok();
                *control_flow = ControlFlow::Exit;
            }
        }
    });
}

fn load_icon() -> tray_icon::Icon {
    // Option 1: Load from file (uncomment if you have an icon.png)
    // let image = image::open(Path::new("icon.png")).unwrap().into_rgba8();
    // let (width, height) = image.dimensions();
    // let rgba = image.into_raw();
    // tray_icon::Icon::from_rgba(rgba, width, height).unwrap()

    // Option 2: Create a simple 32x32 green square icon for testing
    let width = 32;
    let height = 32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for pixel in rgba.chunks_mut(4) {
        pixel[0] = 0; // R
        pixel[1] = 200; // G
        pixel[2] = 0; // B
        pixel[3] = 255; // A
    }

    tray_icon::Icon::from_rgba(rgba, width, height).unwrap()
}
