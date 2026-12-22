//! Fixed values of the GPU layer.

/// Kind to laptop batteries: right for a web app that idles (S0-S1 Q5, recommended).
pub(crate) const POWER_PREFERENCE: wgpu::PowerPreference = wgpu::PowerPreference::LowPower;
/// Wait for the display refresh.
pub(crate) const PRESENT_MODE: wgpu::PresentMode = wgpu::PresentMode::Fifo;
/// Frames the GPU may queue ahead.
pub(crate) const MAX_FRAME_LATENCY: u32 = 2;
/// Device label, shown in GPU error messages.
pub(crate) const DEVICE_LABEL: &str = "defiant device";
/// Label of the one render pass a frame has in S1.
pub(crate) const PASS_LABEL: &str = "defiant clear pass";
/// Label of the headless target texture.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TARGET_LABEL: &str = "defiant headless target";
/// Label of the read-back buffer.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CAPTURE_LABEL: &str = "defiant capture buffer";
/// The headless target's format: RGBA in the order a PNG wants, and not sRGB,
/// so the clear color is stored as given.
pub(crate) const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Bytes in one RGBA pixel.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BYTES_PER_PIXEL: u32 = 4;
/// How many uncaptured GPU errors are logged in full before the rest are counted.
pub(crate) const GPU_ERRORS_LOGGED: u32 = 16;
