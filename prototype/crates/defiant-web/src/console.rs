//! The browser console as a log sink.

use defiant_log::LogSink;
use web_sys::wasm_bindgen::JsValue;

/// Writes each finished line to the console, by level.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Console;

impl LogSink for Console {
    fn write(&self, level: log::Level, line: &str) {
        let value = JsValue::from_str(line);
        match level {
            log::Level::Error => web_sys::console::error_1(&value),
            log::Level::Warn => web_sys::console::warn_1(&value),
            log::Level::Info => web_sys::console::info_1(&value),
            log::Level::Debug | log::Level::Trace => web_sys::console::debug_1(&value),
        }
    }
}
