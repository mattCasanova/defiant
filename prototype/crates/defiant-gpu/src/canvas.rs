//! The canvas the web host hands over, without a `web-sys` type in this
//! crate's public API (S0-S1 Q3).
//!
//! `defiant-web` passes the element it found to [`CanvasTarget::from_canvas`].
//! The bound is a sealed trait this crate implements for `web-sys`'s canvas and
//! element types, so a caller never names a browser type from here. It costs
//! one `web-sys` entry in this crate's manifest (wasm32 only); the layer check
//! allows `web-sys` here for that reason alone.

use web_sys::wasm_bindgen::JsCast as _;

mod sealed {
    pub trait Sealed {}
    impl Sealed for web_sys::HtmlCanvasElement {}
    impl Sealed for web_sys::Element {}
}

/// Something that is, or may be, a `<canvas>`. Sealed: only this crate
/// implements it.
pub trait IntoCanvas: sealed::Sealed {
    #[doc(hidden)]
    fn into_canvas_element(self) -> Option<web_sys::HtmlCanvasElement>;
}

impl IntoCanvas for web_sys::HtmlCanvasElement {
    fn into_canvas_element(self) -> Option<web_sys::HtmlCanvasElement> {
        Some(self)
    }
}

impl IntoCanvas for web_sys::Element {
    fn into_canvas_element(self) -> Option<web_sys::HtmlCanvasElement> {
        self.dyn_into().ok()
    }
}

/// A page's `<canvas>`, ready to be drawn into by [`crate::RenderCore::for_canvas`].
#[derive(Debug)]
pub struct CanvasTarget(web_sys::HtmlCanvasElement);

impl CanvasTarget {
    /// Wrap a canvas, or an element that should be one. `None` if it is not a
    /// `<canvas>`.
    #[must_use]
    pub fn from_canvas<C: IntoCanvas>(canvas: C) -> Option<Self> {
        canvas.into_canvas_element().map(Self)
    }

    pub(crate) fn into_surface_target(self) -> wgpu::SurfaceTarget<'static> {
        wgpu::SurfaceTarget::Canvas(self.0)
    }
}
