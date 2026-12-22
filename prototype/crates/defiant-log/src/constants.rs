//! Fixed values of the logger.

/// Targets whose lines are held to [`QUIET_LEVEL`] whatever the filter says:
/// they log every resource and shader at `info` and below.
pub(crate) const QUIET_TARGETS: [&str; 3] = ["wgpu_core", "wgpu_hal", "naga"];

/// The most a quiet target may log.
pub(crate) const QUIET_LEVEL: log::Level = log::Level::Warn;
