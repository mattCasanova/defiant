#![cfg(not(target_arch = "wasm32"))]
//! The headless target texture, and reading it back.

use std::sync::mpsc;

use defiant_math::PixelSize;
use defiant_math::num::usize_from_u32;

use crate::constants::{BYTES_PER_PIXEL, CAPTURE_LABEL, OFFSCREEN_FORMAT, TARGET_LABEL};
use crate::error::GpuError;
use crate::frame::Frame;

/// The texture a headless core draws into.
pub(crate) fn target(device: &wgpu::Device, size: PixelSize) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(TARGET_LABEL),
        size: wgpu::Extent3d {
            width: size.width.max(1),
            height: size.height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: OFFSCREEN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// Bytes per row of a read-back buffer: the row rounded up to `wgpu`'s alignment.
pub(crate) const fn padded_row_bytes(width: u32) -> u32 {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let row = width * BYTES_PER_PIXEL;
    row.div_ceil(align) * align
}

/// Drop the padding at the end of each read-back row.
pub(crate) fn unpad_rows(padded: &[u8], width: u32, height: u32) -> Vec<u8> {
    let row = usize_from_u32(width * BYTES_PER_PIXEL);
    let stride = usize_from_u32(padded_row_bytes(width));
    let mut out = Vec::with_capacity(row * usize_from_u32(height));
    for y in 0..usize_from_u32(height) {
        let start = y * stride;
        if let Some(line) = padded.get(start..start + row) {
            out.extend_from_slice(line);
        }
    }
    out
}

/// Copy `target` into a buffer and read the pixels back. Blocks until the GPU
/// is done, which is why it is native only.
pub(crate) fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
    size: PixelSize,
) -> Result<Frame, GpuError> {
    let width = size.width.max(1);
    let height = size.height.max(1);
    let padded = padded_row_bytes(width);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(CAPTURE_LABEL),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some(CAPTURE_LABEL),
    });
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);

    let (tx, rx) = mpsc::channel();
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            // The receiver may be gone only if this function already returned.
            // The receiver is gone only if `read_back` already returned.
            tx.send(result).unwrap_or(());
        });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| GpuError::Readback(Box::new(e)))?;
    rx.recv()
        .map_err(|e| GpuError::Readback(Box::new(e)))?
        .map_err(|e| GpuError::Readback(Box::new(e)))?;
    let view = buffer.slice(..).get_mapped_range();
    let rgba = unpad_rows(&view, width, height);
    drop(view);
    buffer.unmap();
    Ok(Frame::new(width, height, rgba))
}

#[cfg(test)]
mod tests {
    use super::{padded_row_bytes, unpad_rows};

    #[test]
    fn rows_are_padded_to_256_bytes() {
        assert_eq!(padded_row_bytes(64), 256);
        assert_eq!(padded_row_bytes(1), 256);
        assert_eq!(padded_row_bytes(65), 512);
    }

    #[test]
    fn unpadding_drops_the_end_of_each_row() {
        let mut padded = vec![0_u8; 256 * 2];
        padded.splice(0..8, [1, 2, 3, 4, 5, 6, 7, 8]);
        padded.splice(256..264, [9, 9, 9, 9, 8, 8, 8, 8]);
        assert_eq!(
            unpad_rows(&padded, 2, 2),
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 9, 9, 9, 8, 8, 8, 8]
        );
    }

    #[test]
    fn a_row_that_needs_no_padding_is_kept_whole() {
        assert_eq!(padded_row_bytes(64), 64 * 4);
    }
}
