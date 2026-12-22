#!/usr/bin/env bash
# Run Defiant's checks.
#   scripts/check.sh           full check (requires GPU, docs, machete, deny)
#   scripts/check.sh --commit  fast check run by the pre-commit hook
set -euo pipefail
cd "$(dirname "$0")/.."

mode="full"
if [ $# -gt 0 ]; then
    case "$1" in
        --commit) mode="commit" ;;
        *) echo "usage: $0 [--commit]" >&2; exit 2 ;;
    esac
fi

echo "==> rustfmt"
cargo fmt --all --check

echo "==> clippy (native)"
cargo clippy --workspace --all-targets --locked -- -D warnings

echo "==> clippy (wasm32)"
cargo clippy --workspace --lib --bins --locked --target wasm32-unknown-unknown -- -D warnings

echo "==> layer check"
python3 scripts/layers.py
python3 -m unittest discover -s scripts --quiet

if [ "$mode" = "commit" ]; then
    echo "==> tests (native)"
    cargo test --workspace --locked --quiet
    echo "check (--commit): ok"
    exit 0
fi

echo "==> tests (native, DEFIANT_REQUIRE_GPU=1)"
DEFIANT_REQUIRE_GPU=1 cargo test --workspace --locked --quiet

echo "==> docs"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

if command -v cargo-machete >/dev/null 2>&1; then
    echo "==> cargo machete"
    cargo machete
else
    echo "==> cargo machete (skipped: not installed)"
fi

if command -v cargo-deny >/dev/null 2>&1; then
    echo "==> cargo deny"
    cargo deny --locked check
else
    echo "==> cargo deny (skipped: not installed)"
fi

echo "check (full): ok"
