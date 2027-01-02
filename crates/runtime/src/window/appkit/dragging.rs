//! Files that a person drags from another program and drops on the window (roadmap 4.6.6.4).
//!
//! `AppKit` tells them to the window's delegate, in the middle of a call that waits for events. So
//! the listener writes them down in [`DROPS`], where the window finds them after that call.

#![allow(unsafe_code, reason = "calls AppKit")]

use super::super::dropped::MOST_LIST;
use super::super::{Event, EventKind};
use super::library::{Calls, Handle, Point, Selector, send};
use super::{Window, pixels, post_closing};
use std::cell::RefCell;
use std::ffi::{CStr, c_char};
use std::ptr::null_mut;

/// The system's name for the address of a file.
const ADDRESS: &str = "public.file-url";

/// What the system is told that a drop does: `NSDragOperationCopy`.
const COPY: usize = 1;

/// Files that were dropped.
struct Drop {
    /// The window they were dropped on.
    window: Handle,
    /// Where, in units from its bottom left.
    place: Point,
    /// Their addresses, one a line.
    list: Vec<u8>,
}

thread_local! {
    /// The drops that no window has found yet. Only the main thread has any.
    static DROPS: RefCell<Vec<Drop>> = const { RefCell::new(Vec::new()) };
}

/// Asks the system to tell `window` of files dragged over it.
pub(super) fn take_drops(calls: &Calls, window: Handle) {
    let kinds = send!(
        calls, calls.class(c"NSArray"), c"arrayWithObject:", calls.text(ADDRESS) => Handle; Handle
    );
    send!(calls, window, c"registerForDraggedTypes:", kinds => Handle; ());
}

/// Gives the listener's new `class` the methods that hear of a drag.
pub(super) fn add_methods(calls: &Calls, class: Handle) {
    let over: unsafe extern "C" fn(Handle, Selector, Handle) -> usize = dragged_over;
    for name in [c"draggingEntered:", c"draggingUpdated:"] {
        let name = calls.selector(name);
        // SAFETY: the class is not ready yet, and the text describes the function's type: an
        // `unsigned long` from an object, a method's name and an object.
        unsafe { (calls.runtime.add_method)(class, name, over as *const _, c"Q@:@".as_ptr()) };
    }
    let name = calls.selector(c"performDragOperation:");
    let drop: unsafe extern "C" fn(Handle, Selector, Handle) -> bool = dropped;
    // SAFETY: as above, for a function that gives a `bool`.
    unsafe { (calls.runtime.add_method)(class, name, drop as *const _, c"B@:@".as_ptr()) };
}

/// Answers what a drop of `drag` would do here: a copy of files, and nothing of anything else.
unsafe extern "C" fn dragged_over(_listener: Handle, _name: Selector, drag: Handle) -> usize {
    let Ok(calls) = Calls::open() else {
        return 0;
    };
    let board = send!(&calls, drag, c"draggingPasteboard"; Handle);
    let kinds = send!(&calls, board, c"types"; Handle);
    if send!(&calls, kinds, c"containsObject:", calls.text(ADDRESS) => Handle; bool) {
        COPY
    } else {
        0
    }
}

/// Writes down the files of `drag`, which was dropped, and gives whether there are any.
unsafe extern "C" fn dropped(_listener: Handle, _name: Selector, drag: Handle) -> bool {
    let Ok(calls) = Calls::open() else {
        return false;
    };
    let board = send!(&calls, drag, c"draggingPasteboard"; Handle);
    let classes = send!(
        &calls, calls.class(c"NSArray"), c"arrayWithObject:",
        calls.class(c"NSURL") => Handle; Handle
    );
    let found = send!(
        &calls, board, c"readObjectsForClasses:options:",
        classes => Handle, null_mut() => Handle; Handle
    );
    let mut list = Vec::new();
    for index in 0..send!(&calls, found, c"count"; usize) {
        let address = send!(&calls, found, c"objectAtIndex:", index => usize; Handle);
        // A file may be named by its number on the disk. Null for what is no file.
        let address = send!(&calls, address, c"filePathURL"; Handle);
        let text = send!(&calls, address, c"absoluteString"; Handle);
        let bytes = send!(&calls, text, c"UTF8String"; *const c_char);
        if !bytes.is_null() {
            // SAFETY: the method gives text that ends in a zero byte and lives as long as the
            // pool around the call that waits for events.
            list.extend(unsafe { CStr::from_ptr(bytes) }.to_bytes());
            list.push(b'\n');
        }
    }
    if list.is_empty() || list.len() > MOST_LIST {
        return false;
    }
    let window = send!(&calls, drag, c"draggingDestinationWindow"; Handle);
    let place = send!(&calls, drag, c"draggingLocation"; Point);
    DROPS.with_borrow_mut(|drops| {
        drops.push(Drop {
            window,
            place,
            list,
        });
    });
    // So that a window that waits without end looks.
    post_closing(&calls, 0);
    true
}

impl Window {
    /// Adds the events of files that were dropped on this window.
    pub(super) fn add_drops(&mut self) {
        let mine: Vec<Drop> = DROPS.with_borrow_mut(|drops| {
            drops
                .extract_if(.., |drop| drop.window == self.handle)
                .collect()
        });
        for drop in mine {
            if self.dropped.keep(&drop.list) {
                let scale = self.scale();
                let mut event = Event::new(EventKind::Drop);
                event.x = drop.place.x * scale;
                event.y = pixels(self.canvas.height) - drop.place.y * scale;
                self.waiting.push_back(event);
            }
        }
    }

    /// The files of the oldest drop that was not taken yet.
    pub(crate) fn dropped(&mut self) -> Option<Vec<u8>> {
        self.dropped.take()
    }
}
