use std::time::SystemTime;

/// Shared application dependencies. Keep this independent of HTTP and gRPC so
/// both transports can call the same domain services as the daemon grows.
#[derive(Clone, Debug)]
pub struct AppState {
    started_at: SystemTime,
}

impl AppState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            started_at: SystemTime::now(),
        }
    }

    #[must_use]
    pub fn started_at(&self) -> SystemTime {
        self.started_at
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
