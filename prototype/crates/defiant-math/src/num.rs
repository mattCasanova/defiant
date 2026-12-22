//! Conversions between number types, named so no bare `as` is needed.

/// A `u32` as a `usize`. Lossless: `usize` is at least 32 bits on every target
/// Defiant builds for (32 on `wasm32`).
#[must_use]
pub const fn usize_from_u32(value: u32) -> usize {
    const { assert!(usize::BITS >= u32::BITS) };
    // Widening or same width; the assert above holds it.
    #[expect(
        clippy::as_conversions,
        reason = "the one place a widening integer cast lives; the assert proves it loses nothing"
    )]
    {
        value as usize
    }
}

/// A byte as an `f32` from 0 to 1, as a color channel.
#[must_use]
pub fn f32_from_u8(value: u8) -> f32 {
    f32::from(value) / 255.0
}

#[cfg(test)]
mod tests {
    use super::{f32_from_u8, usize_from_u32};

    #[test]
    fn every_u32_fits_a_usize() {
        assert_eq!(usize_from_u32(0), 0);
        assert_eq!(usize_from_u32(u32::MAX), usize::try_from(u32::MAX).unwrap());
    }

    #[test]
    fn every_byte_is_an_exact_f32() {
        assert!((f32_from_u8(0) - 0.0).abs() < f32::EPSILON);
        assert!((f32_from_u8(255) - 1.0).abs() < f32::EPSILON);
        assert!((f32_from_u8(51) - 0.2).abs() < 1e-6);
    }
}
