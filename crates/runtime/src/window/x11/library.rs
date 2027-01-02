//! The functions of Xlib the windows call, and the values they take, laid out as `Xlib.h`
//! declares them on a 64-bit Linux.

#![allow(unsafe_code, reason = "calls functions found by name")]

use super::super::Fault;
use crate::system_library::{SystemLibrary, functions};
use std::ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong, c_void};

/// Xlib's file name on every Linux.
const LIBRARY: &CStr = c"libX11.so.6";

/// One of Xlib's objects: an address only Xlib uses.
pub(super) type Handle = *mut c_void;

/// The number the X server knows a window, or a name of its own, by.
pub(super) type Id = c_ulong;

/// What the server calls when a request fails.
pub(super) type ErrorHandler = unsafe extern "C" fn(Handle, Handle) -> c_int;

/// How the screen stores a pixel, from `Visual` in `Xlib.h`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct Visual {
    /// Not used.
    extensions: *mut c_void,
    /// The server's number for it.
    id: Id,
    /// Which kind it is.
    class: c_int,
    /// Which bits of a pixel are red.
    pub(super) red: c_ulong,
    /// Which bits are green.
    pub(super) green: c_ulong,
    /// Which bits are blue.
    pub(super) blue: c_ulong,
    /// Not used.
    bits: c_int,
    /// Not used.
    entries: c_int,
}

/// Pixels to send to the server: `XImage`. [`Calls::init_image`] fills in `functions`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct Image {
    /// Pixels in a row.
    pub(super) width: c_int,
    /// Rows.
    pub(super) height: c_int,
    /// Pixels to skip in each row.
    pub(super) offset: c_int,
    /// 2, a whole number for each pixel.
    pub(super) format: c_int,
    /// The pixels.
    pub(super) data: *const c_void,
    /// 0, the lowest byte first, as every machine Baryon builds for stores a number.
    pub(super) byte_order: c_int,
    /// 32.
    pub(super) bitmap_unit: c_int,
    /// 0.
    pub(super) bitmap_order: c_int,
    /// 32: each row starts at a multiple of 32 bits.
    pub(super) pad: c_int,
    /// How many bits of a pixel hold colour.
    pub(super) depth: c_int,
    /// Bytes from one row to the next.
    pub(super) row_bytes: c_int,
    /// 32.
    pub(super) pixel_bits: c_int,
    /// Which bits are red.
    pub(super) red: c_ulong,
    /// Which bits are green.
    pub(super) green: c_ulong,
    /// Which bits are blue.
    pub(super) blue: c_ulong,
    /// Not used.
    pub(super) extra: *mut c_void,
    /// Xlib's functions for this format.
    pub(super) functions: [*const c_void; 6],
}

/// The beginning that every event shares: `XAnyEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Any {
    /// Which event it is.
    pub(super) kind: c_int,
    /// How many requests the server had handled.
    pub(super) serial: c_ulong,
    /// Whether another program sent it.
    pub(super) sent: c_int,
    /// The connection it came by.
    pub(super) display: Handle,
    /// The window it is for.
    pub(super) window: Id,
}

/// A key, a button, or the mouse moving, entering or leaving, which are laid out alike up to
/// what is read here: `XKeyEvent`, `XButtonEvent`, `XMotionEvent` and `XCrossingEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Pointer {
    /// What every event has.
    pub(super) any: Any,
    /// The screen's own window.
    root: Id,
    /// A window inside this one.
    child: Id,
    /// When, in milliseconds.
    pub(super) time: c_ulong,
    /// From the window's left edge.
    pub(super) x: c_int,
    /// From its top edge.
    pub(super) y: c_int,
    /// From the screen's left edge.
    root_x: c_int,
    /// From its top edge.
    root_y: c_int,
    /// The modifier keys and buttons that were down before it. Not for a mouse that enters or
    /// leaves.
    pub(super) state: c_uint,
    /// The key or button. Not for a mouse that moves, enters or leaves.
    pub(super) detail: c_uint,
}

/// A window's size, or the part of it to draw again: `XConfigureEvent`, whose window comes
/// twice, and `XExposeEvent`, which does not have [`Rectangle::again`] and is read as
/// [`Exposed`].
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Rectangle {
    /// What every event has.
    any: Any,
    /// The window again.
    again: Id,
    /// Its left edge.
    x: c_int,
    /// Its top edge.
    y: c_int,
    /// Its width.
    pub(super) width: c_int,
    /// Its height.
    pub(super) height: c_int,
}

