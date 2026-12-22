//! An sRGB color.

use crate::num::f32_from_u8;

/// A color: red, green, blue and alpha, each 0 to 1, in sRGB, not premultiplied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Red, 0 to 1.
    pub r: f32,
    /// Green, 0 to 1.
    pub g: f32,
    /// Blue, 0 to 1.
    pub b: f32,
    /// Alpha, 0 to 1.
    pub a: f32,
}

impl Color {
    /// White.
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    /// Black.
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    /// A color from its channels.
    #[must_use]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// An opaque color from `0xRRGGBB`, as in CSS hex colors.
    #[must_use]
    pub fn hex(rgb: u32) -> Self {
        let [_, r, g, b] = rgb.to_be_bytes();
        Self::new(f32_from_u8(r), f32_from_u8(g), f32_from_u8(b), 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn hex_reads_red_green_blue_in_that_order() {
        let c = Color::hex(0x33_66_99);
        assert!((c.r - 0.2).abs() < 1e-6, "{c:?}");
        assert!((c.g - 0.4).abs() < 1e-6, "{c:?}");
        assert!((c.b - 0.6).abs() < 1e-6, "{c:?}");
        assert!((c.a - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn hex_ignores_bits_above_the_three_channels() {
        assert_eq!(Color::hex(0xFF33_6699), Color::hex(0x33_6699));
    }
}
