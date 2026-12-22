//! Starting Defiant on a page: S1 draws one cleared frame.

use defiant_gpu::{CanvasTarget, RenderCore};
use defiant_log::{LogConfig, LogError, LogSink as _, chain};
use defiant_math::{Color, PixelSize};

use crate::console::Console;
use crate::error::WebError;

/// Start the logger on the browser console, then clear the canvas with
/// `canvas_id` to `background`, once.
pub fn start(log: LogConfig, canvas_id: &str, background: Color) {
    if defiant_log::start(log, Console) == Err(LogError::AlreadySet) {
        Console.write(log::Level::Error, &LogError::AlreadySet.to_string());
    }
    let id = canvas_id.to_owned();
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(error) = clear_once(&id, background).await {
            log::error!("could not draw: {}", chain(&error));
        }
    });
}

async fn clear_once(id: &str, background: Color) -> Result<(), WebError> {
    let (canvas, size): (CanvasTarget, PixelSize) = crate::canvas::find(id)?;
    let mut core = RenderCore::for_canvas(canvas, size).await?;
    core.set_clear_color(background);
    let pass = core.begin_pass()?;
    core.end_pass(pass)?;
    log::info!(
        "cleared canvas \"{id}\" ({}x{}) to #{:02X}{:02X}{:02X}",
        size.width,
        size.height,
        byte(background.r),
        byte(background.g),
        byte(background.b)
    );
    // Kept for the life of the page. With the core dropped after the one
    // frame, headless Chrome showed a white canvas, not the clear color
    // (S1.12). Held in a closure the page owns, never in a static; S2's frame
    // loop will hold it.
    wasm_bindgen_futures::spawn_local(async move {
        let _kept = core;
        std::future::pending::<()>().await;
    });
    Ok(())
}

/// A 0-to-1 channel as a byte, for the log line.
fn byte(channel: f32) -> u8 {
    let scaled = (channel.clamp(0.0, 1.0) * 255.0).round();
    format!("{scaled:.0}").parse().unwrap_or(0)
}
