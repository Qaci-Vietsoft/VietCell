use egui::{Key, Modifiers};
pub fn shortcut(key: Key, modifiers: Modifiers) -> Option<&'static str> {
    if !modifiers.command {
        return None;
    }
    match (key, modifiers.shift) {
        (Key::Z, false) => Some("history.undo"),
        (Key::Z, true) | (Key::Y, false) => Some("history.redo"),
        _ => None,
    }
}
