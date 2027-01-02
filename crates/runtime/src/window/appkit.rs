//! Windows on a Mac, through `AppKit` (decision 0089).
//!
//! `crates/runtime/tests/mac_window.rs` tests it on the screen of GitHub's Macs, where a unit is
//! one pixel. A screen of scale 2 and a touch pad have not been tried.
//!
//! `AppKit` measures in units of a design, from the bottom left; Baryon in pixels, from the top
//! left. This file converts between them, so on a screen of scale 2 a window of 400 pixels is 200
//! units wide. A Mac allows windows only on the thread the program started on.
//!
//! Text typed with dead keys or an input method, as for Japanese, does not arrive yet: that needs
//! a view of Baryon's own that takes part in it.

#![allow(unsafe_code, reason = "calls AppKit")]

mod clipboard;
mod dragging;
mod events;
mod keys;
mod library;

use super::dropped::Dropped;
use super::picture::Canvas;
use super::{Event, EventKind, Fault, Picture};
use library::{Calls, Handle, Point, Rectangle, Selector, send};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{CStr, c_int};
use std::ptr::null_mut;
use std::time::{Duration, Instant};

unsafe extern "C" {
    /// `pthread_main_np(3)`: 1 on the thread the program started on.
    fn pthread_main_np() -> c_int;
}

thread_local! {
    /// Events that one window read from the system but that are for another of the program's: the
    /// window, the event's type and the event. Only the main thread has any.
    static KEPT: RefCell<Vec<(Handle, usize, Handle)>> = const { RefCell::new(Vec::new()) };
}

/// Whether this is the thread the program started on, the only one a Mac allows windows on.
pub(crate) fn may_use_windows() -> bool {
    // SAFETY: the function takes nothing and only reads which thread this is.
    unsafe { pthread_main_np() == 1 }
}

/// The class that hears the close button and what is dropped.
const LISTENER: &CStr = c"BaryonWindowListener";

/// The type of the event that says the close button was used: `NSEventTypeApplicationDefined`.
const CLOSING: usize = 15;

/// An open window.
pub(crate) struct Window {
    /// The system's functions.
    calls: Calls,
    /// The program, as `AppKit` sees it.
    application: Handle,
    /// The window.
    handle: Handle,
    /// What hears its close button.
    listener: Handle,
    /// How a colour is meant: sRGB, as pictures on the web are.
    colours: Handle,
    /// What the window shows.
    canvas: Canvas,
    /// Where the mouse was, in pixels.
    mouse: (f64, f64),
    /// Whether the mouse was inside.
    inside: bool,
    /// Whether the window had the keyboard.
    focused: bool,
    /// Events read and not given yet.
    waiting: VecDeque<Event>,
    /// The files that were dropped on it.
    dropped: Dropped,
}

/// Posts an event of the type [`CLOSING`] for the window with the system's `number`. One for no
/// window, 0, says nothing and only ends a wait.
fn post_closing(calls: &Calls, number: isize) {
    let event = send!(
        calls, calls.class(c"NSEvent"),
        c"otherEventWithType:location:modifierFlags:timestamp:\
          windowNumber:context:subtype:data1:data2:",
        CLOSING => usize, Point::default() => Point, 0 => usize, 0.0 => f64, number => isize,
        null_mut() => Handle, 0 => i16, 0 => isize, 0 => isize; Handle
    );
    let application = send!(calls, calls.class(c"NSApplication"), c"sharedApplication"; Handle);
    send!(calls, application, c"postEvent:atStart:", event => Handle, false => bool; ());
}

/// Hears the close button of `window`: posts an event that [`Window::read`] takes for one, and
/// answers that the window stays open, which the program decides.
unsafe extern "C" fn should_close(_listener: Handle, _name: Selector, window: Handle) -> bool {
    let Ok(calls) = Calls::open() else {
        return false;
    };
    let number = send!(&calls, window, c"windowNumber"; isize);
    post_closing(&calls, number);
    false
}

