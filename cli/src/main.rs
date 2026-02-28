use animalkeys_shared::SoundThread;
use std::sync::mpsc::channel;

mod stdin_sink;

fn main() {
    let (callback, rx) = callback_and_channels();

    stdin_sink::stdin_sink();

    SoundThread::start(rx);

    if let Err(error) = rdev::grab(callback) {
        eprintln!("Error: {:?}", error);
    }
}

fn callback_and_channels() -> (
    impl Fn(rdev::Event) -> Option<rdev::Event>,
    std::sync::mpsc::Receiver<rdev::Key>,
) {
    let (tx, rx) = channel();

    let callback = move |event: rdev::Event| -> Option<rdev::Event> {
        let event_type = event.event_type;
        let event_name = event.name.clone().unwrap_or_default();
        let glyph_str = event_name.as_str();

        match (event_type, glyph_str) {
            (rdev::EventType::KeyPress(key_press), glyph) => {
                match key_press {
                    rdev::Key::Alt
                    | rdev::Key::AltGr
                    | rdev::Key::ShiftLeft
                    | rdev::Key::ShiftRight
                    | rdev::Key::ControlLeft
                    | rdev::Key::ControlRight => {
                        println!("modifier key: '{:?}'", event_type);
                    }
                    rdev::Key::Backspace
                    | rdev::Key::CapsLock
                    | rdev::Key::Delete
                    | rdev::Key::DownArrow
                    | rdev::Key::End
                    | rdev::Key::Escape
                    | rdev::Key::Home
                    | rdev::Key::LeftArrow
                    | rdev::Key::MetaLeft
                    | rdev::Key::MetaRight
                    | rdev::Key::PageDown
                    | rdev::Key::PageUp
                    | rdev::Key::Return
                    | rdev::Key::RightArrow
                    | rdev::Key::Space
                    | rdev::Key::Tab
                    | rdev::Key::UpArrow
                    | rdev::Key::PrintScreen
                    | rdev::Key::ScrollLock
                    | rdev::Key::Pause
                    | rdev::Key::NumLock
                    | rdev::Key::IntlBackslash
                    | rdev::Key::Insert
                    | rdev::Key::KpReturn
                    | rdev::Key::Function => {
                        println!("modifier key: '{:?}'", event_type);
                    }
                    rdev::Key::Unknown(_) => todo!(),
                    _ => {
                        println!("glyph: '{glyph}'");
                    }
                }
                let _ = tx.send(key_press);
            }
            (rdev::EventType::KeyRelease(_), _) => {}
            (_, _) => {}
        }

        Some(event)
    };

    (callback, rx)
}
