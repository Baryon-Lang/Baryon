//! Windows on Linux, through Xlib (decision 0089). A Wayland desktop shows them too, through
//! its `XWayland`.
//!
//! Each window has its own connection to the screen, so no state is shared between windows and
//! closing one frees everything it made. A window keeps what it shows ([`Canvas`]) and draws a
//! part again itself when another window uncovers it.
//!
//! Two settings belong to the whole process, because Xlib and C keep them there: what happens
//! when the server refuses a request, which Xlib answers by ending the program and Baryon by
//! carrying on, and the language of typed text, `LC_CTYPE`, taken from the person's settings as
//! any program that takes text does. Baryon's own text never depends on it.

#![allow(unsafe_code, reason = "calls Xlib")]

mod keys;
mod library;
mod settings;

use super::picture::{Area, Canvas};
use super::{Event, EventKind, Fault, Picture};
use library::{Calls, Handle, Id, Image, Pointer, Report};
use std::collections::VecDeque;
use std::ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

unsafe extern "C" {
    /// `poll(2)`: waits for files to have something to read.
    fn poll(files: *mut Waited, count: c_ulong, milliseconds: c_int) -> c_int;
    /// `setlocale(3)`: chooses the language of a part of C's library.
    fn setlocale(category: c_int, name: *const c_char) -> *const c_char;
}

/// `LC_CTYPE`, the characters of typed text.
const TYPED_TEXT: c_int = 0;

/// The events a window asks for: keys, buttons, the mouse moving and leaving, parts uncovered,
/// a new size, and the keyboard coming and going.
const WANTED: c_long = 0x1 | 0x2 | 0x4 | 0x8 | 0x20 | 0x40 | 0x8000 | 0x2_0000 | 0x20_0000;

/// The most bytes of text read from one key press. An input method that finishes a longer text
/// at once loses its end.
const TEXT_ROOM: usize = 256;

/// A file to wait on: `struct pollfd`.
#[repr(C)]
struct Waited {
    /// The file.
    file: c_int,
    /// 1, something to read.
    wanted: i16,
    /// What happened, written by `poll`.
    found: i16,
}

/// An open window and its connection to the screen.
#[allow(
    clippy::struct_field_names,
    reason = "`window` is the X server's number for it"
)]
pub(crate) struct Window {
    /// Xlib's functions.
    calls: Calls,
    /// The connection.
    display: Handle,
    /// The window.
    window: Id,
    /// The settings to draw with.
    context: Handle,
    /// What turns keys into text, or null.
    method: Handle,
    /// The same for this window, or null.
    typing: Handle,
    /// The name of the message for a closed window.
    delete: Id,
    /// How many bits of a pixel hold colour.
    depth: c_int,
    /// What the window shows.
    canvas: Canvas,
    /// Events read and not given yet.
    waiting: VecDeque<Event>,
}

/// Carries on after the server refuses a request, such as one about a window that another
/// program has destroyed.
unsafe extern "C" fn carry_on(_display: Handle, _error: Handle) -> c_int {
    0
}

impl Window {
    /// Opens a window named `title` with `width` by `height` pixels inside it, both 1 to 32767.
    ///
    /// Cost: a few milliseconds.
    ///
    /// # Errors
    ///
    /// A [`Fault`] when there is no Xlib, no screen, or a screen without 8-bit colours.
    pub(crate) fn open(title: &str, width: u32, height: u32) -> Result<Self, Fault> {
        let calls = Calls::open()?;
        // SAFETY: a null name takes the screen that `DISPLAY` names.
        let display = unsafe { (calls.open_display)(null()) };
        if display.is_null() {
            return Err(Fault::NoScreen);
        }
        // From here on, dropping the window closes the connection.
        let mut window = Self {
            calls,
            display,
            window: 0,
            context: null_mut(),
            method: null_mut(),
            typing: null_mut(),
            delete: 0,
            depth: 0,
            canvas: Canvas::new(width as usize, height as usize),
            waiting: VecDeque::new(),
        };
        window.create(width, height)?;
        window.set_title(title);
        window.start_typing();
        // SAFETY: the connection and the window are open.
        unsafe { (window.calls.map)(display, window.window) };
        // SAFETY: the connection is open.
        unsafe { (window.calls.flush)(display) };
        Ok(window)
    }

