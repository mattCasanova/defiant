//! `wgpu`'s uncaptured errors, logged instead of panicking.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::constants::GPU_ERRORS_LOGGED;

/// Counts uncaptured errors so a mistake repeated every frame cannot flood the log.
#[derive(Debug)]
pub(crate) struct ErrorCount {
    seen: AtomicU32,
    limit: u32,
}

impl ErrorCount {
    pub(crate) const fn new(limit: u32) -> Self {
        Self {
            seen: AtomicU32::new(0),
            limit,
        }
    }

    /// The line to log for this error, or `None` once the notice was logged.
    pub(crate) fn line(&self, error: &str) -> Option<String> {
        let before = self
            .seen
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                Some(n.saturating_add(1))
            })
            .unwrap_or(u32::MAX);
        match before.cmp(&self.limit) {
            std::cmp::Ordering::Less => Some(format!("GPU error: {error}")),
            std::cmp::Ordering::Equal => {
                Some(format!("GPU errors past {} are not logged", self.limit))
            }
            std::cmp::Ordering::Greater => None,
        }
    }
}

/// Log `wgpu`'s uncaptured errors. Without a handler, `wgpu` panics on one on
/// native backends, so the first bad call in a test would stop the run.
pub(crate) fn log_uncaptured(device: &wgpu::Device) {
    let count = ErrorCount::new(GPU_ERRORS_LOGGED);
    device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
        if let Some(line) = count.line(&error.to_string()) {
            log::error!("{line}");
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::ErrorCount;

    #[test]
    fn the_first_gpu_errors_are_logged_in_full() {
        let count = ErrorCount::new(2);
        assert_eq!(count.line("a").as_deref(), Some("GPU error: a"));
        assert_eq!(count.line("b").as_deref(), Some("GPU error: b"));
    }

    #[test]
    fn past_the_limit_one_line_says_the_rest_are_not_logged() {
        let count = ErrorCount::new(1);
        drop(count.line("a"));
        assert_eq!(
            count.line("b").as_deref(),
            Some("GPU errors past 1 are not logged")
        );
        assert_eq!(count.line("c"), None);
    }
}
