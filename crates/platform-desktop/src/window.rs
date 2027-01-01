use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::window::{Window as WinitWindow, WindowAttributes};

/// Owned window wrapper. Cheap to clone via `Arc` internally when sharing
/// with the renderer (the raw handle is obtained through `raw_window_handle`).
pub struct Window {
    inner: Arc<WinitWindow>,
}

impl Window {
    pub(crate) fn from_winit(inner: WinitWindow) -> Self {
        Self { inner: Arc::new(inner) }
    }

    /// Default window attributes for the engine: 1280x720, resizable,
    /// titled "Untitled".
    pub fn default_attributes() -> WindowAttributes {
        WindowAttributes::default()
            .with_title("Untitled")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_resizable(true)
    }

    /// Build a window from custom attributes (escape hatch for users who
    /// want fullscreen, decorations off, etc.).
    pub fn with_attributes(attrs: WindowAttributes) -> WindowAttributesBuilder {
        WindowAttributesBuilder { attrs }
    }

    /// Inner size in physical pixels.
    pub fn size(&self) -> (u32, u32) {
        let s = self.inner.inner_size();
        (s.width, s.height)
    }

    /// Request a redraw (call after state changes; winit coalesces).
    pub fn request_redraw(&self) {
        self.inner.request_redraw();
    }

    pub fn set_title(&self, title: &str) {
        self.inner.set_title(title);
    }

    /// Escape hatch: get the underlying winit window for anything we haven't
    /// wrapped (fullscreen, cursor grab, monitor queries, …).
    pub fn as_winit(&self) -> &WinitWindow {
        &self.inner
    }

    /// Shared handle, needed because wgpu surfaces borrow the window.
    pub fn clone_handle(&self) -> WindowHandle {
        WindowHandle { inner: Arc::clone(&self.inner) }
    }
}

/// Clonable handle to the window, used by the renderer to create a surface.
pub struct WindowHandle {
    inner: Arc<WinitWindow>,
}

impl WindowHandle {
    pub fn size(&self) -> (u32, u32) {
        let s = self.inner.inner_size();
        (s.width, s.height)
    }

    pub fn as_winit(&self) -> &WinitWindow {
        &self.inner
    }
}

impl raw_window_handle::HasWindowHandle for WindowHandle {
    fn window_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        self.inner.window_handle()
    }
}

impl raw_window_handle::HasDisplayHandle for WindowHandle {
    fn display_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        self.inner.display_handle()
    }
}

/// Small builder so users can tweak attributes fluently.
pub struct WindowAttributesBuilder {
    attrs: WindowAttributes,
}

impl WindowAttributesBuilder {
    pub fn with_title(mut self, t: impl Into<String>) -> Self {
        self.attrs = self.attrs.with_title(t);
        self
    }
    pub fn with_size(mut self, w: f64, h: f64) -> Self {
        self.attrs = self.attrs.with_inner_size(LogicalSize::new(w, h));
        self
    }
    pub fn with_resizable(mut self, r: bool) -> Self {
        self.attrs = self.attrs.with_resizable(r);
        self
    }
    pub fn with_maximized(mut self, m: bool) -> Self {
        self.attrs = self.attrs.with_maximized(m);
        self
    }
    pub fn with_decorations(mut self, d: bool) -> Self {
        self.attrs = self.attrs.with_decorations(d);
        self
    }
    pub fn with_transparent(mut self, t: bool) -> Self {
        self.attrs = self.attrs.with_transparent(t);
        self
    }
    /// Escape hatch: replace the whole attribute set with a raw winit one.
    pub fn raw(self) -> WindowAttributes {
        self.attrs
    }
}