    /// Makes the window, not shown yet, and asks for its events.
    fn create(&mut self, width: u32, height: u32) -> Result<(), Fault> {
        let (calls, display) = (&self.calls, self.display);
        // SAFETY: the function takes Xlib's two pointers and touches neither.
        unsafe { (calls.on_error)(carry_on) };
        // SAFETY: the connection is open.
        let screen = unsafe { (calls.screen)(display) };
        // SAFETY: the connection is open and the screen is its own.
        let visual = unsafe { (calls.visual)(display, screen) };
        // SAFETY: Xlib gives the visual of a screen that exists, which lives as long as the
        // connection.
        let masks = unsafe { visual.as_ref() }.map(|visual| (visual.red, visual.green, visual.blue));
        // SAFETY: the connection is open and the screen is its own.
        self.depth = unsafe { (calls.depth)(display, screen) };
        if masks != Some((0xff_0000, 0xff00, 0xff)) || self.depth < 24 {
            return Err(Fault::NotSupported);
        }
        // SAFETY: the connection is open and the screen is its own.
        self.context = unsafe { (calls.context)(display, screen) };
        // SAFETY: the connection is open and the screen is its own.
        let root = unsafe { (calls.root)(display, screen) };
        // SAFETY: the connection is open and the root window is its own.
        self.window =
            unsafe { (calls.create_window)(display, root, 0, 0, width, height, 0, 0, 0) };
        // SAFETY: the connection and the window are open. 0 is no background.
        unsafe { (calls.background)(display, self.window, 0) };
        // SAFETY: the connection and the window are open.
        unsafe { (calls.select_input)(display, self.window, WANTED) };
        self.delete = self.name(c"WM_DELETE_WINDOW");
        // SAFETY: the connection and the window are open, and the list holds the one name.
        unsafe { (calls.protocols)(display, self.window, &raw mut self.delete, 1) };
        // SAFETY: the connection is open, and null asks for no answer.
        unsafe { (calls.repeat)(display, 1, null_mut()) };
        Ok(())
    }

    /// Connects to what turns keys into text. Without it, a key types what it says by itself.
    fn start_typing(&mut self) {
        let (calls, display) = (&self.calls, self.display);
        // SAFETY: the name ends in a zero byte; an empty one takes the person's settings.
        unsafe { setlocale(TYPED_TEXT, c"".as_ptr()) };
        // SAFETY: as above.
        unsafe { (calls.modifiers)(c"".as_ptr()) };
        // SAFETY: the connection is open, and the three nulls take the usual settings.
        self.method = unsafe { (calls.open_method)(display, null_mut(), null(), null()) };
        if self.method.is_null() {
            return;
        }
        // The system draws what is being typed in a window of its own.
        let style: c_ulong = 0x8 | 0x400;
        // SAFETY: the method is open. The list is names, each ending in a zero byte, with a
        // value of the type `Xlib.h` gives it, and ends in null.
        self.typing = unsafe {
            (calls.create_context)(
                self.method,
                c"inputStyle".as_ptr(),
                style,
                c"clientWindow".as_ptr(),
                self.window,
                null::<c_char>(),
            )
        };
    }

    /// The server's number for `name`.
    fn name(&self, name: &CStr) -> Id {
        // SAFETY: the connection is open and the name ends in a zero byte.
        unsafe { (self.calls.name)(self.display, name.as_ptr(), 0) }
    }

    /// Names the window `title`, by both of the properties that desktops read.
    pub(crate) fn set_title(&mut self, title: &str) {
        let utf8 = self.name(c"UTF8_STRING");
        let length = c_int::try_from(title.len()).unwrap_or(c_int::MAX);
        for property in [c"_NET_WM_NAME", c"WM_NAME"] {
            let property = self.name(property);
            // SAFETY: the connection and the window are open, and the text has `length` bytes. 8
            // is the bits of an element and 0 replaces the old value.
            unsafe {
                (self.calls.change)(
                    self.display,
                    self.window,
                    property,
                    utf8,
                    8,
                    0,
                    title.as_ptr(),
                    length,
                )
            };
        }
        // SAFETY: the connection is open.
        unsafe { (self.calls.flush)(self.display) };
    }

    /// How many pixels the desktop wants for each unit of a design: 2 on most screens with
    /// small pixels.
    pub(crate) fn scale(&self) -> f64 {
        // SAFETY: the connection is open.
        let resources = unsafe { (self.calls.resources)(self.display) };
        if resources.is_null() {
            return 1.0;
        }
        // SAFETY: the text ends in a zero byte and lives as long as the connection.
        let resources = unsafe { CStr::from_ptr(resources) };
        settings::scale(&resources.to_string_lossy())
    }

    /// Draws `picture` with its top-left pixel at (`left`, `top`). What lies outside the window
    /// is left out.
    ///
    /// Cost: about 2 ms for a whole window of 1920 by 1080, and in proportion for a part.
    pub(crate) fn show(&mut self, picture: &Picture<'_>, left: i64, top: i64) {
        if let Some(area) = self.canvas.draw(picture, left, top) {
            self.send(area);
        }
    }

