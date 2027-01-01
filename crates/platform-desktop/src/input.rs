use std::collections::HashSet;
use winit::keyboard::KeyCode;

use crate::event::{ButtonState, MouseButton, PlatformEvent};

/// Snapshot of input state, updated from events and queryable per frame.
///
/// "Pressed" sets are edge-triggered and cleared by [`InputState::end_frame`].
#[derive(Debug, Default)]
pub struct InputState {
    keys_down: HashSet<KeyCode>,
    keys_pressed: HashSet<KeyCode>,
    keys_released: HashSet<KeyCode>,

    mouse_down: HashSet<MouseButton>,
    mouse_pressed: HashSet<MouseButton>,
    mouse_released: HashSet<MouseButton>,

    mouse_pos: (f64, f64),
    mouse_delta: (f64, f64),

    focused: bool,
}

impl InputState {
    pub fn new() -> Self {
        Self { focused: true, ..Default::default() }
    }

    /// Feed one platform event. Called by the event loop.
    pub fn handle(&mut self, ev: &PlatformEvent) {
        match *ev {
            PlatformEvent::Key { code: Some(code), state, .. } => match state {
                ButtonState::Pressed => {
                    if self.keys_down.insert(code) {
                        self.keys_pressed.insert(code);
                    }
                }
                ButtonState::Released => {
                    self.keys_down.remove(&code);
                    self.keys_released.insert(code);
                }
            },
            PlatformEvent::MouseButton { button, state } => match state {
                ButtonState::Pressed => {
                    if self.mouse_down.insert(button) {
                        self.mouse_pressed.insert(button);
                    }
                }
                ButtonState::Released => {
                    self.mouse_down.remove(&button);
                    self.mouse_released.insert(button);
                }
            },
            PlatformEvent::MouseMove { x, y } => {
                self.mouse_delta.0 += x - self.mouse_pos.0;
                self.mouse_delta.1 += y - self.mouse_pos.1;
                self.mouse_pos = (x, y);
            }
            PlatformEvent::WindowFocused(f) => self.focused = f,
            PlatformEvent::CursorLeft => {
                // Drop button state so a held button doesn't "stick" after
                // the cursor leaves the window.
                for b in self.mouse_down.drain() {
                    self.mouse_released.insert(b);
                }
            }
            _ => {}
        }
    }

    /// Clear per-frame edge-triggered sets. Call once at the end of each frame.
    pub fn end_frame(&mut self) {
        self.keys_pressed.clear();
        self.keys_released.clear();
        self.mouse_pressed.clear();
        self.mouse_released.clear();
        self.mouse_delta = (0.0, 0.0);
    }

    // ---- Queries ----

    pub fn key_down(&self, code: KeyCode) -> bool {
        self.keys_down.contains(&code)
    }
    pub fn key_pressed(&self, code: KeyCode) -> bool {
        self.keys_pressed.contains(&code)
    }
    pub fn key_released(&self, code: KeyCode) -> bool {
        self.keys_released.contains(&code)
    }

    pub fn mouse_button_down(&self, b: MouseButton) -> bool {
        self.mouse_down.contains(&b)
    }
    pub fn mouse_button_pressed(&self, b: MouseButton) -> bool {
        self.mouse_pressed.contains(&b)
    }
    pub fn mouse_button_released(&self, b: MouseButton) -> bool {
        self.mouse_released.contains(&b)
    }

    /// Cursor position in physical pixels.
    pub fn mouse_pos(&self) -> (f64, f64) {
        self.mouse_pos
    }
    /// Cursor movement since last `end_frame`.
    pub fn mouse_delta(&self) -> (f64, f64) {
        self.mouse_delta
    }
    pub fn focused(&self) -> bool {
        self.focused
    }
}