use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("event loop error: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),

    #[error("window creation failed: {0}")]
    Window(#[from] winit::error::OsError),

    #[error("surface/device error: {0}")]
    Surface(String),
}

pub type Result<T> = std::result::Result<T, PlatformError>;