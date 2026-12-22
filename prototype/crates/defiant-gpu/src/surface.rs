//! Surface configuration, for a canvas and for the headless target.

#[cfg(target_arch = "wasm32")]
use crate::error::GpuError;
use defiant_math::PixelSize;

use crate::constants::{MAX_FRAME_LATENCY, OFFSCREEN_FORMAT, PRESENT_MODE};

/// The first format that is not sRGB, else the first offered: Defiant's colors
/// are sRGB already, and a format that converts them to sRGB again washes them
/// out.
#[cfg_attr(
    not(target_arch = "wasm32"),
    cfg_attr(
        not(test),
        expect(dead_code, reason = "used by the canvas path, which is browser only")
    )
)]
pub(crate) fn pick_format(offered: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    offered
        .iter()
        .find(|format| !format.is_srgb())
        .or_else(|| offered.first())
        .copied()
}

fn base(size: PixelSize) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: OFFSCREEN_FORMAT,
        width: size.width.max(1),
        height: size.height.max(1),
        present_mode: PRESENT_MODE,
        desired_maximum_frame_latency: MAX_FRAME_LATENCY,
        alpha_mode: wgpu::CompositeAlphaMode::Opaque,
        view_formats: Vec::new(),
    }
}

/// The headless target's settings.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn offscreen_config(size: PixelSize) -> wgpu::SurfaceConfiguration {
    base(size)
}

/// What the canvas offers, logged at debug, and the settings chosen from it.
///
/// # Errors
///
/// [`GpuError::NoFormat`] or [`GpuError::NoAlphaMode`] if the surface offers none.
#[cfg(target_arch = "wasm32")]
pub(crate) fn config(
    surface: &wgpu::Surface<'_>,
    adapter: &wgpu::Adapter,
    size: PixelSize,
) -> Result<wgpu::SurfaceConfiguration, GpuError> {
    let caps = surface.get_capabilities(adapter);
    log::debug!(
        "surface formats offered: {:?}; alpha modes: {:?}",
        caps.formats,
        caps.alpha_modes
    );
    let format = pick_format(&caps.formats).ok_or(GpuError::NoFormat)?;
    let alpha_mode = caps
        .alpha_modes
        .first()
        .copied()
        .ok_or(GpuError::NoAlphaMode)?;
    log::debug!("surface format chosen: {format:?}, alpha {alpha_mode:?}");
    Ok(wgpu::SurfaceConfiguration {
        format,
        alpha_mode,
        ..base(size)
    })
}

#[cfg(test)]
mod tests {
    use defiant_math::PixelSize;
    use wgpu::TextureFormat;

    use super::{offscreen_config, pick_format};

    #[test]
    fn a_non_srgb_format_is_picked_over_an_srgb_one() {
        assert_eq!(
            pick_format(&[TextureFormat::Bgra8UnormSrgb, TextureFormat::Bgra8Unorm]),
            Some(TextureFormat::Bgra8Unorm)
        );
    }

    #[test]
    fn an_srgb_format_is_taken_when_it_is_all_there_is() {
        assert_eq!(
            pick_format(&[TextureFormat::Bgra8UnormSrgb]),
            Some(TextureFormat::Bgra8UnormSrgb)
        );
    }

    #[test]
    fn no_format_offered_gives_none() {
        assert_eq!(pick_format(&[]), None);
    }

    #[test]
    fn a_zero_side_becomes_one() {
        let config = offscreen_config(PixelSize::new(0, 0));
        assert_eq!((config.width, config.height), (1, 1));
        assert_eq!(config.format, TextureFormat::Rgba8Unorm);
    }
}
