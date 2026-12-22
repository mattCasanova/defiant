//! `RenderCore`: the device, the queue, and where frames go.

use defiant_math::{Color, PixelSize};

use crate::color::wgpu_color;
use crate::constants::{DEVICE_LABEL, PASS_LABEL, POWER_PREFERENCE};
use crate::error::GpuError;
#[cfg(target_arch = "wasm32")]
use crate::error::NoFrameReason;
use crate::errors::log_uncaptured;
use crate::pass::Pass;
use crate::surface;

#[cfg(not(target_arch = "wasm32"))]
use crate::capture;
#[cfg(not(target_arch = "wasm32"))]
use crate::frame::Frame;

/// Owns the GPU device and where frames go: a page's canvas in the browser,
/// its own texture when headless. Keeps the clear color.
#[derive(Debug)]
pub struct RenderCore {
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    clear_color: Color,
    #[cfg(target_arch = "wasm32")]
    surface: wgpu::Surface<'static>,
    #[cfg(not(target_arch = "wasm32"))]
    target: wgpu::Texture,
}

impl RenderCore {
    /// Open the GPU with no screen and make a target texture of `size`.
    ///
    /// # Errors
    ///
    /// [`GpuError::Adapter`] or [`GpuError::Device`] if the GPU will not open;
    /// [`GpuError::TargetTooLarge`] if a side is larger than the GPU allows.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn headless(size: PixelSize) -> Result<Self, GpuError> {
        let instance = Self::instance();
        let (adapter, device, queue) = Self::open(&instance, None).await?;
        let limit = device.limits().max_texture_dimension_2d;
        if size.width > limit || size.height > limit {
            return Err(GpuError::TargetTooLarge {
                width: size.width,
                height: size.height,
                limit,
            });
        }
        let info = adapter.get_info();
        log::info!("GPU: {} ({:?})", info.name, info.backend);
        let target = capture::target(&device, size);
        Ok(Self {
            device,
            queue,
            config: surface::offscreen_config(size),
            clear_color: Color::BLACK,
            target,
        })
    }

    /// Set the GPU up to draw into a page's canvas.
    ///
    /// # Errors
    ///
    /// [`GpuError::Surface`], [`GpuError::Adapter`] or [`GpuError::Device`] if
    /// the GPU will not open; [`GpuError::NoFormat`] or [`GpuError::NoAlphaMode`]
    /// if the canvas offers none.
    #[cfg(target_arch = "wasm32")]
    pub async fn for_canvas(
        canvas: crate::CanvasTarget,
        size: PixelSize,
    ) -> Result<Self, GpuError> {
        let instance = Self::instance();
        let surface = instance
            .create_surface(canvas.into_surface_target())
            .map_err(|e| GpuError::Surface(Box::new(e)))?;
        let (adapter, device, queue) = Self::open(&instance, Some(&surface)).await?;
        let info = adapter.get_info();
        log::info!("GPU: {} ({:?})", info.name, info.backend);
        let config = surface::config(&surface, &adapter, size)?;
        surface.configure(&device, &config);
        Ok(Self {
            device,
            queue,
            config,
            clear_color: Color::BLACK,
            surface,
        })
    }

    /// Set the color every pass starts from. Black until set.
    pub const fn set_clear_color(&mut self, color: Color) {
        self.clear_color = color;
    }

    /// Begin one render pass that clears to the kept color.
    ///
    /// `&mut self` though S1 changes nothing: S4's uniform ring resets here.
    ///
    /// # Errors
    ///
    /// [`GpuError::NoFrame`] if the canvas gave no frame this time. Nothing is
    /// logged: the caller knows whether a skipped frame matters.
    #[expect(
        clippy::needless_pass_by_ref_mut,
        reason = "the shared signature with S4, where the uniform ring resets here"
    )]
    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(
            clippy::unnecessary_wraps,
            reason = "the shared signature with the canvas path, where no frame can come back"
        )
    )]
    pub fn begin_pass(&mut self) -> Result<Pass, GpuError> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some(PASS_LABEL),
            });

        #[cfg(target_arch = "wasm32")]
        let frame = self.next_frame()?;
        #[cfg(target_arch = "wasm32")]
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        #[cfg(not(target_arch = "wasm32"))]
        let view = self
            .target
            .create_view(&wgpu::TextureViewDescriptor::default());

        let render_pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(PASS_LABEL),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu_color(self.clear_color)),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();

        Ok(Pass {
            inner: render_pass,
            encoder,
            #[cfg(target_arch = "wasm32")]
            frame,
        })
    }

    /// End the pass, submit it, and show the frame (a canvas) or leave it in
    /// the target (headless).
    ///
    /// # Errors
    ///
    /// None in S1; the `Result` is for S4, where the uniform write comes first.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "the shared signature with S4, where the uniform write can fail"
    )]
    #[expect(
        clippy::needless_pass_by_ref_mut,
        reason = "the shared signature with S4"
    )]
    pub fn end_pass(&mut self, pass: Pass) -> Result<(), GpuError> {
        let Pass {
            inner: render_pass,
            encoder,
            #[cfg(target_arch = "wasm32")]
            frame,
        } = pass;
        drop(render_pass);
        self.queue.submit([encoder.finish()]);
        #[cfg(target_arch = "wasm32")]
        frame.present();
        Ok(())
    }

    /// Read back the headless target as the last `end_pass` left it.
    ///
    /// # Errors
    ///
    /// [`GpuError::Readback`] if the pixels do not come back.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture(&self) -> Result<Frame, GpuError> {
        capture::read_back(
            &self.device,
            &self.queue,
            &self.target,
            PixelSize::new(self.config.width, self.config.height),
        )
    }

    #[cfg(target_arch = "wasm32")]
    fn next_frame(&self) -> Result<wgpu::SurfaceTexture, GpuError> {
        use wgpu::CurrentSurfaceTexture as Current;
        match self.surface.get_current_texture() {
            Current::Success(frame) | Current::Suboptimal(frame) => Ok(frame),
            Current::Timeout => Err(GpuError::NoFrame(NoFrameReason::Timeout)),
            Current::Occluded => Err(GpuError::NoFrame(NoFrameReason::Occluded)),
            Current::Outdated => {
                self.surface.configure(&self.device, &self.config);
                Err(GpuError::NoFrame(NoFrameReason::Outdated))
            }
            Current::Lost => Err(GpuError::NoFrame(NoFrameReason::Lost)),
            Current::Validation => Err(GpuError::NoFrame(NoFrameReason::Validation)),
        }
    }

    fn instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle())
    }

    async fn open(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), GpuError> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: POWER_PREFERENCE,
                compatible_surface: surface,
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| GpuError::Adapter(Box::new(e)))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some(DEVICE_LABEL),
                ..Default::default()
            })
            .await
            .map_err(|e| GpuError::Device(Box::new(e)))?;
        log_uncaptured(&device);
        Ok((adapter, device, queue))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use defiant_math::PixelSize;
    use log::Level;

    use super::RenderCore;

    #[test]
    fn an_uncaptured_gpu_error_is_logged_not_a_panic() {
        let Some(core) = defiant_testgpu::or_skip(defiant_testgpu::block_on(RenderCore::headless(
            PixelSize::new(8, 8),
        ))) else {
            return;
        };
        let ((), lines) = defiant_testlog::logged(|| {
            let buffer = core.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("no usage"),
                size: 16,
                usage: wgpu::BufferUsages::empty(),
                mapped_at_creation: false,
            });
            drop(core.device.poll(wgpu::PollType::wait_indefinitely()));
            drop(buffer);
        });
        let errors = defiant_testlog::at(&lines, Level::Error);
        assert_eq!(errors.len(), 1, "{lines:?}");
    }
}