/// A part of the window to draw again: `XExposeEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Exposed {
    /// What every event has.
    any: Any,
    /// Its left edge.
    pub(super) x: c_int,
    /// Its top edge.
    pub(super) y: c_int,
    /// Its width.
    pub(super) width: c_int,
    /// Its height.
    pub(super) height: c_int,
}

/// A message from the window manager or another program: `XClientMessageEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Message {
    /// What every event has.
    pub(super) any: Any,
    /// Which message.
    pub(super) kind: Id,
    /// How `data` is split: 32 for whole numbers.
    pub(super) format: c_int,
    /// What it says.
    pub(super) data: [c_long; 5],
}

/// A property that was written or deleted: `XPropertyEvent`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Property {
    /// What every event has.
    any: Any,
    /// Which property.
    pub(super) name: Id,
    /// When, in milliseconds.
    time: c_ulong,
    /// 0 for written, 1 for deleted.
    pub(super) state: c_int,
}

/// Another program asks for what this one copied: `XSelectionRequestEvent`, whose own window is
/// the one that copied.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Request {
    /// What every event has.
    any: Any,
    /// The window that wants it.
    pub(super) requester: Id,
    /// Which clipboard.
    pub(super) selection: Id,
    /// In what form.
    pub(super) form: Id,
    /// The property to put it in, or 0.
    pub(super) property: Id,
    /// When it was asked, in milliseconds.
    pub(super) time: c_ulong,
}

/// The answer to such a request: `XSelectionEvent`, whose own window is the one that asked.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Answer {
    /// What every event has.
    pub(super) any: Any,
    /// Which clipboard.
    pub(super) selection: Id,
    /// In what form.
    pub(super) form: Id,
    /// The property it is in, or 0 when there is no such thing.
    pub(super) property: Id,
    /// When it was asked, in milliseconds.
    pub(super) time: c_ulong,
}

/// An event of an extension of the server, whose data Xlib hands out by itself:
/// `XGenericEventCookie`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(super) struct Cookie {
    /// Which event it is: 35.
    kind: c_int,
    /// How many requests the server had handled.
    serial: c_ulong,
    /// Whether another program sent it.
    sent: c_int,
    /// The connection it came by.
    display: Handle,
    /// Which extension.
    pub(super) extension: c_int,
    /// Which event of the extension.
    pub(super) event: c_int,
    /// Xlib's number for the data.
    number: c_uint,
    /// The data, once Xlib has handed it out.
    pub(super) data: *const c_void,
}

/// Any event: `XEvent`.
#[repr(C)]
pub(super) union Report {
    /// Which event it is.
    pub(super) any: Any,
    /// A key, a button or the mouse.
    pub(super) pointer: Pointer,
    /// A new size.
    pub(super) size: Rectangle,
    /// A part to draw again.
    pub(super) exposed: Exposed,
    /// A message from the window manager.
    pub(super) message: Message,
    /// A property written or deleted.
    pub(super) property: Property,
    /// A program that wants what was copied.
    pub(super) request: Request,
    /// The answer to a request.
    pub(super) answer: Answer,
    /// An event of an extension.
    pub(super) cookie: Cookie,
    /// The room every event has.
    pub(super) room: [c_long; 24],
}

/// What Xlib calls when an input method ends by itself: `XIMCallback`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct DestroyCallback {
    /// Given to `call` as its second value.
    pub(super) data: Handle,
    /// Takes the method, `data`, and null.
    pub(super) call: unsafe extern "C" fn(Handle, Handle, Handle),
}

