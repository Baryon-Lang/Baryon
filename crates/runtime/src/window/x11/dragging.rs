//! Files that a person drags from another program and drops on the window: the protocol Xdnd,
//! version 5, of freedesktop.org (roadmap 4.6.6.4).
//!
//! The program that is dragged from sends messages: one as the mouse enters the window, with the
//! kinds it offers, one for each move, which this window answers with whether it would take the
//! drop, and one at the end. What is dropped is then asked for as the clipboard is, by a selection
//! of its own name.

#![allow(unsafe_code, reason = "calls Xlib")]

use super::super::dropped::MOST_LIST;
use super::super::{Content, Event, EventKind};
use super::Window;
use super::library::{Any, Id, Message, Report};
use std::ffi::{CStr, c_int, c_long, c_ulong};
use std::ptr::null_mut;

/// The version of the protocol that the window speaks.
const VERSION: c_ulong = 5;

/// The most kinds to read of what a program offers, which rarely has more than twenty.
const MOST_KINDS: c_long = 1024;

/// What is dragged over the window.
#[derive(Default)]
pub(super) struct Dragging {
    /// Whether it is files.
    has_files: bool,
    /// Where the mouse was last, in pixels of the window.
    place: (c_int, c_int),
    /// The drop that is to be asked for: the window it came from and its time.
    dropped: Option<(Id, c_ulong)>,
}

/// A number of a message as the server's number for something.
fn number(value: c_long) -> c_ulong {
    c_ulong::from_ne_bytes(value.to_ne_bytes())
}

/// The same the other way round.
fn value(number: c_ulong) -> c_long {
    c_long::from_ne_bytes(number.to_ne_bytes())
}

impl Window {
    /// Says to other programs that the window takes drops.
    pub(super) fn take_drops(&self) {
        let (aware, kind) = (self.name(c"XdndAware"), self.name(c"ATOM"));
        self.write_numbers(self.window, aware, kind, &[VERSION]);
    }

    /// Takes a message of the protocol. Any other passes unread.
    pub(super) fn dragged(&mut self, message: Message) {
        let source = number(message.data[0]);
        if message.kind == self.name(c"XdndEnter") {
            let wanted = self.name(c"text/uri-list");
            self.dragging.has_files = if message.data[1] & 1 == 0 {
                message.data[2..].iter().any(|&kind| number(kind) == wanted)
            } else {
                self.kinds(source).contains(&wanted)
            };
        } else if message.kind == self.name(c"XdndPosition") {
            let place = (message.data[2] >> 16 & 0xffff, message.data[2] & 0xffff);
            self.dragging.place = self.inside(place.0, place.1);
            // 1 is that the window takes it. 2 asks for every move, whose place is then known.
            let (takes, action) = if self.dragging.has_files {
                (3, self.name(c"XdndActionCopy"))
            } else {
                (2, 0)
            };
            self.tell(source, c"XdndStatus", [takes, 0, 0, value(action)]);
        } else if message.kind == self.name(c"XdndLeave") {
            self.dragging.has_files = false;
        } else if message.kind == self.name(c"XdndDrop") {
            self.dragging.dropped = Some((source, number(message.data[2])));
        }
    }

    /// Asks for what was dropped, if something was, and adds the event of it.
    pub(super) fn fetch_drop(&mut self) {
        let Some((source, time)) = self.dragging.dropped.take() else {
            return;
        };
        let has_files = std::mem::take(&mut self.dragging.has_files);
        let list = if has_files {
            self.ask(c"XdndSelection", Content::Files, time, MOST_LIST)
                .ok()
        } else {
            None
        };
        let is_kept = list.is_some_and(|list| self.dropped.keep(&list));
        // The other program waits for this, whether or not the files are any good.
        let (taken, action) = if is_kept {
            (1, self.name(c"XdndActionCopy"))
        } else {
            (0, 0)
        };
        self.tell(source, c"XdndFinished", [taken, value(action), 0, 0]);
        if is_kept {
            let mut event = Event::new(EventKind::Drop);
            (event.x, event.y) = (self.dragging.place.0.into(), self.dragging.place.1.into());
            self.waiting.push_back(event);
        }
    }

    /// The files of the oldest drop that was not taken yet.
    pub(crate) fn dropped(&mut self) -> Option<Vec<u8>> {
        self.dropped.take()
    }

    /// Where the place (`x`, `y`) of the screen lies in the window.
    fn inside(&self, x: c_long, y: c_long) -> (c_int, c_int) {
        let side = |value: c_long| c_int::try_from(value).unwrap_or(0);
        let (mut left, mut top, mut child) = (0, 0, 0);
        // SAFETY: the connection is open.
        let screen = unsafe { (self.calls.screen)(self.display) };
        // SAFETY: the connection is open and the screen is its own.
        let root = unsafe { (self.calls.root)(self.display, screen) };
        // SAFETY: the connection and both windows are open, and each address takes one value.
        unsafe {
            (self.calls.translate)(
                self.display,
                root,
                self.window,
                side(x),
                side(y),
                &raw mut left,
                &raw mut top,
                &raw mut child,
            )
        };
        (left, top)
    }

    /// The kinds that the window `source` offers, when there are more than a message has room for.
    fn kinds(&self, source: Id) -> Vec<Id> {
        let (list, atom) = (self.name(c"XdndTypeList"), self.name(c"ATOM"));
        let (mut kind, mut bits, mut count, mut left) = (0, 0, 0, 0);
        let mut data = null_mut();
        // SAFETY: the connection is open, and each address takes one value. A window that is gone
        // is an error that `carry_on` takes, and leaves `data` null.
        let status = unsafe {
            (self.calls.property)(
                self.display,
                source,
                list,
                0,
                MOST_KINDS,
                0,
                atom,
                &raw mut kind,
                &raw mut bits,
                &raw mut count,
                &raw mut left,
                &raw mut data,
            )
        };
        if status != 0 || data.is_null() {
            return Vec::new();
        }
        let kinds = if kind == atom && bits == 32 {
            let length = usize::try_from(count).unwrap_or(0) * size_of::<Id>();
            // SAFETY: of 32 bits each, Xlib gives `count` of C's `long`, side by side.
            let bytes = unsafe { std::slice::from_raw_parts(data, length) };
            let (numbers, _) = bytes.as_chunks();
            numbers.iter().copied().map(Id::from_ne_bytes).collect()
        } else {
            Vec::new()
        };
        // SAFETY: Xlib made the data for this call, and nothing uses it any more.
        unsafe { (self.calls.free)(data.cast()) };
        kinds
    }

    /// Sends the message `name` with `data` to the window `target`.
    fn tell(&self, target: Id, name: &CStr, data: [c_long; 4]) {
        let mut report = Report { room: [0; 24] };
        let [first, second, third, fourth] = data;
        report.message = Message {
            any: Any {
                kind: 33,
                serial: 0,
                sent: 1,
                display: self.display,
                window: target,
            },
            kind: self.name(name),
            format: 32,
            data: [value(self.window), first, second, third, fourth],
        };
        // SAFETY: the connection is open and the event is filled in. The zeros send it to the
        // window's own program alone, and a window that is gone is an error that `carry_on` takes.
        unsafe { (self.calls.send_event)(self.display, target, 0, 0, &raw mut report) };
        // SAFETY: the connection is open.
        unsafe { (self.calls.flush)(self.display) };
    }
}
