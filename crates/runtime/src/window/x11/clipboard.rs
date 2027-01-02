//! The clipboard, which X11 calls the selection `CLIPBOARD` (roadmap 4.8.99, decision 0089).
//!
//! The server keeps only who owns it. A program that copies says that it is the owner and keeps the
//! data; a program that pastes asks the owner, which puts the data in a property of the asker's
//! window. More than fits in one request goes in pieces: the owner writes one, the asker reads and
//! deletes it, and the owner, told of that, writes the next, up to an empty one. The Inter-Client
//! Communication Conventions Manual, part 2, says all of this.
//!
//! What another program writes is never trusted. It is read only as bytes, at most
//! [`MOST_BYTES`] of them, and all of it within [`PATIENCE`].

#![allow(unsafe_code, reason = "calls Xlib")]

use super::super::{Content, MOST_BYTES, NoPaste};
use super::Window;
use super::library::{Answer, Any, Id, Property, Report, Request};
use std::ffi::{CStr, c_int, c_long, c_ulong};
use std::ptr::null_mut;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How long pasting waits for another program, from asking to the last byte.
const PATIENCE: Duration = Duration::from_secs(1);

/// The most bytes to write in one request, which every server takes, and so the size of a piece.
const PIECE: usize = 200_000;

/// How many programs may be fetching a large copy at once. One more, and the oldest gets no more
/// of it, so programs that ask and never read cannot pile up.
const MOST_SENDING: usize = 16;

/// How many units of 32 bits of a property to read at a time: 4 MB.
const READ: c_long = 1 << 20;

/// To hear of another window's properties, and of its end: `PropertyChangeMask` and
/// `StructureNotifyMask`.
const REQUESTER_EVENTS: c_long = 0x40_0000 | 0x2_0000;

/// The properties that answers come in, one after another in a circle, so that an answer that
/// comes too late does not mix with the next one.
const PLACES: [&CStr; 4] = [
    c"BARYON_CLIPBOARD_0",
    c"BARYON_CLIPBOARD_1",
    c"BARYON_CLIPBOARD_2",
    c"BARYON_CLIPBOARD_3",
];

/// A window's side of the clipboard.
#[derive(Default)]
pub(super) struct Clipboard {
    /// What the window copied, until another program copies something.
    held: Option<(Content, Rc<Vec<u8>>)>,
    /// The large copies on their way to other programs.
    sending: Vec<Sending>,
    /// When the last key or button was pressed, in the server's milliseconds. It settles which of
    /// two programs copied last.
    pub(super) time: c_ulong,
    /// The question asked now, if any.
    asked: Option<Asked>,
    /// How many questions were asked.
    count: usize,
}

/// A copy that another program fetches in pieces.
struct Sending {
    /// The window that gets it.
    requester: Id,
    /// The property the pieces go in.
    property: Id,
    /// What form it was asked in.
    form: Id,
    /// All of it.
    bytes: Rc<Vec<u8>>,
    /// How much of it went.
    sent: usize,
}

/// A question to the owner of the clipboard.
struct Asked {
    /// The form asked for.
    form: Id,
    /// The property the answer comes in.
    property: Id,
    /// Whether the owner has answered, and whether it has what was asked for.
    answered: Option<bool>,
    /// Whether the property was written since it was last read.
    written: bool,
}

/// What a property held.
enum Found {
    /// These bytes.
    Bytes(Vec<u8>),
    /// That the data comes in pieces.
    Pieces,
}

/// The names of the forms that `content` is given in, the one to ask for first.
fn forms(content: Content) -> &'static [&'static CStr] {
    match content {
        Content::Text => &[c"UTF8_STRING", c"text/plain;charset=utf-8"],
        Content::Png => &[c"image/png"],
        Content::Files => &[c"text/uri-list"],
    }
}

impl Window {
    /// Whether this window owns the clipboard.
    fn is_owner(&self) -> bool {
        // SAFETY: the connection is open.
        let owner = unsafe { (self.calls.selection_owner)(self.display, self.name(c"CLIPBOARD")) };
        owner == self.window
    }

