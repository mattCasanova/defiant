# Defiant Prototype (S0 + S1: Skeleton & Clear Screen)

Throwaway prototype of **Defiant**, a Rust `wgpu` + WebAssembly 2D-in-3D GPU web app engine.
Built to prove the first flow end-to-end: workspace skeleton, layer/lint/dependency checks,
browser-free GPU crate with headless pixel read-back, and a WebGPU clear screen in the browser.
Assume this folder will be rewritten once the full structure settles.

Drop this directory into the `defiant` repo as `prototype/`.

## Crate layout

| Crate | Path | Role |
|---|---|---|
| `defiant-math` | `crates/defiant-math` | S1 sliver: `Color`, `PixelSize`, safe conversions (`num`). No internal deps. |
| `defiant-log` | `crates/defiant-log` | `log::Log` implementation, line format, level filter (caps `wgpu_core`/`wgpu_hal`/`naga` at `warn`), panic hook, `chain`. Writes to a `LogSink`; knows nothing about the browser. |
| `defiant-gpu` | `crates/defiant-gpu` | Only crate that names `wgpu`. `RenderCore` (`headless` natively, `for_canvas` on `wasm32`), `Pass`, `Frame`, PNG encoder, uncaptured GPU error handler. |
| `defiant-web` | `crates/defiant-web` | Browser host (`wasm32` only; natively compiles to `WebError` only). Finds `<canvas>`, installs `Console` sink for `defiant-log`, runs async WebGPU init via `spawn_local`. |
| `demo` | `demo/` | Minimal binary + `demo/index.html`. Clears `<canvas id="defiant">` to `#336699`. |
| `defiant-testgpu` | `crates/defiant-testgpu` | Dev-only: `or_skip` (`DEFIANT_REQUIRE_GPU=1` turns skips into failures) and `block_on` (only crate naming `pollster`). |
| `defiant-testlog` | `crates/defiant-testlog` | Dev-only: per-thread log capture (`logged`, `at`) for unit tests. |

## Prerequisites (macOS)

1. **Rustup & toolchain**: `rust-toolchain.toml` pins Rust `1.100.1` with `rustfmt`, `clippy`, and the `wasm32-unknown-unknown` target. `rustup` installs them automatically on first `cargo` run.
2. **Trunk**:
   ```bash
   cargo install trunk --locked
   ```
   (Or download a prebuilt binary from https://github.com/trunk-rs/trunk/releases.) On first build, `trunk` automatically downloads the matching `wasm-bindgen` CLI and `wasm-opt`.
3. **Python 3**: used by `scripts/layers.py` (standard library only).
4. **Optional full-gate tools** (skipped gracefully by `scripts/check.sh` if missing):
   ```bash
   cargo install cargo-machete cargo-deny --locked
   ```
5. **Browser with WebGPU**: Chrome 113+, Safari 26+, or Firefox with WebGPU enabled.

## Exact commands

Run all commands from this directory (`prototype/`):

```bash
# 1. Full check suite (rustfmt, native + wasm32 clippy, layer check,
#    native + GPU pixel tests with DEFIANT_REQUIRE_GPU=1, cargo doc,
#    cargo machete, cargo deny)
./scripts/check.sh

# Fast check (same as pre-commit hook)
./scripts/check.sh --commit

# 2. Run headless pixel tests alone (Metal on macOS; Vulkan/llvmpipe on Linux)
DEFIANT_REQUIRE_GPU=1 cargo test -p defiant-gpu

# 3. Generate the headless clear-screen PNG
cargo run -p defiant-gpu --example snapshot -- /tmp/defiant-clear.png

# 4. Serve the browser demo (opens at http://localhost:8080/)
trunk serve

# 5. Build release .wasm and print raw + gzipped size
./scripts/wasm-size.sh
```

## What you should see

- **`./scripts/check.sh`**: exits 0 with `check (full): ok` (51 Rust tests + 7 layer-check tests).
- **`/tmp/defiant-clear.png`**: a 64x48 solid `#336699` (steel blue, RGBA `[51, 102, 153, 255]`) PNG.
- **`trunk serve` -> `http://localhost:8080/`**:
  - The entire viewport fills with solid `#336699`, matching the PNG.
  - DevTools console shows:
    - `INFO defiant_log::start: demo 0.1.0 started`
    - `INFO defiant_gpu::render_core: GPU: <adapter name> (BrowserWebGpu)`
    - `DEBUG defiant_gpu::surface: surface formats offered: [...]; alpha modes: [...]`
    - `DEBUG defiant_gpu::surface: surface format chosen: ..., alpha Opaque`
    - `INFO defiant_web::start: cleared canvas "defiant" (960x600) to #336699`
  - Temporarily renaming `id="defiant"` in `demo/index.html` should log an error naming the missing canvas.

## Decisions made in this prototype

- **Canvas boundary (S0-S1 Q3)**: Instead of exposing `wgpu::web_sys::HtmlCanvasElement` in `defiant-gpu`'s public API, `defiant-gpu` exposes `CanvasTarget::from_canvas<C: IntoCanvas>` with a sealed `IntoCanvas` trait implemented for `web_sys::HtmlCanvasElement` and `web_sys::Element` (`wasm32` only). This keeps `web-sys` types out of `defiant-gpu`'s public API signatures, at the cost of a `wasm32`-only `web-sys` entry in `defiant-gpu/Cargo.toml` (explicitly permitted in `scripts/layers.py`).
- **Browser SIMD (D1)**: `.cargo/config.toml` enables `-C target-feature=+simd128` for `wasm32-unknown-unknown`. Verified present in the release `.wasm` `target_features` section. (Requires Chrome 91+, Firefox 89+, Safari 16.4+.)
- **Keeping `RenderCore` alive in S1**: `defiant-web::start` holds `RenderCore` in a pending `spawn_local` future (never a static) so dropping it after the one-shot clear cannot discard the canvas surface. S2's frame loop will own it properly.
- **`wgpu` version**: pinned to `29` (resolved `29.0.4`), matching the S0-S1 plan. `wgpu 31` exists; re-check when starting the real S0.
- **Power preference (Q5)**: `LowPower` (plan recommendation).

## What was skipped or left rough (prototype)

- **Headless browser pixel verification on Linux**: On the Linux build box (no hardware GPU), headless Chrome ran the `.wasm` and logged the WebGPU clear cleanly, but Chrome's software compositor failed to composite the WebGPU swapchain (`SharedImageBackingFactory` error), and headless Firefox also captured a blank frame. Visual browser verification needs a real browser on Matt's Mac (Metal/WebGPU).
- **Lints**: Covers Flux's core rustc/clippy groups (`pedantic`, `nursery`, `unsafe_code = "deny"`, `missing_docs`, no `unwrap`/`expect`/`panic`/`as`, `clippy.toml` limits and banned methods including `Instant::now`/`SystemTime::now`/`thread::sleep`/`thread::spawn` and `max-include-file-size = 65536`), but not every one of Flux's 76 individual restriction lints. `future_not_send` is allowed because GPU futures are intentionally `!Send` on `wasm32`.
- **`CLAUDE.md` and `wasm-size.md` profile matrix**: Not written for this throwaway prototype; only the default release profile (`opt-level = "z"`, LTO, `overflow-checks = true`, `wasm-opt -Oz`: 104.6 KB raw / 46.0 KB gzip) was measured.
- **`#[wasm_bindgen]` + `unsafe_code = "deny"` probe**: Not needed in S1 because `demo` is a binary whose `fn main()` runs automatically via `trunk`. Still needs a quick probe before S2 adds exported callbacks.
