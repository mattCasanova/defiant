//! Draw one cleared frame headless and write it to a PNG:
//! `cargo run -p defiant-gpu --example snapshot -- out.png`

#![expect(
    clippy::print_stdout,
    reason = "a command-line example reports its result on stdout"
)]

use std::process::ExitCode;

use defiant_gpu::RenderCore;
use defiant_math::{Color, PixelSize};

/// The clear color, the same as the demo page and the pixel test.
const BACKGROUND: u32 = 0x33_66_99;

#[expect(
    clippy::print_stderr,
    reason = "a command-line example reports its failure on stderr"
)]
fn main() -> ExitCode {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "defiant-clear.png".to_owned());
    match run(&path) {
        Ok(()) => {
            println!("wrote {path}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("snapshot failed: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(path: &str) -> Result<(), String> {
    let mut core = defiant_testgpu::block_on(RenderCore::headless(PixelSize::new(64, 48)))
        .map_err(|e| defiant_log::chain(&e))?;
    core.set_clear_color(Color::hex(BACKGROUND));
    let pass = core.begin_pass().map_err(|e| defiant_log::chain(&e))?;
    core.end_pass(pass).map_err(|e| defiant_log::chain(&e))?;
    let frame = core.capture().map_err(|e| defiant_log::chain(&e))?;
    let corner = frame.pixel(0, 0);
    frame
        .write_png(std::path::Path::new(path))
        .map_err(|e| e.to_string())?;
    println!("top-left pixel: {corner:?}");
    Ok(())
}
