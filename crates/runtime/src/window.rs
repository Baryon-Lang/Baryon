//! Windows on the screen, and what a person does with the mouse and the keyboard (roadmap 4.6.6,
//! decision 0089).
//!
//! A [`Window`] shows pixels and gives [`Event`]s. Nothing in it knows about buttons, text or
//! drawing: those are Baryon code in `crates/driver/library/`, which only ever sees the numbers
//! in this file. A system's own types stay inside the module that calls it, so a system can be
//! added or replaced without touching anything else:
//!
//! - `x11` is Linux: Xlib, which a Wayland desktop also accepts through its `XWayland`;
//! - `appkit` is macOS;
//! - `none` is any other system, where opening a window says that it cannot.
//!
//! `open` keeps the open windows, each under the number that compiled code knows it by.
//!
//! Nothing is linked. The system's library is opened with the first window, so a program that
//! opens none starts on a machine with no screen.

#![cfg_attr(
    not(any(target_os = "linux", target_os = "macos")),
    allow(dead_code, reason = "a system without windows uses only the fault")
)]

#[cfg(target_os = "macos")]
mod appkit;
mod dropped;
mod keys;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod none;
pub(crate) mod open;
mod picture;
#[cfg(target_os = "linux")]
mod x11;

#[cfg(target_os = "macos")]
pub(crate) use appkit::Window;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) use none::Window;
pub(crate) use picture::Picture;
#[cfg(target_os = "linux")]
pub(crate) use x11::Window;

/// Why a window could not be opened. `window.byn` says each in words, by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
#[allow(dead_code, reason = "each system has faults of its own")]
pub(crate) enum Fault {
    /// The machine has no library for windows, or one without a function every version has.
    NoLibrary = -1,
    /// There is no screen to open one on, or it refused the program.
    NoScreen = -2,
    /// The screen does not store a pixel as 8 bits each of red, green and blue.
    NotSupported = -3,
    /// Baryon has no windows for this system yet.
    NotBuilt = -4,
    /// A Mac opens windows only on the thread the program started on.
    WrongThread = -5,
}

/// What may be copied or pasted, by the numbers that `window.byn` gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Content {
    /// Text, in UTF-8.
    Text,
    /// A picture, as the bytes of a PNG file.
    Png,
    /// The files that a person dropped on the window, which are never on the clipboard: the list
    /// that [`dropped`] keeps.
    Files,
}

/// Why nothing could be pasted. `window.byn` says each in words, by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub(crate) enum NoPaste {
    /// The clipboard is empty, or holds something of another kind.
    Nothing = -1,
    /// There is more than [`MOST_BYTES`].
    TooLarge = -2,
    /// The program that has it did not give it in time.
    #[allow(dead_code, reason = "a Mac does not say so")]
    Late = -3,
}

/// The most bytes that are pasted, so that another program cannot fill the memory: 256 MB.
pub(crate) const MOST_BYTES: usize = 256_000_000;

/// What happened. The numbers are the positions of the members of `EventKind` in
/// `crates/driver/library/window.byn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum EventKind {
    /// Nothing, for as long as the caller agreed to wait.
    Nothing = 0,
    /// The person asked to close the window. It stays open until the program closes it.
    Close = 1,
    /// The window has a new size: `across` by `down` pixels.
    Resize = 2,
    /// The mouse moved.
    Move = 3,
    /// The mouse left the window.
    Leave = 4,
    /// A mouse button went down: `detail` is 1 for the left, 2 the middle, 3 the right, 8 back
    /// and 9 forward.
    Press = 5,
    /// A mouse button came up.
    Release = 6,
    /// The wheel or touch pad scrolled by `across` and `down` steps, `down` positive towards the
    /// end of a page.
    Scroll = 7,
    /// A key went down, or repeats while held: `detail` is its code (the `keys` module).
    KeyPress = 8,
    /// A key came up.
    KeyRelease = 9,
    /// A character was typed: `detail` is its Unicode code point. It follows the press of the
    /// key that finished it, and input methods and dead keys have been applied.
    Text = 10,
    /// The window started to receive the keyboard.
    Focus = 11,
    /// The window stopped receiving the keyboard, so keys that are down will not be seen to come
    /// up.
    Blur = 12,
    /// Files were dropped at `x` and `y`. Pasting [`Content::Files`] gives them, once.
    Drop = 13,
}