functions! {
    /// The functions of Xlib the windows call.
    Calls {
        /// Lets several threads use Xlib.
        start_threads: c"XInitThreads" => unsafe extern "C" fn() -> c_int,
        /// Connects to the screen that `DISPLAY` names.
        open_display: c"XOpenDisplay" => unsafe extern "C" fn(*const c_char) -> Handle,
        /// Disconnects, which also closes everything the connection made.
        close_display: c"XCloseDisplay" => unsafe extern "C" fn(Handle) -> c_int,
        /// Says what to call when a request fails, instead of ending the program.
        on_error: c"XSetErrorHandler" => unsafe extern "C" fn(ErrorHandler) -> *const c_void,
        /// The number of the screen to use.
        screen: c"XDefaultScreen" => unsafe extern "C" fn(Handle) -> c_int,
        /// The window behind every other.
        root: c"XRootWindow" => unsafe extern "C" fn(Handle, c_int) -> Id,
        /// How the screen stores a pixel.
        visual: c"XDefaultVisual" => unsafe extern "C" fn(Handle, c_int) -> *const Visual,
        /// How many bits of a pixel hold colour.
        depth: c"XDefaultDepth" => unsafe extern "C" fn(Handle, c_int) -> c_int,
        /// The settings to draw with.
        context: c"XDefaultGC" => unsafe extern "C" fn(Handle, c_int) -> Handle,
        /// The desktop's settings as text, or null.
        resources: c"XResourceManagerString" => unsafe extern "C" fn(Handle) -> *const c_char,
        /// Makes a window, not shown yet.
        create_window: c"XCreateSimpleWindow" =>
            unsafe extern "C" fn(
                Handle, Id, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong,
            ) -> Id,
        /// Says which events a window reports.
        select_input: c"XSelectInput" => unsafe extern "C" fn(Handle, Id, c_long) -> c_int,
        /// Shows a window.
        map: c"XMapWindow" => unsafe extern "C" fn(Handle, Id) -> c_int,
        /// Keeps what a window shows in place when its size changes, rather than clearing it.
        background: c"XSetWindowBackgroundPixmap" =>
            unsafe extern "C" fn(Handle, Id, Id) -> c_int,
        /// The number of a name.
        name: c"XInternAtom" => unsafe extern "C" fn(Handle, *const c_char, c_int) -> Id,
        /// Says which messages of the window manager a window takes.
        protocols: c"XSetWMProtocols" =>
            unsafe extern "C" fn(Handle, Id, *mut Id, c_int) -> c_int,
        /// Sets a property of a window, such as its title.
        change: c"XChangeProperty" =>
            unsafe extern "C" fn(
                Handle, Id, Id, Id, c_int, c_int, *const u8, c_int,
            ) -> c_int,
        /// Reads a property of a window, or a part of it, and may delete it.
        property: c"XGetWindowProperty" =>
            unsafe extern "C" fn(
                Handle, Id, Id, c_long, c_long, c_int, Id,
                *mut Id, *mut c_int, *mut c_ulong, *mut c_ulong, *mut *mut u8,
            ) -> c_int,
        /// Deletes a property of a window.
        delete_property: c"XDeleteProperty" => unsafe extern "C" fn(Handle, Id, Id) -> c_int,
        /// Frees what Xlib handed out.
        free: c"XFree" => unsafe extern "C" fn(Handle) -> c_int,
        /// Says that a window has what was copied last.
        own_selection: c"XSetSelectionOwner" =>
            unsafe extern "C" fn(Handle, Id, Id, c_ulong) -> c_int,
        /// Which window has what was copied last, or 0.
        selection_owner: c"XGetSelectionOwner" => unsafe extern "C" fn(Handle, Id) -> Id,
        /// Asks that window for it.
        convert: c"XConvertSelection" =>
            unsafe extern "C" fn(Handle, Id, Id, Id, Id, c_ulong) -> c_int,
        /// Sends an event to another program's window.
        send_event: c"XSendEvent" =>
            unsafe extern "C" fn(Handle, Id, c_int, c_long, *mut Report) -> c_int,
        /// Where a place in one window lies in another, and the child there.
        translate: c"XTranslateCoordinates" =>
            unsafe extern "C" fn(
                Handle, Id, Id, c_int, c_int, *mut c_int, *mut c_int, *mut Id,
            ) -> c_int,
        /// Makes a held key repeat without coming up each time.
        repeat: c"XkbSetDetectableAutoRepeat" =>
            unsafe extern "C" fn(Handle, c_int, *mut c_int) -> c_int,
        /// Says which settings for typing to use; an empty text takes the person's.
        modifiers: c"XSetLocaleModifiers" => unsafe extern "C" fn(*const c_char) -> *const c_char,
        /// Connects to what turns keys into text.
        open_method: c"XOpenIM" =>
            unsafe extern "C" fn(Handle, Handle, *const c_char, *const c_char) -> Handle,
        /// Sets something about it, as names with values.
        set_method: c"XSetIMValues" => unsafe extern "C" fn(Handle, ...) -> *const c_char,
        /// Disconnects from it.
        close_method: c"XCloseIM" => unsafe extern "C" fn(Handle) -> c_int,
        /// Makes it work for one window.
        create_context: c"XCreateIC" => unsafe extern "C" fn(Handle, ...) -> Handle,
        /// Ends that.
        destroy_context: c"XDestroyIC" => unsafe extern "C" fn(Handle),
        /// Tells it that the window has the keyboard.
        focus_context: c"XSetICFocus" => unsafe extern "C" fn(Handle),
        /// Tells it that the window has not.
        blur_context: c"XUnsetICFocus" => unsafe extern "C" fn(Handle),
        /// Whether an event was for it, and not for the program.
        filter: c"XFilterEvent" => unsafe extern "C" fn(*mut Report, Id) -> c_int,
        /// The text a key typed, in UTF-8.
        text: c"Xutf8LookupString" =>
            unsafe extern "C" fn(
                Handle, *mut Report, *mut u8, c_int, *mut Id, *mut c_int,
            ) -> c_int,
        /// The text and the symbol of a key by themselves, in Latin-1.
        plain_text: c"XLookupString" =>
            unsafe extern "C" fn(*mut Report, *mut c_char, c_int, *mut Id, Handle) -> c_int,
        /// The meaning of a key, by its place in the key's list.
        symbol: c"XLookupKeysym" => unsafe extern "C" fn(*mut Report, c_int) -> Id,
        /// The numbers of an extension of the server, its events and its errors, if it has it.
        extension: c"XQueryExtension" =>
            unsafe extern "C" fn(
                Handle, *const c_char, *mut c_int, *mut c_int, *mut c_int,
            ) -> c_int,
        /// Hands out the data of an extension's event, and gives whether there is any.
        event_data: c"XGetEventData" => unsafe extern "C" fn(Handle, *mut Report) -> c_int,
        /// Takes them back.
        free_event_data: c"XFreeEventData" => unsafe extern "C" fn(Handle, *mut Report),
        /// Sends what was asked, and gives how many events are waiting.
        pending: c"XPending" => unsafe extern "C" fn(Handle) -> c_int,
        /// Takes the next event.
        next: c"XNextEvent" => unsafe extern "C" fn(Handle, *mut Report) -> c_int,
        /// The file the connection is, to wait on.
        file: c"XConnectionNumber" => unsafe extern "C" fn(Handle) -> c_int,
        /// Sends what was asked.
        flush: c"XFlush" => unsafe extern "C" fn(Handle) -> c_int,
        /// Fills in the functions of an image.
        init_image: c"XInitImage" => unsafe extern "C" fn(*mut Image) -> c_int,
        /// Draws a part of an image in a window.
        put: c"XPutImage" =>
            unsafe extern "C" fn(
                Handle, Id, Handle, *mut Image, c_int, c_int, c_int, c_int, c_uint, c_uint,
            ) -> c_int,
    }
}