    /// Puts `bytes` on the clipboard, in place of what was there, and gives whether the server
    /// agreed. They are gone when the window closes, or another program copies something.
    pub(crate) fn copy(&mut self, content: Content, bytes: Vec<u8>) -> bool {
        let clipboard = self.name(c"CLIPBOARD");
        // SAFETY: the connection and the window are open.
        unsafe {
            (self.calls.own_selection)(self.display, clipboard, self.window, self.clipboard.time)
        };
        let owns = self.is_owner();
        self.clipboard.held = owns.then(|| (content, Rc::new(bytes)));
        owns
    }

    /// What this window itself put on the clipboard, if that is what lies there: as `content`, or
    /// [`NoPaste::Nothing`] when it is something else. `None` when another program owns it.
    pub(crate) fn copied(&self, content: Content) -> Option<Result<Vec<u8>, NoPaste>> {
        let (kind, bytes) = self.clipboard.held.as_ref()?;
        self.is_owner().then(|| {
            if *kind == content {
                Ok(bytes.to_vec())
            } else {
                Err(NoPaste::Nothing)
            }
        })
    }

    /// What another program put on the clipboard, as `content`. Events that come meanwhile are
    /// kept for [`Window::next`].
    ///
    /// # Errors
    ///
    /// A [`NoPaste`] when there is nothing of that kind, it is too large, or the other program does
    /// not give all of it within [`PATIENCE`].
    pub(crate) fn paste(&mut self, content: Content) -> Result<Vec<u8>, NoPaste> {
        self.ask(c"CLIPBOARD", content, self.clipboard.time, MOST_BYTES)
    }

    /// What another program offers as `content`, at most `most` bytes, by way of `selection`: the
    /// clipboard, or what is being dropped. `time` is when the person asked for it.
    ///
    /// # Errors
    ///
    /// As [`Window::paste`].
    pub(super) fn ask(
        &mut self,
        selection: &CStr,
        content: Content,
        time: c_ulong,
        most: usize,
    ) -> Result<Vec<u8>, NoPaste> {
        let end = Instant::now() + PATIENCE;
        let form = self.name(forms(content)[0]);
        let property = self.name(PLACES[self.clipboard.count % PLACES.len()]);
        self.clipboard.count += 1;
        self.forget(property);
        self.clipboard.asked = Some(Asked {
            form,
            property,
            answered: None,
            written: false,
        });
        let selection = self.name(selection);
        // SAFETY: the connection and the window are open.
        unsafe { (self.calls.convert)(self.display, selection, form, property, self.window, time) };
        let result = self.receive(property, end, most);
        self.clipboard.asked = None;
        // Whatever is left of an answer that was too large or too late.
        self.forget(property);
        result
    }

    /// Waits for the answer in `property` until `end`, and gives all of it, at most `most` bytes.
    fn receive(&mut self, property: Id, end: Instant, most: usize) -> Result<Vec<u8>, NoPaste> {
        if !self.wait_for(end, |asked| asked.answered.is_some()) {
            return Err(NoPaste::Late);
        }
        let answered = self
            .clipboard
            .asked
            .as_ref()
            .and_then(|asked| asked.answered);
        if answered != Some(true) {
            return Err(NoPaste::Nothing);
        }
        let mut all = match self.take(property, most)? {
            Found::Bytes(bytes) => return Ok(bytes),
            Found::Pieces => Vec::new(),
        };
        // Reading the notice of the pieces deleted it, which asks for the first.
        loop {
            if !self.wait_for(end, |asked| asked.written) {
                return Err(NoPaste::Late);
            }
            match self.take(property, most - all.len())? {
                Found::Bytes(piece) if piece.is_empty() => return Ok(all),
                Found::Bytes(piece) => all.extend(piece),
                Found::Pieces => return Err(NoPaste::Nothing),
            }
        }
    }

