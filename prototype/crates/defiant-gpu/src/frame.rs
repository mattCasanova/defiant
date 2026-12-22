//! A captured frame: RGBA pixels read back from the headless target.

use std::io;
use std::path::Path;

use defiant_math::num::usize_from_u32;

use crate::constants::BYTES_PER_PIXEL;
use crate::png;

/// A frame read back from the GPU: `width * height` RGBA pixels, row by row
/// from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Frame {
    /// A frame from tightly packed RGBA bytes.
    #[must_use]
    pub(crate) const fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            width,
            height,
            rgba,
        }
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The pixel at (`x`, `y`), or `None` outside the frame.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let bpp = usize_from_u32(BYTES_PER_PIXEL);
        let start = (usize_from_u32(y) * usize_from_u32(self.width) + usize_from_u32(x)) * bpp;
        let bytes = self.rgba.get(start..start + bpp)?;
        <[u8; 4]>::try_from(bytes).ok()
    }

    /// The frame as PNG bytes.
    ///
    /// # Errors
    ///
    /// If the pixels do not match the size.
    pub fn to_png(&self) -> io::Result<Vec<u8>> {
        png::encode(self.width, self.height, &self.rgba)
    }

    /// Write the frame as a PNG to `path`.
    ///
    /// # Errors
    ///
    /// If encoding fails or the file cannot be written.
    pub fn write_png(&self, path: &Path) -> io::Result<()> {
        std::fs::write(path, self.to_png()?)
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;

    fn frame() -> Frame {
        Frame::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8])
    }

    #[test]
    fn a_pixel_is_read_by_its_place() {
        assert_eq!(frame().pixel(1, 0), Some([5, 6, 7, 8]));
        assert_eq!((frame().width(), frame().height()), (2, 1));
    }

    #[test]
    fn a_pixel_outside_is_none() {
        assert_eq!(frame().pixel(2, 0), None);
        assert_eq!(frame().pixel(0, 1), None);
    }

    #[test]
    fn a_frame_encodes_to_a_png() {
        let png = frame().to_png().expect("encodes");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
