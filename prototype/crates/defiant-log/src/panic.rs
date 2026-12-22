//! The panic report.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::config::LogConfig;
use crate::sink::LogSink;

/// Set the panic hook: it writes one `Error` line straight to the sink, not
/// through `log`, so a panic shows even with the filter at `Off`. Only the
/// first panic gets the full line.
pub(crate) fn report<S: LogSink + Clone>(sink: S, config: LogConfig) {
    let first = Arc::new(AtomicBool::new(true));
    std::panic::set_hook(Box::new(move |info| {
        let message = payload_text(info.payload());
        let location = info
            .location()
            .map_or_else(|| "<unknown>".to_owned(), ToString::to_string);
        let is_first = first.swap(false, Ordering::SeqCst);
        sink.write(
            log::Level::Error,
            &panic_line(is_first, &config, &location, &message),
        );
    }));
}

/// A panic's message, whether it was a `&str` or a `String`.
pub(crate) fn payload_text(payload: &(dyn Any + Send)) -> String {
    payload.downcast_ref::<&str>().map_or_else(
        || {
            payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| "<non-string panic payload>".to_owned())
        },
        |s| (*s).to_owned(),
    )
}

/// The line for a panic.
pub(crate) fn panic_line(first: bool, config: &LogConfig, location: &str, message: &str) -> String {
    if first {
        format!(
            "{} {} panicked at {location}: {message}",
            config.app_name, config.version
        )
    } else {
        format!("panicked again while panicking, at {location}: {message}")
    }
}

#[cfg(test)]
mod tests {
    use super::{panic_line, payload_text};
    use crate::config::LogConfig;

    #[test]
    fn a_panic_message_is_read_whether_it_was_borrowed_or_built() {
        let borrowed: &str = "borrowed";
        assert_eq!(payload_text(&borrowed), "borrowed");
        assert_eq!(payload_text(&String::from("built")), "built");
        assert_eq!(payload_text(&7_u8), "<non-string panic payload>");
    }

    #[test]
    fn a_first_panic_names_the_app_the_place_and_the_message() {
        let config = LogConfig::new("demo", "0.1.0");
        assert_eq!(
            panic_line(true, &config, "src/main.rs:3:5", "boom"),
            "demo 0.1.0 panicked at src/main.rs:3:5: boom"
        );
    }

    #[test]
    fn a_later_panic_says_it_panicked_again() {
        let config = LogConfig::new("demo", "0.1.0");
        assert_eq!(
            panic_line(false, &config, "src/main.rs:3:5", "boom"),
            "panicked again while panicking, at src/main.rs:3:5: boom"
        );
    }
}