impl Window {
    /// Opens a window named `title` with `width` by `height` pixels inside it.
    ///
    /// # Errors
    ///
    /// A [`Fault`] when no one is logged in to a screen, the system makes no window, or this is
    /// not the main thread.
    pub(crate) fn open(title: &str, width: u32, height: u32) -> Result<Self, Fault> {
        if !may_use_windows() {
            return Err(Fault::WrongThread);
        }
        let calls = Calls::open()?;
        let pool = &calls;
        let made = pool.pooled(|| {
            let application =
                send!(&calls, calls.class(c"NSApplication"), c"sharedApplication"; Handle);
            // 0 is a program with a place in the Dock and a menu bar.
            send!(&calls, application, c"setActivationPolicy:", 0 => isize; bool);
            send!(&calls, application, c"finishLaunching"; ());
            let screen = send!(&calls, calls.class(c"NSScreen"), c"mainScreen"; Handle);
            let scale = send!(&calls, screen, c"backingScaleFactor"; f64).max(1.0);
            let inside = Rectangle {
                origin: Point::default(),
                width: f64::from(width) / scale,
                height: f64::from(height) / scale,
            };
            let new = send!(&calls, calls.class(c"NSWindow"), c"alloc"; Handle);
            // 15 is a title, and buttons to close, put away and resize; 2 is drawn off screen.
            let handle = send!(
                &calls, new, c"initWithContentRect:styleMask:backing:defer:",
                inside => Rectangle, 15 => usize, 2 => usize, false => bool; Handle
            );
            if handle.is_null() {
                return None;
            }
            send!(&calls, handle, c"setReleasedWhenClosed:", false => bool; ());
            send!(&calls, handle, c"setAcceptsMouseMovedEvents:", true => bool; ());
            let listener = listener(&calls);
            send!(&calls, handle, c"setDelegate:", listener => Handle; ());
            dragging::take_drops(&calls, handle);
            let view = send!(&calls, handle, c"contentView"; Handle);
            send!(&calls, view, c"setWantsLayer:", true => bool; ());
            let layer = send!(&calls, view, c"layer"; Handle);
            send!(&calls, layer, c"setContentsGravity:", calls.text("topLeft") => Handle; ());
            let space = send!(&calls, calls.class(c"NSColorSpace"), c"sRGBColorSpace"; Handle);
            // The colour space object lives as long as the program.
            let colours = send!(&calls, space, c"CGColorSpace"; Handle);
            Some((application, handle, listener, colours))
        });
        let (application, handle, listener, colours) = made.ok_or(Fault::NoScreen)?;
        let mut window = Self {
            calls,
            application,
            handle,
            listener,
            colours,
            canvas: Canvas::new(width as usize, height as usize),
            mouse: (0.0, 0.0),
            inside: false,
            focused: false,
            waiting: VecDeque::new(),
            dropped: Dropped::default(),
        };
        window.set_title(title);
        window.present();
        let (calls, none) = (&window.calls, null_mut());
        calls.pooled(|| {
            send!(calls, handle, c"center"; ());
            send!(calls, handle, c"makeKeyAndOrderFront:", none => Handle; ());
            send!(calls, application, c"activateIgnoringOtherApps:", true => bool; ());
        });
        Ok(window)
    }

    /// Names the window `title`.
    pub(crate) fn set_title(&mut self, title: &str) {
        let calls = &self.calls;
        calls.pooled(|| {
            send!(calls, self.handle, c"setTitle:", calls.text(title) => Handle; ());
        });
    }

    /// How many pixels a unit of a design takes: 2 on most Macs.
    pub(crate) fn scale(&self) -> f64 {
        send!(&self.calls, self.handle, c"backingScaleFactor"; f64).max(1.0)
    }

