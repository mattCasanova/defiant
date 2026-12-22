//! The `log::Log` implementation: filter, format, hand to the sink.

use std::fmt;

use crate::constants::{QUIET_LEVEL, QUIET_TARGETS};
use crate::sink::LogSink;

/// Formats each record and writes it to the sink.
pub(crate) struct Logger<S> {
    pub(crate) sink: S,
    pub(crate) level: log::LevelFilter,
}

impl<S: LogSink> log::Log for Logger<S> {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        allowed(self.level, metadata.target(), metadata.level())
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            self.sink.write(
                record.level(),
                &line(record.level(), record.target(), record.args()),
            );
        }
    }

    fn flush(&self) {}
}

/// Whether a record at `level` from `target` passes `filter`, with the quiet
/// targets capped at [`QUIET_LEVEL`].
pub(crate) fn allowed(filter: log::LevelFilter, target: &str, level: log::Level) -> bool {
    if level > filter {
        return false;
    }
    let quiet = QUIET_TARGETS.iter().any(|quiet| {
        target == *quiet
            || target
                .strip_prefix(quiet)
                .is_some_and(|rest| rest.starts_with("::"))
    });
    !(quiet && level > QUIET_LEVEL)
}

/// The one line format: `LEVEL target: message`. No timestamp: the console
/// keeps its own, and `SystemTime::now` panics in the browser.
pub(crate) fn line(level: log::Level, target: &str, message: &fmt::Arguments<'_>) -> String {
    format!("{level} {target}: {message}")
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use log::{Level, LevelFilter, Log as _};

    use super::{Logger, allowed};
    use crate::sink::LogSink;

    #[derive(Clone, Default)]
    struct Keep(Arc<Mutex<Vec<(Level, String)>>>);

    impl LogSink for Keep {
        fn write(&self, level: Level, line: &str) {
            self.0
                .lock()
                .expect("not poisoned")
                .push((level, line.to_owned()));
        }
    }

    fn logger(level: LevelFilter) -> (Logger<Keep>, Keep) {
        let keep = Keep::default();
        (
            Logger {
                sink: keep.clone(),
                level,
            },
            keep,
        )
    }

    fn lines(keep: &Keep) -> Vec<(Level, String)> {
        keep.0.lock().expect("not poisoned").clone()
    }

    fn send(logger: &Logger<Keep>, level: Level, target: &str, message: &str) {
        logger.log(
            &log::Record::builder()
                .level(level)
                .target(target)
                .args(format_args!("{message}"))
                .build(),
        );
    }

    #[test]
    fn a_line_is_written_with_its_level_and_target() {
        let (logger, keep) = logger(LevelFilter::Info);
        send(&logger, Level::Info, "defiant_gpu", "GPU: test");
        assert_eq!(
            lines(&keep),
            vec![(Level::Info, "INFO defiant_gpu: GPU: test".to_owned())]
        );
    }

    #[test]
    fn a_line_below_the_level_is_not_written() {
        let (logger, keep) = logger(LevelFilter::Info);
        send(&logger, Level::Debug, "defiant_gpu", "quiet");
        assert_eq!(lines(&keep), []);
        assert!(
            !logger.enabled(
                &log::Metadata::builder()
                    .level(Level::Debug)
                    .target("defiant_gpu")
                    .build()
            )
        );
    }

    #[test]
    fn every_level_reaches_the_sink_as_that_level() {
        let (logger, keep) = logger(LevelFilter::Trace);
        send(&logger, Level::Warn, "t", "w");
        send(&logger, Level::Error, "t", "e");
        let levels: Vec<Level> = lines(&keep).into_iter().map(|(l, _)| l).collect();
        assert_eq!(levels, vec![Level::Warn, Level::Error]);
    }

    #[test]
    fn wgpu_info_lines_are_held_back_under_a_debug_filter() {
        assert!(!allowed(
            LevelFilter::Debug,
            "wgpu_core::device",
            Level::Info
        ));
        assert!(allowed(LevelFilter::Debug, "wgpu_core", Level::Warn));
        assert!(allowed(LevelFilter::Debug, "defiant_gpu", Level::Debug));
        assert!(allowed(LevelFilter::Debug, "wgpu_corex", Level::Info));
    }
}
