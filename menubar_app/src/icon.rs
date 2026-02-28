/// Creates a simple green square icon for the tray menu.
///
/// This is used as a placeholder/fallback icon when no real icon file is available.
pub fn load_icon() -> tray_icon::Icon {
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
