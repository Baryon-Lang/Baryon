//! The open windows, each under the number that compiled code knows it by.
//!
//! The number is looked up on every call and is never a window's address, because nothing stops
//! a program from making a `Window` value of its own with any number in it, or from keeping the
//! number of a window that has closed. Such a number finds no window here, and the call does
//! nothing. Numbers count up and are never used again.
//!
//! This table and the lock of each window in it are the only state of windows that threads share
//! (decision 0021). A thread that waits for an event holds the lock of that window alone.

#![allow(unsafe_code, reason = "moves windows between threads under a lock")]

use super::{Content, Fault, MOST_BYTES, NoPaste, Window};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Every open window of the program.
static WINDOWS: Mutex<Windows> = Mutex::new(Windows {
    last: 0,
    open: BTreeMap::new(),
});

/// The windows and the number given last.
struct Windows {
    /// The number of the newest window; the first is 1.
    last: i64,
    /// Each open window by its number.
    open: BTreeMap<i64, Arc<Mutex<Held>>>,
}

/// A window that one thread at a time uses, through the lock around it.
struct Held {
    /// The window.
    window: Window,
    /// What was pasted last, until [`take`] hands it over.
    pasted: Vec<u8>,
}

// SAFETY: a window holds the only copies of the addresses in it, and a system's functions take
// them from any thread as long as two do not use a window at once, which the lock around every
// `Held` rules out. Xlib allows it once `XInitThreads` has been called, which opening does.
unsafe impl Send for Held {}

/// What `lock` guards. A thread that panicked with it has ended the program already.
fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Opens a window as [`Window::open`] does and gives its number, 1 or more.
///
/// # Errors
///
/// The [`Fault`] of [`Window::open`].
pub(crate) fn open(title: &str, width: u32, height: u32) -> Result<i64, Fault> {
    let window = Window::open(title, width, height)?;
    let held = Held {
        window,
        pasted: Vec::new(),
    };
    let mut windows = locked(&WINDOWS);
    windows.last += 1;
    let number = windows.last;
    windows.open.insert(number, Arc::new(Mutex::new(held)));
    Ok(number)
}

/// Whether this thread may use a window: on a Mac only the one the program started on.
fn may_use() -> bool {
    #[cfg(target_os = "macos")]
    return super::appkit::may_use_windows();
    #[cfg(not(target_os = "macos"))]
    true
}

/// Closes the window `number`, if it is open.
pub(crate) fn close(number: i64) {
    if !may_use() {
        return;
    }
    // The table's lock is free again before the window closes.
    let window = locked(&WINDOWS).open.remove(&number);
    drop(window);
}

/// What `use_window` gives for the window `number`, or `None` when it is not open
/// or this thread may not use windows.
pub(crate) fn with<T>(number: i64, use_window: impl FnOnce(&mut Window) -> T) -> Option<T> {
    with_held(number, |held| use_window(&mut held.window))
}

/// [`with`] for a window and what was pasted in it.
fn with_held<T>(number: i64, use_held: impl FnOnce(&mut Held) -> T) -> Option<T> {
    if !may_use() {
        return None;
    }
    let window = locked(&WINDOWS).open.get(&number).map(Arc::clone)?;
    let mut held = locked(&window);
    Some(use_held(&mut held))
}

/// Pastes `content` in the window `number`, or takes the files of a drop on it, keeps it for
/// [`take`] and gives how many bytes it is.
///
/// # Errors
///
/// The [`NoPaste`] of [`Window::paste`], and [`NoPaste::Nothing`] for a window that is not open.
pub(crate) fn paste(number: i64, content: Content) -> Result<usize, NoPaste> {
    with_held(number, |held| held.pasted = Vec::new()).ok_or(NoPaste::Nothing)?;
    if content == Content::Files {
        return with_held(number, |held| {
            held.pasted = held.window.dropped().ok_or(NoPaste::Nothing)?;
            Ok(held.pasted.len())
        })
        .unwrap_or(Err(NoPaste::Nothing));
    }
    // A window of this program answers others only while it reads its events, which it does not do
    // now, so what it copied is taken from it. One that another thread waits on does answer.
    let windows: Vec<_> = locked(&WINDOWS).open.values().map(Arc::clone).collect();
    let own = windows
        .iter()
        .find_map(|window| window.try_lock().ok()?.window.copied(content));
    with_held(number, |held| {
        let bytes = match own {
            Some(Ok(bytes)) if bytes.len() > MOST_BYTES => Err(NoPaste::TooLarge),
            Some(own) => own,
            None => held.window.paste(content),
        }?;
        held.pasted = bytes;
        Ok(held.pasted.len())
    })
    .unwrap_or(Err(NoPaste::Nothing))
}

/// Hands over what [`paste`] kept for the window `number`, once.
pub(crate) fn take(number: i64) -> Vec<u8> {
    with_held(number, |held| std::mem::take(&mut held.pasted)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A number that no open window has finds nothing, and closing it does nothing.
    #[test]
    fn numbers_without_a_window_find_nothing() {
        for number in [i64::MIN, -1, 0, 4096, i64::MAX] {
            close(number);
            assert_eq!(with(number, |window| window.scale()), None);
            assert_eq!(paste(number, Content::Text), Err(NoPaste::Nothing));
            assert!(take(number).is_empty());
        }
    }

    /// A window is found until it closes, and its number is not used again.
    #[test]
    fn a_closed_window_is_not_found() {
        // `Err` on a machine with no screen, and on a Mac, where a test is not the main thread.
        if let Ok(number) = open("Test", 64, 48) {
            assert!(with(number, |window| window.scale()).is_some());
            close(number);
            assert_eq!(with(number, |window| window.scale()), None);
            close(number);
        }
    }
}
