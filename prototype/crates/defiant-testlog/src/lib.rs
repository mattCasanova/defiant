//! For tests: what the code under test wrote to the log.
//!
//! Each thread has its own lines, so tests running side by side do not see
//! each other's. A dev-dependency only; the layer check holds that.

use std::cell::RefCell;
use std::sync::Once;

use log::{Level, LevelFilter, Log, Metadata, Record};

thread_local! {
    static LINES: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
}

struct Capture;

impl Log for Capture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        LINES.with_borrow_mut(|lines| lines.push((record.level(), record.args().to_string())));
    }

    fn flush(&self) {}
}

/// Run `work`; return what it returned and what it logged on this thread,
/// oldest first.
///
/// # Panics
///
/// If the test binary has set a logger of its own.
#[expect(
    clippy::expect_used,
    reason = "a test helper: with another logger set no line is read, and the test must fail, not pass blind"
)]
pub fn logged<T, W: FnOnce() -> T>(work: W) -> (T, Vec<(Level, String)>) {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        log::set_logger(&Capture).expect("no other logger is set in this crate's tests");
        log::set_max_level(LevelFilter::Trace);
    });
    LINES.with_borrow_mut(Vec::clear);
    let out = work();
    (out, LINES.with_borrow_mut(std::mem::take))
}

/// The lines of `lines` at `level`.
#[must_use]
pub fn at(lines: &[(Level, String)], level: Level) -> Vec<&str> {
    lines
        .iter()
        .filter(|(at, _)| *at == level)
        .map(|(_, line)| line.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use log::Level;

    use super::{at, logged};

    #[test]
    fn lines_are_captured_in_order() {
        let ((), lines) = logged(|| {
            log::info!("one");
            log::warn!("two");
        });
        assert_eq!(
            lines,
            vec![
                (Level::Info, "one".to_owned()),
                (Level::Warn, "two".to_owned())
            ]
        );
    }

    #[test]
    fn each_call_starts_empty() {
        drop(logged(|| log::info!("old")));
        let ((), lines) = logged(|| {});
        assert_eq!(lines, []);
    }

    #[test]
    fn at_keeps_only_that_level() {
        let ((), lines) = logged(|| {
            log::info!("one");
            log::error!("bad");
        });
        assert_eq!(at(&lines, Level::Error), vec!["bad"]);
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "the one thread test: it proves lines are kept per thread"
    )]
    fn another_thread_has_its_own_lines() {
        let ((), lines) = logged(|| {
            log::info!("main");
            let other = std::thread::spawn(|| logged(|| log::info!("other")).1);
            let other = other.join().expect("thread finished");
            assert_eq!(other.len(), 1);
        });
        assert_eq!(at(&lines, Level::Info), vec!["main"]);
    }
}