    /// Draws `picture` with its top-left pixel at (`left`, `top`). What lies outside the window
    /// is left out.
    pub(crate) fn show(&mut self, picture: &Picture<'_>, left: i64, top: i64) {
        if self.canvas.draw(picture, left, top).is_some() {
            self.present();
        }
    }

    /// Gives the canvas to the system, which copies it and draws it at its next frame. Without
    /// memory for the copy, the window goes on showing what it did.
    fn present(&self) {
        let (width, height) = (self.canvas.width, self.canvas.height);
        let (calls, graphics) = (&self.calls, &self.calls.graphics);
        let length = isize::try_from(self.canvas.pixels.len() * 4).unwrap_or(0);
        if length == 0 {
            return;
        }
        let bytes = self.canvas.pixels.as_ptr().cast();
        // SAFETY: the pixels are `length` bytes, which the call copies.
        let data = unsafe { (graphics.data)(null_mut(), bytes, length) };
        if data.is_null() {
            return;
        }
        // SAFETY: the bytes were just made, and the provider keeps them for itself.
        let provider = unsafe { (graphics.provider)(data) };
        // SAFETY: the bytes were made above, and a provider that needs them has kept them.
        unsafe { (graphics.release)(data) };
        if provider.is_null() {
            return;
        }
        // Four bytes a pixel, the lowest first, whose highest byte holds nothing.
        let layout = 2 << 12 | 6;
        // SAFETY: the provider holds `height` rows of `width` pixels of four bytes, and the image
        // keeps it and the colours for itself.
        let image = unsafe {
            (graphics.image)(
                width,
                height,
                8,
                32,
                width * 4,
                self.colours,
                layout,
                provider,
                std::ptr::null(),
                false,
                0,
            )
        };
        // SAFETY: the provider was made above, and an image that needs it has kept it.
        unsafe { (graphics.release)(provider) };
        if image.is_null() {
            return;
        }
        calls.pooled(|| {
            let view = send!(calls, self.handle, c"contentView"; Handle);
            let layer = send!(calls, view, c"layer"; Handle);
            send!(calls, layer, c"setContentsScale:", self.scale() => f64; ());
            send!(calls, layer, c"setContents:", image => Handle; ());
            send!(calls, calls.class(c"CATransaction"), c"flush"; ());
        });
        // SAFETY: the image was made above, and the layer has kept it.
        unsafe { (graphics.release)(image) };
    }

    /// The next event, waiting at most `seconds` for one: not at all for 0, and without end for
    /// infinity. The thread sleeps while it waits.
    pub(crate) fn next(&mut self, seconds: f64) -> Event {
        // A wait too long for a clock is one without end.
        let end = Duration::try_from_secs_f64(seconds.max(0.0))
            .ok()
            .and_then(|wait| Instant::now().checked_add(wait));
        loop {
            self.take_kept();
            while self.read(Some(Duration::ZERO)) {}
            if let Some(event) = self.waiting.pop_front() {
                return event;
            }
            let left = end.map(|end| end.saturating_duration_since(Instant::now()));
            if left == Some(Duration::ZERO) {
                return Event::new(EventKind::Nothing);
            }
            self.read(left);
        }
    }

