//! Windows on a real Mac (roadmap 4.6.6.2): opens some, reads back what the screen shows, and
//! clicks and types in them.
//!
//! A Mac allows windows only on the thread a program starts on, and the usual test harness runs
//! tests on others, so this file is a program of its own (`harness = false`). It would take the
//! mouse and the keyboard from a person at work, so it runs only where `CI` is set, as GitHub does,
//! or with `BARYON_REQUIRE_SCREEN=1`. Every step prints what it found and the end lists each one
//! that was wrong, because a run on a Mac is slow to get.
//!
//! Elsewhere it does nothing: Linux has its own tests in `crates/driver/tests/build/window.rs`.

#[cfg(target_os = "macos")]
#[path = "mac_window/system.rs"]
mod system;

#[cfg(target_os = "macos")]
#[path = "mac_window/steps.rs"]
mod steps;

/// Runs the steps on a Mac that no one is working at.
fn main() {
    #[cfg(target_os = "macos")]
    if std::env::var_os("CI").is_some() || std::env::var_os("BARYON_REQUIRE_SCREEN").is_some() {
        steps::run();
    }
}
