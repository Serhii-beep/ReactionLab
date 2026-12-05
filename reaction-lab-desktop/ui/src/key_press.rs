use winit::keyboard::{Key, ModifiersState};

#[derive(Clone, Debug, PartialEq)]
pub struct KeyPress {
    pub key: Key,
    pub modifiers: ModifiersState,
    pub repeat: bool,
}

impl KeyPress {
    pub fn is_named(&self, named: winit::keyboard::NamedKey) -> bool {
        self.key == Key::Named(named)
    }

    pub fn is_character(&self, character: &str) -> bool {
        matches!(&self.key, Key::Character(typed) if typed.eq_ignore_ascii_case(character))
    }

    pub fn command(&self) -> bool {
        if cfg!(target_os = "macos") { self.modifiers.super_key() } else { self.modifiers.control_key() }
    }
}