    /// Sends the part `area` of the canvas to the screen.
    fn send(&self, area: Area) {
        // The canvas is at most 32767 pixels wide and high, as X's own windows are.
        let int = |value: usize| c_int::try_from(value).unwrap_or(c_int::MAX);
        let size = |value: usize| c_uint::try_from(value).unwrap_or(c_uint::MAX);
        let mut image = Image {
            width: int(self.canvas.width),
            height: int(self.canvas.height),
            offset: 0,
            format: 2,
            data: self.canvas.pixels.as_ptr().cast(),
            byte_order: 0,
            bitmap_unit: 32,
            bitmap_order: 0,
            pad: 32,
            depth: self.depth,
            row_bytes: int(self.canvas.width * 4),
            pixel_bits: 32,
            red: 0xff_0000,
            green: 0xff00,
            blue: 0xff,
            extra: null_mut(),
            functions: [null(); 6],
        };
        // SAFETY: the image is filled in, but for the functions this call sets.
        if unsafe { (self.calls.init_image)(&raw mut image) } == 0 {
            return;
        }
        let (left, top) = (int(area.left), int(area.top));
        let (width, height) = (size(area.width), size(area.height));
        // SAFETY: the connection, the window and the context are open, and the area lies inside
        // the image, whose pixels live through the call; Xlib only reads them.
        unsafe {
            (self.calls.put)(
                self.display, self.window, self.context, &raw mut image, left, top, left, top,
                width, height,
            )
        };
        // SAFETY: the connection is open.
        unsafe { (self.calls.flush)(self.display) };
    }

    /// The next event, waiting at most `seconds` for one: not at all for 0, and without end for
    /// infinity. The thread sleeps while it waits.
    pub(crate) fn next(&mut self, seconds: f64) -> Event {
        // A wait too long for a clock is one without end.
        let end = Duration::try_from_secs_f64(seconds.max(0.0))
            .ok()
            .and_then(|wait| Instant::now().checked_add(wait));
        loop {
            // SAFETY: the connection is open.
            while unsafe { (self.calls.pending)(self.display) } > 0 {
                self.read();
            }
            if let Some(event) = self.waiting.pop_front() {
                return event;
            }
            let left = end.map(|end| end.saturating_duration_since(Instant::now()));
            if left == Some(Duration::ZERO) {
                return Event::new(EventKind::Nothing);
            }
            self.wait(left);
        }
    }

    /// Sleeps until the server sends something or `time` passes; `None` is without end.
    fn wait(&self, time: Option<Duration>) {
        // Rounded up, so a wait of less than a millisecond is not a busy loop.
        let milliseconds = time.map_or(-1, |time| {
            c_int::try_from(time.as_micros().div_ceil(1000)).unwrap_or(c_int::MAX)
        });
        // SAFETY: the connection is open.
        let file = unsafe { (self.calls.file)(self.display) };
        let mut waited = Waited {
            file,
            wanted: 1,
            found: 0,
        };
        // SAFETY: the list holds one file, and lives through the call.
        unsafe { poll(&raw mut waited, 1, milliseconds) };
    }

    /// Takes the next event from the server and adds what it means to the events waiting.
    fn read(&mut self) {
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
        event.modifiers = if kind < 7 { keys::modifiers(pointer.state) } else { 0 };
        match kind {
            2 | 3 => {
                // SAFETY: the report is a key's. 0 is its meaning without modifiers.
                event.detail = keys::code(unsafe { (self.calls.symbol)(&raw mut *report, 0) });
                event.kind = if kind == 2 { EventKind::KeyPress } else { EventKind::KeyRelease };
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
                event.kind = if kind == 4 { EventKind::Press } else { EventKind::Release };
                event.detail = pointer.detail;
            }
            8 => event.kind = EventKind::Leave,
            _ => {}
        }
        self.waiting.push_back(event);
    }

    /// Adds the characters that the key press `report` typed, after `press`, its own event.
    /// Control characters are left out: the keys that type them are events already.
    fn typed(&mut self, press: Event, report: &mut Report) {
        if self.typing.is_null() {
            return;
        }
        let mut room = [0_u8; TEXT_ROOM];
        let (mut symbol, mut status): (Id, c_int) = (0, 0);
        let size = c_int::try_from(TEXT_ROOM).unwrap_or(0);
        // SAFETY: the context is open, the report is a key press, and the text has `size` bytes
        // of room.
        let length = unsafe {
            (self.calls.text)(
                self.typing, &raw mut *report, room.as_mut_ptr(), size, &raw mut symbol,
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
    fn expose(&self, exposed: library::Exposed) {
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
        self.waiting.retain(|earlier| earlier.kind != EventKind::Resize);
        self.waiting.push_back(event);
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if !self.typing.is_null() {
            // SAFETY: the context is open, and nothing uses it after this.
            unsafe { (self.calls.destroy_context)(self.typing) };
        }
        if !self.method.is_null() {
            // SAFETY: the method is open, and nothing uses it after this.
            unsafe { (self.calls.close_method)(self.method) };
        }
        // SAFETY: the connection is open, and nothing uses it after this. Closing it closes the
        // window.
        unsafe { (self.calls.close_display)(self.display) };
    }
}
