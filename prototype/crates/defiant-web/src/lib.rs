//! Defiant's web host: the only crate that names the browser (`web-sys`,
//! `wasm-bindgen`, `wasm-bindgen-futures`). It finds the canvas, hands the
//! browser console to `defiant-log` as its sink, and starts the GPU.
//!
//! The browser code is behind `#[cfg(target_arch = "wasm32")]`, so natively
//! this crate is its error type and nothing else.

mod error;

#[cfg(target_arch = "wasm32")]
mod canvas;
#[cfg(target_arch = "wasm32")]
mod console;
#[cfg(target_arch = "wasm32")]
mod start;

pub use error::WebError;
#[cfg(target_arch = "wasm32")]
pub use start::start;
