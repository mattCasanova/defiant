//! Defiant's demo: the clear screen (S1). Runs in a browser through `trunk serve`.

#[cfg(target_arch = "wasm32")]
mod constants;

#[cfg(target_arch = "wasm32")]
fn main() {
    defiant_web::start(
        constants::LOG,
        constants::CANVAS_ID,
        defiant_math::Color::hex(constants::BACKGROUND),
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    #[expect(
        clippy::print_stderr,
        reason = "the demo explains on stderr that it runs in a browser"
    )]
    {
        eprintln!("the demo runs in a browser: cd demo && trunk serve");
    }
    std::process::ExitCode::FAILURE
}