    /// Takes the next event of the system, waiting at most `time` for one, `None` without end,
    /// and adds what it means to the events waiting. Gives whether there was one.
    fn read(&mut self, time: Option<Duration>) -> bool {
        // SAFETY: the pool is ended below, before the function returns.
        let pool = unsafe { (self.calls.runtime.push)() };
        let calls = &self.calls;
        let dates = calls.class(c"NSDate");
        let until = if let Some(time) = time {
            let seconds = time.as_secs_f64();
            send!(calls, dates, c"dateWithTimeIntervalSinceNow:", seconds => f64; Handle)
        } else {
            send!(calls, dates, c"distantFuture"; Handle)
        };
        let event = send!(
            calls, self.application, c"nextEventMatchingMask:untilDate:inMode:dequeue:",
            usize::MAX => usize, until => Handle, calls.mode => Handle, true => bool; Handle
        );
        if !event.is_null() {
            let kind = send!(calls, event, c"type"; usize);
            let window = send!(calls, event, c"window"; Handle);
            // `AppKit` would beep at a key that no view of its own takes.
            if !(10..=12).contains(&kind) {
                // A resize or a drag of the title runs inside this call until it ends.
                send!(calls, self.application, c"sendEvent:", event => Handle; ());
            }
            if window == self.handle {
                self.add(kind, event);
            } else if self.is_ours(window) {
                let event = send!(calls, event, c"retain"; Handle);
                KEPT.with_borrow_mut(|kept| kept.push((window, kind, event)));
            }
        }
        self.compare();
        self.add_drops();
        // SAFETY: the pool is the last one started, and nothing it frees is kept.
        unsafe { (self.calls.runtime.pop)(pool) };
        !event.is_null()
    }

    /// Whether `window` is one that Baryon opened and not a menu or a panel of the system's.
    fn is_ours(&self, window: Handle) -> bool {
        let calls = &self.calls;
        let listener = send!(calls, window, c"delegate"; Handle);
        !listener.is_null() && send!(calls, listener, c"class"; Handle) == calls.class(LISTENER)
    }

    /// Takes the events that other windows read for this one, in order, out of [`KEPT`].
    fn taken(&self) -> Vec<(usize, Handle)> {
        KEPT.with_borrow_mut(|kept| {
            let mine = kept.extract_if(.., |(window, ..)| *window == self.handle);
            mine.map(|(_, kind, event)| (kind, event)).collect()
        })
    }

    /// Adds what the events that other windows read for this one mean.
    fn take_kept(&mut self) {
        for (kind, event) in self.taken() {
            // SAFETY: the pool is ended below, once the event has been read.
            let pool = unsafe { (self.calls.runtime.push)() };
            self.add(kind, event);
            send!(&self.calls, event, c"release"; ());
            // SAFETY: the pool is the last one started, and nothing it frees is kept.
            unsafe { (self.calls.runtime.pop)(pool) };
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let (calls, none) = (&self.calls, null_mut());
        for (_, event) in self.taken() {
            send!(calls, event, c"release"; ());
        }
        calls.pooled(|| {
            send!(calls, self.handle, c"setDelegate:", none => Handle; ());
            send!(calls, self.handle, c"close"; ());
            send!(calls, self.handle, c"release"; ());
            send!(calls, self.listener, c"release"; ());
        });
    }
}

/// A new object that hears the close button and what is dropped on the window. Its
/// class is made with the first window and stays.
fn listener(calls: &Calls) -> Handle {
    let mut class = calls.class(LISTENER);
    if class.is_null() {
        let base = calls.class(c"NSObject");
        // SAFETY: the base class exists, and the name ends in a zero byte and is new.
        class = unsafe { (calls.runtime.new_class)(base, LISTENER.as_ptr(), 0) };
        let name = calls.selector(c"windowShouldClose:");
        let hear: unsafe extern "C" fn(Handle, Selector, Handle) -> bool = should_close;
        // SAFETY: the class is not ready yet, and the text describes the function's type: a
        // `bool` from an object, a method's name and an object.
        unsafe { (calls.runtime.add_method)(class, name, hear as *const _, c"B@:@".as_ptr()) };
        dragging::add_methods(calls, class);
        // SAFETY: the class was started above and is made ready once.
        unsafe { (calls.runtime.register)(class) };
    }
    send!(calls, class, c"new"; Handle)
}

/// A count of pixels as a number to compute with.
fn pixels(count: usize) -> f64 {
    u32::try_from(count).unwrap_or(u32::MAX).into()
}

/// The whole number of pixels nearest to `length`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a window's side is far below 2^32, and `as` keeps any other value in range"
)]
fn count(length: f64) -> usize {
    length.round() as u32 as usize
}
