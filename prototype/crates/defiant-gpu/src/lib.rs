//! Defiant's GPU layer: the only crate that names `wgpu`. No `wgpu` type is in
//! its public API, and it knows nothing about the browser: `defiant-web` finds
//! the canvas and hands it over as a `CanvasTarget` (browser builds only).
//!
//! Native builds have only the headless path, which draws into a texture and
//! reads the pixels back ([`RenderCore::capture`]).

#[cfg(not(target_arch = "wasm32"))]
mod capture;
mod color;
mod constants;
mod error;
mod errors;
#[cfg(not(target_arch = "wasm32"))]
mod frame;
mod pass;
#[cfg(not(target_arch = "wasm32"))]
mod png;
mod render_core;
mod surface;

#[cfg(target_arch = "wasm32")]
mod canvas;

#[cfg(target_arch = "wasm32")]
pub use canvas::CanvasTarget;
pub use error::{GpuError, NoFrameReason};

#[cfg(not(target_arch = "wasm32"))]
pub use frame::Frame;
pub use pass::Pass;
pub use render_core::RenderCore;
