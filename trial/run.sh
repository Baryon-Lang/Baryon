#!/bin/sh
# Builds Baryon and tries its windows: first one that prints what happens in it, then the photo
# editor. Everything printed is also kept in trial/log.txt.
cd "$(dirname "$0")/.." || exit 1
if ! command -v clang >/dev/null; then
    echo "clang is missing. On a Mac, run: xcode-select --install"
    exit 1
fi
if ! command -v cargo >/dev/null; then
    echo "Rust is missing. Install it from https://rustup.rs, open a new terminal, and run this again."
    exit 1
fi
cargo build --release --package driver --package runtime || exit 1
{
    uname -a
    sw_vers 2>/dev/null
    clang --version | head -1
    echo "== The first window. Type, click, scroll and resize, then close it."
    ./target/release/baryon run trial/events
    echo "exit $?"
    echo "== The photo editor. Move the sliders, paint, save, then close it."
    ./target/release/baryon run trial/editor
    echo "exit $?"
} 2>&1 | tee trial/log.txt
echo "The log is in $(pwd)/trial/log.txt"
