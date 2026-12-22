//! Finding the canvas on the page.

use defiant_gpu::CanvasTarget;
use defiant_math::PixelSize;
use web_sys::HtmlCanvasElement;
use web_sys::wasm_bindgen::JsCast as _;

use crate::error::WebError;

/// The `<canvas>` with `id`, and its size in device pixels (its `width` and
/// `height` attributes as they are; CSS size and pixel ratio wait for S2).
pub(crate) fn find(id: &str) -> Result<(CanvasTarget, PixelSize), WebError> {
    let window = web_sys::window().ok_or(WebError::NoWindow)?;
    let document = window.document().ok_or(WebError::NoDocument)?;
    let element = document
        .get_element_by_id(id)
        .ok_or_else(|| WebError::NoCanvas { id: id.to_owned() })?;
    let canvas: HtmlCanvasElement = element
        .dyn_into()
        .map_err(|_element| WebError::NotACanvas { id: id.to_owned() })?;
    let size = PixelSize::new(canvas.width(), canvas.height());
    let target = CanvasTarget::from_canvas(canvas)
        .ok_or_else(|| WebError::NotACanvas { id: id.to_owned() })?;
    Ok((target, size))
}
