//! Defiant's logger: the `log` implementation, the line format, the level
//! filter and the panic report. It knows no browser: finished lines go to a
//! [`LogSink`] the host hands in (`defiant-web` hands it the browser console).

mod chain;
mod config;
mod constants;
mod error;
mod logger;
mod panic;
mod sink;
mod start;

pub use chain::chain;
pub use config::LogConfig;
pub use error::LogError;
pub use sink::LogSink;
pub use start::start;
