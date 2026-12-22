//! Pixel tests: a headless core clears its target, and the pixels come back.

#[cfg(test)]
mod clear {
    use defiant_gpu::RenderCore;
    use defiant_math::{Color, PixelSize};

    const SIZE: PixelSize = PixelSize::new(64, 48);
    const BLUE: [u8; 4] = [0x33, 0x66, 0x99, 0xFF];

    fn open() -> Option<RenderCore> {
        defiant_testgpu::or_skip(defiant_testgpu::block_on(RenderCore::headless(SIZE)))
    }

    fn draw(core: &mut RenderCore) {
        let pass = core
            .begin_pass()
            .expect("a headless core always has a frame");
        core.end_pass(pass).expect("end_pass does not fail in S1");
    }

    #[test]
    fn a_cleared_frame_is_the_clear_color_everywhere() {
        let Some(mut core) = open() else { return };
        core.set_clear_color(Color::hex(0x33_66_99));
        draw(&mut core);
        let frame = core.capture().expect("pixels come back");
        assert_eq!((frame.width(), frame.height()), (64, 48));
        for (x, y) in [(0, 0), (63, 0), (0, 47), (63, 47), (32, 24)] {
            assert_eq!(frame.pixel(x, y), Some(BLUE), "at ({x}, {y})");
        }
        for y in 0..48 {
            for x in 0..64 {
                assert_eq!(frame.pixel(x, y), Some(BLUE), "at ({x}, {y})");
            }
        }
    }

    #[test]
    fn a_new_core_clears_to_black() {
        let Some(mut core) = open() else { return };
        draw(&mut core);
        let frame = core.capture().expect("pixels come back");
        assert_eq!(frame.pixel(10, 10), Some([0, 0, 0, 0xFF]));
    }

    #[test]
    fn the_last_pass_is_what_capture_reads() {
        let Some(mut core) = open() else { return };
        core.set_clear_color(Color::hex(0xFF_00_00));
        draw(&mut core);
        core.set_clear_color(Color::hex(0x00_00_FF));
        draw(&mut core);
        let frame = core.capture().expect("pixels come back");
        assert_eq!(frame.pixel(5, 5), Some([0, 0, 0xFF, 0xFF]));
    }

    #[test]
    fn a_headless_core_larger_than_the_gpu_allows_is_refused() {
        let result = defiant_testgpu::block_on(RenderCore::headless(PixelSize::new(100_000, 8)));
        match result {
            Err(defiant_gpu::GpuError::TargetTooLarge { width, .. }) => {
                assert_eq!(width, 100_000);
            }
            Err(other) => {
                // No GPU at all: skip the same way.
                assert!(
                    defiant_testgpu::or_skip::<(), _>(Err(other)).is_none(),
                    "unexpected error"
                );
            }
            Ok(_) => panic!("a 100000-pixel-wide core was accepted"),
        }
    }

    #[test]
    fn the_cleared_frame_writes_a_png() {
        let Some(mut core) = open() else { return };
        core.set_clear_color(Color::hex(0x33_66_99));
        draw(&mut core);
        let png = core
            .capture()
            .expect("pixels come back")
            .to_png()
            .expect("encodes");
        assert!(png.starts_with(b"\x89PNG"));
    }
}
