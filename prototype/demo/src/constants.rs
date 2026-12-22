//! The demo's fixed values.

use defiant_log::LogConfig;

/// The canvas the page holds.
pub(crate) const CANVAS_ID: &str = "defiant";
/// The clear color, the same as the pixel test and the snapshot PNG.
pub(crate) const BACKGROUND: u32 = 0x33_66_99;
/// The demo names itself and picks its level.
pub(crate) const LOG: LogConfig = LogConfig {
    app_name: "demo",
    version: env!("CARGO_PKG_VERSION"),
    level: log::LevelFilter::Debug,
};
