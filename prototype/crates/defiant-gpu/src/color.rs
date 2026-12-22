//! `Color` as `wgpu` wants it.

use defiant_math::Color;

/// A Defiant color as a `wgpu` clear color.
pub(crate) fn wgpu_color(color: Color) -> wgpu::Color {
    wgpu::Color {
        r: f64::from(color.r),
        g: f64::from(color.g),
        b: f64::from(color.b),
        a: f64::from(color.a),
    }
}

#[cfg(test)]
mod tests {
    use defiant_math::Color;

    use super::wgpu_color;

    #[test]
    fn channels_keep_their_order_and_value() {
        let c = wgpu_color(Color::new(0.25, 0.5, 0.75, 1.0));
        assert_eq!((c.r, c.g, c.b, c.a), (0.25, 0.5, 0.75, 1.0));
    }

    #[test]
    fn hex_channels_are_the_byte_over_255() {
        let c = wgpu_color(Color::hex(0x33_66_99));
        assert!((c.r - 51.0 / 255.0).abs() < 1e-7);
        assert!((c.b - 153.0 / 255.0).abs() < 1e-7);
    }
}
