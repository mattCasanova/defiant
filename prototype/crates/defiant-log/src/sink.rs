//! Where finished log lines go.

/// Where finished log lines go. `Send + Sync` because `log::Log` and the panic
/// hook both ask for it.
pub trait LogSink: Send + Sync + 'static {
    /// Write one finished line, at `level`.
    fn write(&self, level: log::Level, line: &str);
}
