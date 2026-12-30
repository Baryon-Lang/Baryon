//! What `AppKit` reports, turned into the events every system shares.

#![allow(unsafe_code, reason = "calls AppKit")]

use super::super::{COMMAND, CONTROL, Event, EventKind, Pen};
use super::library::{Handle, Point, Rectangle, send};
use super::{CLOSING, Window, count, keys, pixels};
use std::ffi::{CStr, c_char};

/// The `NSEventSubtype` of what a tablet's pen did as a mouse would.
const PEN: i16 = 1;

/// How many units a touch pad moves for one step of a wheel.
const STEP: f64 = 10.0;

impl Window {
    /// Adds what the system's `event` of `kind` means.
    pub(super) fn add(&mut self, kind: usize, event: Handle) {
        let calls = &self.calls;
        let mut told = Event::new(EventKind::Move);
        let flags = send!(calls, event, c"modifierFlags"; usize);
        told.modifiers = keys::modifiers(flags);
        told.time = send!(calls, event, c"timestamp"; f64);
        match kind {
            CLOSING => told.kind = EventKind::Close,
            1..=7 | 22 | 25..=27 => return self.add_mouse(kind, event, told),
            10..=12 => return self.add_key(kind, event, flags, told),
            _ => return,
        }
        told.modifiers = 0;
        told.time = 0.0;
        self.waiting.push_back(told);
    }

    /// Adds what the mouse did, as `told`, which has the modifiers.
    fn add_mouse(&mut self, kind: usize, event: Handle, mut told: Event) {
        let calls = &self.calls;
        let (scale, height) = (self.scale(), pixels(self.canvas.height));
        let place = send!(calls, event, c"locationInWindow"; Point);
        (told.x, told.y) = (place.x * scale, height - place.y * scale);
        let across = 0.0..pixels(self.canvas.width);
        let inside = across.contains(&told.x) && (0.0..height).contains(&told.y);
        // A drag that began inside goes on outside, and so does its end.
        let ends = matches!(kind, 2 | 4 | 6 | 7 | 26 | 27);
        if !inside && !ends {
            if self.inside {
                self.inside = false;
                told.kind = EventKind::Leave;
                told.modifiers = 0;
                self.waiting.push_back(told);
            }
            return;
        }
        (self.inside, self.mouse) = (inside, (told.x, told.y));
        match kind {
            22 => {
                let precise = send!(calls, event, c"hasPreciseScrollingDeltas"; bool);
                let step = if precise { STEP } else { 1.0 };
                told.kind = EventKind::Scroll;
                told.across = -send!(calls, event, c"scrollingDeltaX"; f64) / step;
                told.down = -send!(calls, event, c"scrollingDeltaY"; f64) / step;
            }
            1..=4 | 25 | 26 => {
                let down = matches!(kind, 1 | 3 | 25);
                told.kind = if down {
                    EventKind::Press
                } else {
                    EventKind::Release
                };
                told.detail = match (kind, send!(calls, event, c"buttonNumber"; isize)) {
                    (1 | 2, _) => 1,
                    // An event that another program made may leave the number out.
                    (3 | 4, _) => 3,
                    (_, 2) => 2,
                    // Back and forward, as X11 numbers them.
                    (_, other) => u32::try_from(other).unwrap_or(0) + 5,
                };
            }
            _ => {}
        }
        // Only an event of a button or of the mouse moving has a subtype that speaks of a pen.
        if kind != 22 && send!(calls, event, c"subtype"; i16) == PEN {
            let pressure = send!(calls, event, c"pressure"; f32);
            // From -1 to 1, a quarter turn each way.
            let tilt = send!(calls, event, c"tilt"; Point);
            told.pen = Some(Pen::new(pressure.into(), tilt.x * 90.0, tilt.y * 90.0));
        }
        self.waiting.push_back(told);
    }

    /// Adds what a key did, and the text it typed, as `told`, which has the modifiers `flags`.
    fn add_key(&mut self, kind: usize, event: Handle, flags: usize, mut told: Event) {
        let calls = &self.calls;
        (told.x, told.y) = self.mouse;
        let number = send!(calls, event, c"keyCode"; u16);
        let down = if kind == 12 {
            match keys::held(number, flags) {
                Some(down) => down,
                None => return,
            }
        } else {
            kind == 10
        };
        // A modifier key has no characters, and asking for them is an error.
        let plain = if kind == 12 {
            String::new()
        } else {
            let none = 0;
            let plain =
                send!(calls, event, c"charactersByApplyingModifiers:", none => usize; Handle);
            self.read_text(plain)
        };
        told.kind = if down {
            EventKind::KeyPress
        } else {
            EventKind::KeyRelease
        };
        told.detail = keys::code(number, plain.chars().next());
        let text = if kind == 10 && told.modifiers & (CONTROL | COMMAND) == 0 {
            self.read_text(send!(calls, event, c"characters"; Handle))
        } else {
            String::new()
        };
        self.waiting.push_back(told);
        for character in text.chars().filter(|&character| keys::is_text(character)) {
            self.waiting.push_back(Event {
                kind: EventKind::Text,
                detail: character.into(),
                ..told
            });
        }
    }

    /// The text that the object `text` holds, empty for null.
    fn read_text(&self, text: Handle) -> String {
        let bytes = send!(&self.calls, text, c"UTF8String"; *const c_char);
        if bytes.is_null() {
            return String::new();
        }
        // SAFETY: the method gives text that ends in a zero byte and lives as long as the pool.
        let bytes = unsafe { CStr::from_ptr(bytes) };
        bytes.to_string_lossy().into_owned()
    }

    /// Adds a new size and the keyboard coming or going, which `AppKit` tells only its own
    /// objects, by comparing the window with what it was.
    pub(super) fn compare(&mut self) {
        let (calls, scale) = (&self.calls, self.scale());
        let view = send!(calls, self.handle, c"contentView"; Handle);
        let frame = send!(calls, view, c"frame"; Rectangle);
        let focused = send!(calls, self.handle, c"isKeyWindow"; bool);
        let (width, height) = (count(frame.width * scale), count(frame.height * scale));
        if (width, height) != (self.canvas.width, self.canvas.height) {
            self.canvas.resize(width, height);
            self.present();
            let mut event = Event::new(EventKind::Resize);
            (event.across, event.down) = (pixels(width), pixels(height));
            self.waiting.push_back(event);
        }
        if focused != self.focused {
            self.focused = focused;
            let kind = if focused {
                EventKind::Focus
            } else {
                EventKind::Blur
            };
            self.waiting.push_back(Event::new(kind));
        }
    }
}