/// The bit of [`Event::modifiers`] for a Shift key.
pub(crate) const SHIFT: u8 = 1;
/// The bit of [`Event::modifiers`] for a Control key.
pub(crate) const CONTROL: u8 = 2;
/// The bit of [`Event::modifiers`] for an Alt key, or Option on a Mac.
pub(crate) const ALT: u8 = 4;
/// The bit of [`Event::modifiers`] for the Command key of a Mac, or the Windows key elsewhere.
pub(crate) const COMMAND: u8 = 8;

/// One thing that happened in a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Event {
    /// What happened.
    pub(crate) kind: EventKind,
    /// Where the mouse was, in pixels from the window's left edge.
    pub(crate) x: f64,
    /// Where the mouse was, in pixels from the window's top edge.
    pub(crate) y: f64,
    /// A width or a horizontal scroll; 0 for other kinds.
    pub(crate) across: f64,
    /// A height or a vertical scroll; 0 for other kinds.
    pub(crate) down: f64,
    /// A button, a key's code or a character; 0 for other kinds.
    pub(crate) detail: u32,
    /// The modifier keys that were down, as a sum of [`SHIFT`], [`CONTROL`], [`ALT`] and
    /// [`COMMAND`].
    pub(crate) modifiers: u8,
    /// When it happened, in seconds from a moment that the system chose; 0 for what no mouse,
    /// pen or key did.
    pub(crate) time: f64,
    /// How the pen was held that did this, or `None` for a mouse.
    pub(crate) pen: Option<Pen>,
}

/// How a person holds the pen of a drawing tablet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pen {
    /// How hard it is pressed, from 0 to 1.
    pub(crate) pressure: f64,
    /// How far it leans, in degrees from upright, 0 to 90.
    pub(crate) tilt: f64,
}

impl Pen {
    /// A pen pressed with `pressure`, brought into 0 to 1, that leans `right` degrees to the right
    /// and `down` degrees towards the person. What is no number counts as 0.
    pub(crate) fn new(pressure: f64, right: f64, down: f64) -> Self {
        let slope = |lean: f64| lean.clamp(-89.0, 89.0).to_radians().tan();
        let tilt = slope(right).hypot(slope(down)).atan().to_degrees();
        let known = |value: f64| if value.is_nan() { 0.0 } else { value };
        Self {
            pressure: known(pressure).clamp(0.0, 1.0),
            tilt: known(tilt),
        }
    }
}

impl Event {
    /// An event of `kind` with every number 0.
    pub(crate) const fn new(kind: EventKind) -> Self {
        Self {
            kind,
            x: 0.0,
            y: 0.0,
            across: 0.0,
            down: 0.0,
            detail: 0,
            modifiers: 0,
            time: 0.0,
            pen: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pen that leans one way leans as far as that says, one that leans two ways further, and
    /// no tablet can give a program a number outside of what it expects.
    #[test]
    fn a_pen_leans_from_upright() {
        let near = |pen: Pen, pressure: f64, tilt: f64| {
            assert!((pen.pressure - pressure).abs() < 1e-12, "{pen:?}");
            assert!((pen.tilt - tilt).abs() < 1e-9, "{pen:?}");
        };
        near(Pen::new(0.25, 0.0, 0.0), 0.25, 0.0);
        near(Pen::new(0.5, -30.0, 0.0), 0.5, 30.0);
        near(Pen::new(0.5, 0.0, 60.0), 0.5, 60.0);
        near(
            Pen::new(1.0, 45.0, 45.0),
            1.0,
            2f64.sqrt().atan().to_degrees(),
        );
        near(Pen::new(7.0, 1e300, 0.0), 1.0, 89.0);
        near(Pen::new(-1.0, 0.0, 0.0), 0.0, 0.0);
        near(Pen::new(f64::NAN, f64::NAN, 5.0), 0.0, 0.0);
    }
}
