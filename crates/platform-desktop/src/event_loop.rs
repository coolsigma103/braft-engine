use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop as WinitEventLoop};
use winit::window::WindowId;

use crate::error::{PlatformError, Result};
use crate::event::{ButtonState, PlatformEvent};
use crate::input::InputState;
use crate::window::{Window, WindowAttributesBuilder};

/// Implemented by the engine (`engine::App` glue) to receive frames + events.
///
/// The platform calls:
///   - `on_event(&mut self, event)` for every input/lifecycle event,
///   - `on_frame(&mut self, ctx)` when it's time to draw,
/// then asks for the next redraw.
///
/// This shape works unchanged on desktop, web (rAF), and mobile (resume loop).
pub trait AppHandler {
    /// Called for each input/lifecycle event. Default: no-op.
    fn on_event(&mut self, event: &PlatformEvent) {}

    /// Called once per frame. Request a redraw via `ctx.request_redraw()`.
    fn on_frame(&mut self, ctx: &mut FrameContext<'_>);
}

/// Passed to `on_frame`. Gives access to input, window, and frame timing.
pub struct FrameContext<'a> {
    pub input: &'a mut InputState,
    pub window: &'a Window,
    pub dt: Duration,
    /// True on the first frame after startup/resume.
    pub first_frame: bool,
    pub frame_index: u64,
}

impl FrameContext<'_> {
    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }
}

/// Entry point: build the event loop and run the app.
///
/// `attrs` lets the caller customize the window (use
/// `Window::default_attributes()` for the engine default).
pub fn run<A: AppHandler + 'static>(
    attrs: WindowAttributesBuilder,
    mut app: A,
) -> Result<()> {
    let event_loop = WinitEventLoop::new()?;
    // Poll continuously on desktop. (Web maps this to rAF.)
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut runner = Runner {
        app,
        attrs: Some(attrs),
        window: None,
        input: InputState::new(),
        last_frame: None,
        frame_index: 0,
    };

    event_loop.run_app(&mut runner)?;
    Ok(())
}

/// Internal `ApplicationHandler` that bridges winit → our `AppHandler`.
struct Runner<A: AppHandler> {
    app: A,
    attrs: Option<WindowAttributesBuilder>,
    window: Option<Window>,
    input: InputState,
    last_frame: Option<Instant>,
    frame_index: u64,
}

impl<A: AppHandler> Runner<A> {
    fn emit(&mut self, event: PlatformEvent) {
        self.input.handle(&event);
        self.app.on_event(&event);
    }
}

impl<A: AppHandler + 'static> ApplicationHandler for Runner<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return; // already created (mobile can resume multiple times)
        }
        let attrs = self
            .attrs
            .take()
            .unwrap_or_else(Window::with_attributes_default);
        let winit_window = event_loop
            .create_window(attrs.raw())
            .expect("window creation failed");
        self.window = Some(Window::from_winit(winit_window));
        self.last_frame = None;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.emit(PlatformEvent::CloseRequested);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.emit(PlatformEvent::WindowResized {
                    width: size.width,
                    height: size.height,
                });
                // Trigger a frame so the renderer can reconfigure its surface.
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::Focused(f) => {
                self.emit(PlatformEvent::WindowFocused(f));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let code = match event.physical_key {
                    winit::keyboard::PhysicalKey::Code(c) => Some(c),
                    winit::keyboard::PhysicalKey::Unidentified(_) => None,
                };
                self.emit(PlatformEvent::Key {
                    code,
                    state: ButtonState::from(event.state),
                    repeat: event.repeat,
                });
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.emit(PlatformEvent::MouseButton {
                    button: button.into(),
                    state: state.into(),
                });
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.emit(PlatformEvent::MouseMove {
                    x: position.x,
                    y: position.y,
                });
            }
            WindowEvent::CursorEntered { .. } => {
                self.emit(PlatformEvent::CursorEntered);
            }
            WindowEvent::CursorLeft { .. } => {
                self.emit(PlatformEvent::CursorLeft);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    winit::event::MouseScrollDelta::LineDelta(x, y) => (x as f64, y as f64),
                    winit::event::MouseScrollDelta::PixelDelta(p) => (p.x, p.y),
                };
                self.emit(PlatformEvent::MouseWheel { dx, dy });
            }
            WindowEvent::RedrawRequested => {
                let Some(window) = self.window.as_ref() else { return };

                let now = Instant::now();
                let dt = self
                    .last_frame
                    .map(|t| now - t)
                    .unwrap_or(Duration::ZERO);
                self.last_frame = Some(now);

                let first_frame = self.frame_index == 0;
                let mut ctx = FrameContext {
                    input: &mut self.input,
                    window,
                    dt,
                    first_frame,
                    frame_index: self.frame_index,
                };

                self.app.on_frame(&mut ctx);

                // Clear edge-triggered input after the frame consumed it.
                self.input.end_frame();
                self.frame_index += 1;

                // Schedule the next frame (browser rAF / desktop poll).
                window.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // On desktop with ControlFlow::Poll, redraws are driven by
        // `request_redraw`. On web, this is where rAF would be scheduled —
        // handled by winit internally. Nothing to do here.
    }
}

// Helper used when attrs is None (shouldn't normally happen, but keep
// `run` total).
impl Window {
    fn with_attributes_default() -> WindowAttributesBuilder {
        WindowAttributesBuilder { attrs: Window::default_attributes() }
    }
}