impl Calls {
    /// Opens Xlib and finds its functions.
    ///
    /// # Errors
    ///
    /// [`Fault::NoLibrary`] when the machine has no Xlib, or one without some function.
    pub(super) fn open() -> Result<Self, Fault> {
        let library = SystemLibrary::open(LIBRARY).ok_or(Fault::NoLibrary)?;
        // SAFETY: Xlib exports each of these with the type `Xlib.h` declares, copied above.
        unsafe { Self::find(|name| library.function(name)) }.map_err(|_| Fault::NoLibrary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    /// The places of the fields, as a C compiler gives them for `Xlib.h` on 64-bit Linux.
    #[test]
    fn values_are_laid_out_as_xlib_lays_them_out() {
        assert_eq!(size_of::<Report>(), 192);
        assert_eq!(size_of::<Image>(), 136);
        assert_eq!((offset_of!(Image, data), offset_of!(Image, red)), (16, 56));
        assert_eq!(offset_of!(Visual, red), 24);
        assert_eq!(offset_of!(Any, window), 32);
        assert_eq!(
            (offset_of!(Pointer, x), offset_of!(Pointer, state)),
            (64, 80)
        );
        assert_eq!(offset_of!(Rectangle, width), 56);
        assert_eq!(offset_of!(Exposed, x), 40);
        assert_eq!(
            (offset_of!(Message, kind), offset_of!(Message, data)),
            (40, 56)
        );
        assert_eq!(
            (offset_of!(Property, name), offset_of!(Property, state)),
            (40, 56)
        );
        assert_eq!(
            (offset_of!(Request, requester), offset_of!(Request, time)),
            (40, 72)
        );
        assert_eq!(
            (offset_of!(Answer, selection), offset_of!(Answer, property)),
            (40, 56)
        );
        assert_eq!(
            (offset_of!(Cookie, extension), offset_of!(Cookie, data)),
            (32, 48)
        );
    }
}
