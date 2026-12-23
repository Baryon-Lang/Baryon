//! What the X server reports, turned into the events every system shares.

#![allow(unsafe_code, reason = "calls Xlib and reads the events it fills in")]

use super::super::picture::Area;
use super::super::{ALT, COMMAND, CONTROL, Event, EventKind};
use super::library::{Exposed, Id, Pointer, Report};
use super::{Window, keys};
use std::ffi::{c_int, c_long};

/// The most bytes of text read from one key press. An input method that finishes a longer text
/// at once loses its end.
const TEXT_ROOM: usize = 256;

impl Window {
    /// Takes the next event from the server and adds what it means to the events waiting.
    pub(super) fn read(&mut self) {
        let mut report = Report { room: [0; 24] };
        // SAFETY: the connection is open and has an event, and the report has room for any.
        unsafe { (self.calls.next)(self.display, &raw mut report) };
        // SAFETY: Xlib filled in the report. 0 takes the event's own window.
        if unsafe { (self.calls.filter)(&raw mut report, 0) } != 0 {
            return;
        }
        // SAFETY: every event starts with these fields.
        let any = unsafe { report.any };
        if any.window != self.window {
            return;
        }
        match any.kind {
            2..=8 => {
                // SAFETY: events 2 to 8 are a key, a button or the mouse.
                let pointer = unsafe { report.pointer };
                self.pointer(any.kind, pointer, &mut report);
            }
            9 | 10 => self.focus(any.kind == 9),
            12 => {
                // SAFETY: event 12 is a part to draw again.
                let exposed = unsafe { report.exposed };
                self.expose(exposed);
            }
            22 => {
                // SAFETY: event 22 is a new size, or a new place with the same size.
                let size = unsafe { report.size };
                self.resize(size.width, size.height);
            }
            33 => {
                // SAFETY: event 33 is a message.
                let message = unsafe { report.message };
                let delete = c_long::try_from(self.delete).unwrap_or(0);
                if message.format == 32 && message.data[0] == delete {
                    self.waiting.push_back(Event::new(EventKind::Close));
                }
            }
            _ => {}
        }
    }

    /// Adds what a key, a button or the mouse did.
    fn pointer(&mut self, kind: c_int, pointer: Pointer, report: &mut Report) {
        let mut event = Event::new(EventKind::Move);
        (event.x, event.y) = (f64::from(pointer.x), f64::from(pointer.y));
        // An event of a mouse that leaves holds something else there.
        event.modifiers = if kind < 7 {
            keys::modifiers(pointer.state)
        } else {
            0
        };
        match kind {
            2 | 3 => {
                // SAFETY: the report is a key's. 0 is its meaning without modifiers.
                event.detail = keys::code(unsafe { (self.calls.symbol)(&raw mut *report, 0) });
                event.kind = if kind == 2 {
                    EventKind::KeyPress
                } else {
                    EventKind::KeyRelease
                };
                self.waiting.push_back(event);
                if kind == 2 {
                    self.typed(event, report);
                }
                return;
            }
            // X counts each step of a wheel as a press and a release of buttons 4 to 7.
            4 if (4..=7).contains(&pointer.detail) => {
                event.kind = EventKind::Scroll;
                match pointer.detail {
                    4 => event.down = -1.0,
                    5 => event.down = 1.0,
                    6 => event.across = -1.0,
                    _ => event.across = 1.0,
                }
            }
            5 if (4..=7).contains(&pointer.detail) => return,
            4 | 5 => {
                event.kind = if kind == 4 {
                    EventKind::Press
                } else {
                    EventKind::Release
                };
                event.detail = pointer.detail;
            }
            8 => event.kind = EventKind::Leave,
            _ => {}
        }
        self.waiting.push_back(event);
    }

    /// Adds the characters that the key press `report` typed, after `press`, its own event.
    /// A key pressed with Control, Alt or the Windows key is a shortcut and types nothing, and
    /// control characters are left out: the keys that type them are events already.
    fn typed(&mut self, press: Event, report: &mut Report) {
        if self.typing.is_null() || press.modifiers & (CONTROL | ALT | COMMAND) != 0 {
            return;
        }
        let mut room = [0_u8; TEXT_ROOM];
        let (mut symbol, mut status): (Id, c_int) = (0, 0);
        let size = c_int::try_from(TEXT_ROOM).unwrap_or(0);
        // SAFETY: the context is open, the report is a key press, and the text has `size` bytes
        // of room.
        let length = unsafe {
            (self.calls.text)(
                self.typing,
                &raw mut *report,
                room.as_mut_ptr(),
                size,
                &raw mut symbol,
                &raw mut status,
            )
        };
        // 2 and 4 are the answers with text; -1 says that it did not fit.
        let length = usize::try_from(length).unwrap_or(0).min(TEXT_ROOM);
        if status != 2 && status != 4 {
            return;
        }
        let text = String::from_utf8_lossy(&room[..length]);
        for character in text.chars().filter(|character| !character.is_control()) {
            self.waiting.push_back(Event {
                kind: EventKind::Text,
                detail: character.into(),
                ..press
            });
        }
    }

    /// Adds that the window received the keyboard, or lost it.
    fn focus(&mut self, gained: bool) {
        let (kind, tell) = if gained {
            (EventKind::Focus, self.calls.focus_context)
        } else {
            (EventKind::Blur, self.calls.blur_context)
        };
        if !self.typing.is_null() {
            // SAFETY: the context is open.
            unsafe { tell(self.typing) };
        }
        self.waiting.push_back(Event::new(kind));
    }

    /// Draws a part that was uncovered again.
    fn expose(&self, exposed: Exposed) {
        let place = |value: c_int| usize::try_from(value).unwrap_or(0);
        let (left, top) = (place(exposed.x), place(exposed.y));
        let width = place(exposed.width).min(self.canvas.width.saturating_sub(left));
        let height = place(exposed.height).min(self.canvas.height.saturating_sub(top));
        if width > 0 && height > 0 {
            self.send(Area {
                left,
                top,
                width,
                height,
            });
        }
    }

    /// Takes a new size. A second one that the program has not seen yet replaces the first, so
    /// dragging a corner does not fall behind.
    fn resize(&mut self, width: c_int, height: c_int) {
        let side = |value: c_int| usize::try_from(value).unwrap_or(0);
        if (side(width), side(height)) == (self.canvas.width, self.canvas.height) {
            return;
        }
        self.canvas.resize(side(width), side(height));
        let mut event = Event::new(EventKind::Resize);
        (event.across, event.down) = (width.into(), height.into());
        self.waiting
            .retain(|earlier| earlier.kind != EventKind::Resize);
        self.waiting.push_back(event);
    }
}
