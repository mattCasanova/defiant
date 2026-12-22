//! For tests: skip cleanly where no GPU opens, unless one is required.
//!
//! A dev-dependency only; the layer check holds that.

use std::fmt::Display;
use std::future::Future;

/// Set to `1` to turn a skipped GPU test into a failure.
const REQUIRE_GPU: &str = "DEFIANT_REQUIRE_GPU";

/// The opened GPU, or `None` when there is none and the test may skip.
///
/// # Panics
///
/// If `DEFIANT_REQUIRE_GPU=1` is set and no GPU opened.
#[must_use]
#[expect(
    clippy::print_stderr,
    reason = "a test helper saying it skipped, to the test runner's output"
)]
pub fn or_skip<T, E: Display>(opened: Result<T, E>) -> Option<T> {
    match opened {
        Ok(value) => Some(value),
        Err(error) => {
            assert!(
                std::env::var(REQUIRE_GPU).as_deref() != Ok("1"),
                "{REQUIRE_GPU}=1 is set, but no GPU opened: {error}"
            );
            eprintln!("SKIPPED: no GPU opened: {error}");
            None
        }
    }
}

/// Wait for a future on this thread, for the GPU's async setup in tests.
/// The only place `pollster` is named.
pub fn block_on<F: Future>(future: F) -> F::Output {
    pollster::block_on(future)
}

#[cfg(test)]
mod tests {
    use super::{block_on, or_skip};

    #[test]
    fn an_opened_gpu_is_handed_back() {
        assert_eq!(or_skip::<u8, &str>(Ok(7)), Some(7));
    }

    #[test]
    fn no_gpu_skips_unless_one_is_required() {
        if std::env::var("DEFIANT_REQUIRE_GPU").as_deref() == Ok("1") {
            return;
        }
        assert_eq!(or_skip::<u8, &str>(Err("no adapter")), None);
    }

    #[test]
    fn a_required_gpu_that_is_missing_fails_by_name() {
        if std::env::var("DEFIANT_REQUIRE_GPU").as_deref() != Ok("1") {
            return;
        }
        let result = std::panic::catch_unwind(|| or_skip::<u8, &str>(Err("no adapter")));
        let message = result.expect_err("must panic");
        let text = message
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_default();
        assert!(text.contains("DEFIANT_REQUIRE_GPU"), "{text}");
    }

    #[test]
    fn block_on_returns_what_the_future_gives() {
        assert_eq!(block_on(async { 42 }), 42);
    }
}
