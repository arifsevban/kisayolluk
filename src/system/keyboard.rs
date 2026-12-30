use std::sync::mpsc::Sender;
use crate::platform::windows::keyboard::{start_hotkey_listener, HotkeyHandle};

pub struct KeyboardManager {
    handle: Option<HotkeyHandle>,
    current_hotkey: String,
}

impl KeyboardManager {
    pub fn new() -> Self {
        Self {
            handle: None,
            current_hotkey: String::new(),
        }
    }

    pub fn start(&mut self, hotkey: &str, sender: Sender<()>) -> Result<(), String> {
        self.stop();
        let trimmed = hotkey.trim();
        if trimmed.is_empty() {
            self.current_hotkey.clear();
            return Ok(());
        }
        let handle = start_hotkey_listener(trimmed, sender)?;
        self.handle = Some(handle);
        self.current_hotkey = trimmed.to_string();
        Ok(())
    }

    pub fn current_hotkey(&self) -> &str {
        &self.current_hotkey
    }

    pub fn stop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.stop();
        }
    }
}

impl Drop for KeyboardManager {
    fn drop(&mut self) {
        self.stop();
    }
}
