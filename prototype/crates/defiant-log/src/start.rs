//! Starting the logger.

use crate::config::LogConfig;
use crate::error::LogError;
use crate::logger::Logger;
use crate::panic::report;
use crate::sink::LogSink;

/// Set the panic hook and the global logger, then log one start line naming
/// the app and its version. Called once, by the host, first thing.
///
/// # Errors
///
/// [`LogError::AlreadySet`] if a logger was already set in this process.
pub fn start<S: LogSink + Clone>(config: LogConfig, sink: S) -> Result<(), LogError> {
    log::set_boxed_logger(Box::new(Logger {
        sink: sink.clone(),
        level: config.level,
    }))
    .map_err(|_already_set| LogError::AlreadySet)?;
    log::set_max_level(config.level);
    report(sink, config);
    log::info!("{} {} started", config.app_name, config.version);
    Ok(())
}
