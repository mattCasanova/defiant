//! How the logger starts.

/// The app's name and version, and the level to log from. The browser has no
/// `RUST_LOG`, so the host passes the level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogConfig {
    /// The app's name, used in the start line and the panic report.
    pub app_name: &'static str,
    /// The app's version.
    pub version: &'static str,
    /// The lowest level that is written.
    pub level: log::LevelFilter,
}

impl LogConfig {
    /// A config at `Info`.
    #[must_use]
    pub const fn new(app_name: &'static str, version: &'static str) -> Self {
        Self {
            app_name,
            version,
            level: log::LevelFilter::Info,
        }
    }
}
