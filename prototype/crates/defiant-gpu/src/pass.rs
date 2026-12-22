//! An open frame: one render pass that clears, between `begin_pass` and `end_pass`.

/// The open frame. S1 gives it no public methods; S4 adds drawing.
///
/// `inner` is declared before `encoder`, so a `Pass` dropped without
/// `end_pass` ends its render pass before its encoder goes.
#[derive(Debug)]
pub struct Pass {
    pub(crate) inner: wgpu::RenderPass<'static>,
    pub(crate) encoder: wgpu::CommandEncoder,
    #[cfg(target_arch = "wasm32")]
    pub(crate) frame: wgpu::SurfaceTexture,
}
