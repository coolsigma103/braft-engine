use winit::event::{ElementState, MouseButton as WinitMouseButton};
use winit::keyboard::{KeyCode, PhysicalKey};

/// Keyboard/mouse event, winit-agnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

impl From<WinitMouseButton> for MouseButton {
    fn from(b: WinitMouseButton) -> Self {
        match b {
            WinitMouseButton::Left => Self::Left,
            WinitMouseButton::Right => Self::Right,
            WinitMouseButton::Middle => Self::Middle,
            WinitMouseButton::Back => Self::Back,
            WinitMouseButton::Forward => Self::Forward,
            WinitMouseButton::Other(n) => Self::Other(n),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Pressed,
    Released,
}

impl From<ElementState> for ButtonState {
    fn from(s: ElementState) -> Self {
        match s {
            ElementState::Pressed => Self::Pressed,
            ElementState::Released => Self::Released,
        }
    }
}

/// Platform-level event delivered to the engine each frame.
///
/// This is deliberately small: input events + lifecycle. Rendering-related
/// events (`RedrawRequested`) are handled inside the loop, not forwarded,
/// because the engine drives rendering explicitly.
#[derive(Debug, Clone, Copy)]
pub enum PlatformEvent {
    Key {
        /// Physical key code (layout-independent). `None` for keys winit
        /// can't map (rare).
        code: Option<KeyCode>,
        state: ButtonState,
        repeat: bool,
    },
    MouseButton {
        button: MouseButton,
        state: ButtonState,
    },
    MouseMove {
        /// Position in physical pixels, relative to the window's top-left.
        x: f64,
        y: f64,
    },
    MouseWheel {
        /// Horizontal + vertical scroll delta (in lines or pixels; winit
        /// normalizes per-platform — treat as "some scroll amount").
        dx: f64,
        dy: f64,
    },
    CursorEntered,
    CursorLeft,
    WindowResized {
        width: u32,
        height: u32,
    },
    WindowFocused(bool),
    CloseRequested,
}