    /// Reads events until the question asked now is `ready`, and gives whether it was by `end`.
    fn wait_for(&mut self, end: Instant, ready: impl Fn(&Asked) -> bool) -> bool {
        loop {
            if self.clipboard.asked.as_ref().is_some_and(&ready) {
                return true;
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            // SAFETY: the connection is open.
            if unsafe { (self.calls.pending)(self.display) } > 0 {
                self.read();
            } else {
                self.wait(Some(left));
            }
        }
    }

    /// Reads and deletes the window's `property`, at most `most` bytes.
    fn take(&mut self, property: Id, most: usize) -> Result<Found, NoPaste> {
        if let Some(asked) = &mut self.clipboard.asked {
            asked.written = false;
        }
        let pieces = self.name(c"INCR");
        let mut bytes = Vec::new();
        loop {
            // Every read but the last gives a whole number of units.
            let offset = c_long::try_from(bytes.len() / 4).unwrap_or(c_long::MAX);
            let (mut kind, mut bits, mut count, mut left) = (0, 0, 0, 0);
            let mut data = null_mut();
            // SAFETY: the connection and the window are open, and each address takes one value. 1
            // deletes the property once its end is read, and 0 takes any kind.
            let status = unsafe {
                (self.calls.property)(
                    self.display,
                    self.window,
                    property,
                    offset,
                    READ,
                    1,
                    0,
                    &raw mut kind,
                    &raw mut bits,
                    &raw mut count,
                    &raw mut left,
                    &raw mut data,
                )
            };
            if status != 0 || data.is_null() {
                return Err(NoPaste::Nothing);
            }
            let count = usize::try_from(count).unwrap_or(usize::MAX);
            let left = usize::try_from(left).unwrap_or(usize::MAX);
            let fits = bytes.len().saturating_add(count).saturating_add(left) <= most;
            if bits == 8 && kind != pieces && fits {
                // SAFETY: of 8 bits each, Xlib gives `count` bytes.
                bytes.extend_from_slice(unsafe { std::slice::from_raw_parts(data, count) });
            }
            // SAFETY: Xlib made the data for this call, and nothing uses it any more.
            unsafe { (self.calls.free)(data.cast()) };
            if kind == pieces {
                return Ok(Found::Pieces);
            }
            if bits != 8 {
                return Err(NoPaste::Nothing);
            }
            if !fits {
                return Err(NoPaste::TooLarge);
            }
            if left == 0 {
                return Ok(Found::Bytes(bytes));
            }
        }
    }

    /// Deletes a property of the window.
    fn forget(&self, property: Id) {
        // SAFETY: the connection and the window are open.
        unsafe { (self.calls.delete_property)(self.display, self.window, property) };
    }

    /// Takes the owner's answer to the question asked now. An answer to an earlier one, which came
    /// too late, is thrown away.
    pub(super) fn answered(&mut self, answer: Answer) {
        match &mut self.clipboard.asked {
            Some(asked)
                if answer.form == asked.form
                    && (answer.property == asked.property || answer.property == 0) =>
            {
                asked.answered = Some(answer.property != 0);
            }
            _ if answer.property != 0 => self.forget(answer.property),
            _ => {}
        }
    }

    /// Takes the news that a property was written or deleted: a piece of what is pasted has come,
    /// or another program has read the last piece of a copy and wants the next.
    pub(super) fn property_changed(&mut self, window: Id, property: Property) {
        let is_written = property.state == 0;
        if window == self.window {
            if let Some(asked) = &mut self.clipboard.asked
                && asked.property == property.name
                && is_written
            {
                asked.written = true;
            }
            return;
        }
        let place = self.clipboard.sending.iter().position(|sending| {
            sending.requester == window && sending.property == property.name && !is_written
        });
        let Some(place) = place else {
            return;
        };
        let sending = &mut self.clipboard.sending[place];
        let end = sending.bytes.len().min(sending.sent + PIECE);
        let (begin, form, bytes) = (sending.sent, sending.form, Rc::clone(&sending.bytes));
        sending.sent = end;
        // An empty piece is the last.
        self.write(window, property.name, form, &bytes[begin..end]);
        if begin == end {
            self.clipboard.sending.remove(place);
            self.leave(window);
        }
        // SAFETY: the connection is open.
        unsafe { (self.calls.flush)(self.display) };
    }

    /// Stops sending to a window that has closed.
    pub(super) fn requester_closed(&mut self, window: Id) {
        self.clipboard
            .sending
            .retain(|sending| sending.requester != window);
    }

    /// Lets go of what the window copied, because another program copied something. Programs in
    /// the middle of fetching it still get the rest. The notice may be old, when this program has
    /// copied again since: the clipboard is then its own, and stays so.
    pub(super) fn lost_clipboard(&mut self) {
        if !self.is_owner() {
            self.clipboard.held = None;
        }
    }

    /// Stops hearing of `requester`, unless another copy is on its way there.
    fn leave(&self, requester: Id) {
        let mut sending = self.clipboard.sending.iter();
        if sending.all(|sending| sending.requester != requester) {
            // SAFETY: the connection is open, and a window that is gone is an error that
            // `carry_on` takes.
            unsafe { (self.calls.select_input)(self.display, requester, 0) };
        }
    }

    /// Writes `bytes` in a property of another program's window.
    fn write(&self, window: Id, property: Id, kind: Id, bytes: &[u8]) {
        let count = c_int::try_from(bytes.len()).unwrap_or(0);
        // SAFETY: the connection is open, there are `count` bytes of 8 bits, and a window that is
        // gone is an error that `carry_on` takes. 0 replaces the old value.
        unsafe {
            (self.calls.change)(
                self.display,
                window,
                property,
                kind,
                8,
                0,
                bytes.as_ptr(),
                count,
            )
        };
    }

    /// Writes `values`, whole numbers of the server's, in a property of another program's window.
    pub(super) fn write_numbers(&self, window: Id, property: Id, kind: Id, values: &[c_ulong]) {
        let count = c_int::try_from(values.len()).unwrap_or(0);
        // SAFETY: as in `write`. Xlib takes values of 32 bits from an array of C's `long`.
        unsafe {
            (self.calls.change)(
                self.display,
                window,
                property,
                kind,
                32,
                0,
                values.as_ptr().cast(),
                count,
            )
        };
    }

    /// Answers another program that wants what this window copied.
    pub(super) fn requested(&mut self, request: Request) {
        // A program from before the manual's second version leaves the property out.
        let property = if request.property == 0 {
            request.form
        } else {
            request.property
        };
        let given = self.give(request, property);
        let mut answer = Report { room: [0; 24] };
        answer.answer = Answer {
            any: Any {
                kind: 31,
                serial: 0,
                sent: 1,
                display: self.display,
                window: request.requester,
            },
            selection: request.selection,
            form: request.form,
            property: if given { property } else { 0 },
            time: request.time,
        };
        // SAFETY: the connection is open and the event is filled in. The zeros send it to the
        // window's own program alone.
        unsafe { (self.calls.send_event)(self.display, request.requester, 0, 0, &raw mut answer) };
        // SAFETY: the connection is open.
        unsafe { (self.calls.flush)(self.display) };
    }

    /// Puts what `request` asks for in `property` of its window, or the notice that it comes in
    /// pieces, and gives whether there was such a thing.
    fn give(&mut self, request: Request, property: Id) -> bool {
        let window = request.requester;
        let Some((content, bytes)) = &self.clipboard.held else {
            return false;
        };
        // This window never asks itself, and hearing only of properties would stop its own events.
        if window == self.window || request.selection != self.name(c"CLIPBOARD") {
            return false;
        }
        let bytes = Rc::clone(bytes);
        let offered: Vec<Id> = forms(*content).iter().map(|form| self.name(form)).collect();
        let targets = self.name(c"TARGETS");
        if request.form == targets {
            let all: Vec<Id> = std::iter::once(targets).chain(offered).collect();
            self.write_numbers(window, property, self.name(c"ATOM"), &all);
            return true;
        }
        if !offered.contains(&request.form) {
            return false;
        }
        if bytes.len() <= PIECE {
            self.write(window, property, request.form, &bytes);
            return true;
        }
        // SAFETY: the connection is open, and a window that is gone is an error that `carry_on`
        // takes.
        unsafe { (self.calls.select_input)(self.display, window, REQUESTER_EVENTS) };
        let length = c_ulong::try_from(bytes.len()).unwrap_or(c_ulong::MAX);
        self.write_numbers(window, property, self.name(c"INCR"), &[length]);
        let sending = &mut self.clipboard.sending;
        sending.retain(|earlier| (earlier.requester, earlier.property) != (window, property));
        if sending.len() == MOST_SENDING {
            sending.remove(0);
        }
        sending.push(Sending {
            requester: window,
            property,
            form: request.form,
            bytes,
            sent: 0,
        });
        true
    }
}
