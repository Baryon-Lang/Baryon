//! What the steps ask of the Mac itself: which windows there are, what they show, and input as if
//! from a person.

#![allow(unsafe_code, reason = "calls AppKit and Core Graphics")]

use std::ffi::{CStr, c_char, c_void};
use std::ptr::null_mut;

/// An object of Objective-C or Core Graphics.
pub(crate) type Handle = *mut c_void;

/// `CGPoint` and `CGSize`: two numbers in units of a design.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pair(pub(crate) f64, pub(crate) f64);

/// `CGRect`: a corner and a size.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rectangle(pub(crate) Pair, pub(crate) Pair);

/// `CGWindowListCreateImage`, whose arguments are a place, an option, a window's number and more
/// options.
type Photograph = unsafe extern "C" fn(Rectangle, u32, u32, u32) -> Handle;

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Handle;
    fn sel_registerName(name: *const c_char) -> Handle;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> Handle;
    fn objc_autoreleasePoolPop(pool: Handle);
    fn objc_allocateClassPair(base: Handle, name: *const c_char, room: usize) -> Handle;
    fn objc_registerClassPair(class: Handle);
    fn class_addMethod(
        class: Handle,
        name: Handle,
        function: *const c_void,
        kinds: *const c_char,
    ) -> bool;
    fn dlsym(library: Handle, name: *const c_char) -> *const c_void;
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGEventCreateMouseEvent(source: Handle, kind: u32, place: Pair, button: u32) -> Handle;
    fn CGEventCreateKeyboardEvent(source: Handle, key: u16, down: bool) -> Handle;
    fn CGEventCreateScrollWheelEvent2(
        source: Handle,
        unit: u32,
        wheels: u32,
        first: i32,
        second: i32,
        third: i32,
    ) -> Handle;
    fn CGEventSetFlags(event: Handle, flags: u64);
    fn CGEventPost(tap: u32, event: Handle);
    fn CFRelease(object: Handle);
}

/// Sends a message: `send!(object, c"name:", argument => type; answer)`. Whoever writes one makes
/// sure that the object is null or has the method, and that the types are the method's.
macro_rules! send {
    ($object:expr, $name:literal $(, $argument:expr => $type:ty)* ; $answer:ty) => {{
        // SAFETY: the name ends in a zero byte.
        let name = unsafe { sel_registerName($name.as_ptr()) };
        let function = objc_msgSend as unsafe extern "C" fn();
        // SAFETY: the function takes the arguments of the method it calls.
        let function = unsafe {
            std::mem::transmute::<
                unsafe extern "C" fn(),
                unsafe extern "C" fn(Handle, Handle $(, $type)*) -> $answer,
            >(function)
        };
        // SAFETY: the object is null or has the method, and the arguments are of its types.
        unsafe { function($object, name $(, $argument)*) }
    }};
}

/// The class `name`.
fn class(name: &CStr) -> Handle {
    // SAFETY: the name ends in a zero byte.
    unsafe { objc_getClass(name.as_ptr()) }
}

/// `text` as an object. It is never freed: this program ends soon.
fn object(text: &str) -> Handle {
    let new = send!(class(c"NSString"), c"alloc"; Handle);
    // 4 is UTF-8.
    send!(
        new, c"initWithBytes:length:encoding:",
        text.as_ptr() => *const u8, text.len() => usize, 4 => usize; Handle
    )
}

/// The program, as `AppKit` sees it.
fn application() -> Handle {
    send!(class(c"NSApplication"), c"sharedApplication"; Handle)
}

/// A window that the runtime opened, found by its title as `AppKit` has it.
#[derive(Clone, Copy)]
pub(crate) struct Found(Handle);

/// The windows named `title`, on the screen or not, with closed ones that something still keeps.
pub(crate) fn all(title: &str) -> Vec<Found> {
    // The list keeps every window in it until the pool ends.
    // SAFETY: the pool is ended below.
    let pool = unsafe { objc_autoreleasePoolPush() };
    let windows = send!(application(), c"windows"; Handle);
    let title = object(title);
    let found = (0..send!(windows, c"count"; usize))
        .map(|index| send!(windows, c"objectAtIndex:", index => usize; Handle))
        .filter(|&window| {
            let name = send!(window, c"title"; Handle);
            send!(name, c"isEqualToString:", title => Handle; bool)
        })
        .map(Found)
        .collect();
    // SAFETY: the pool is the last one started, and only addresses are kept.
    unsafe { objc_autoreleasePoolPop(pool) };
    found
}

/// The window named `title` that is on the screen, if there is one.
pub(crate) fn find(title: &str) -> Option<Found> {
    let shown = |window: &Found| send!(window.0, c"isVisible"; bool);
    all(title).into_iter().find(shown)
}

/// The name of the clipboard that [`Found::drop_files`] puts its files on.
const DRAGGED: &str = "Baryon drop";

/// The files that a made-up drag carries.
unsafe extern "C" fn carried(_drag: Handle, _name: Handle) -> Handle {
    send!(class(c"NSPasteboard"), c"pasteboardWithName:", object(DRAGGED) => Handle; Handle)
}

/// Where it is, in units from the bottom left of the window.
unsafe extern "C" fn carried_to(_drag: Handle, _name: Handle) -> Pair {
    Pair(30.0, 40.0)
}

/// The window it is over, the one that has the keyboard.
unsafe extern "C" fn carried_over(_drag: Handle, _name: Handle) -> Handle {
    send!(application(), c"keyWindow"; Handle)
}

/// A drag as the system describes one to a window.
fn drag() -> Handle {
    let name = c"BaryonTestDrag";
    if class(name).is_null() {
        // SAFETY: the base class exists, and the name ends in a zero byte and is new.
        let new = unsafe { objc_allocateClassPair(class(c"NSObject"), name.as_ptr(), 0) };
        for (method, function, kinds) in [
            (c"draggingPasteboard", carried as *const c_void, c"@@:"),
            (
                c"draggingLocation",
                carried_to as *const c_void,
                c"{CGPoint=dd}@:",
            ),
            (
                c"draggingDestinationWindow",
                carried_over as *const c_void,
                c"@@:",
            ),
        ] {
            // SAFETY: the name ends in a zero byte.
            let method = unsafe { sel_registerName(method.as_ptr()) };
            // SAFETY: the class is not ready yet, and the text describes the function's type.
            unsafe { class_addMethod(new, method, function, kinds.as_ptr()) };
        }
        // SAFETY: the class was started above and is made ready once.
        unsafe { objc_registerClassPair(new) };
    }
    send!(class(name), c"new"; Handle)
}

impl Found {
    /// Drops the files at `paths` on the window, which has the keyboard, 30 units from its left
    /// and 40 from its bottom, as the system tells it. Gives what it said it would do with them,
    /// 1 for a copy, and whether it took them.
    pub(crate) fn drop_files(self, paths: &[&str]) -> (usize, bool) {
        let drag = drag();
        let board = send!(drag, c"draggingPasteboard"; Handle);
        let files = send!(class(c"NSMutableArray"), c"array"; Handle);
        for path in paths {
            let file = send!(
                class(c"NSURL"), c"fileURLWithPath:", object(path) => Handle; Handle
            );
            send!(files, c"addObject:", file => Handle; ());
        }
        send!(board, c"clearContents"; isize);
        if paths.is_empty() {
            send!(
                board, c"setString:forType:",
                object("words") => Handle, object("public.utf8-plain-text") => Handle; bool
            );
        } else {
            send!(board, c"writeObjects:", files => Handle; bool);
        }
        let listener = send!(self.0, c"delegate"; Handle);
        let would = send!(listener, c"draggingEntered:", drag => Handle; usize);
        let took = send!(listener, c"performDragOperation:", drag => Handle; bool);
        (would, took)
    }

    /// Its number in the system's list of windows.
    fn number(self) -> i64 {
        send!(self.0, c"windowNumber"; i64)
    }

    /// Clicks its close button.
    pub(crate) fn click_close(self) {
        send!(self.0, c"performClose:", null_mut() => Handle; ());
    }

    /// Makes it `width` by `height` units inside.
    pub(crate) fn resize(self, width: f64, height: f64) {
        send!(self.0, c"setContentSize:", Pair(width, height) => Pair; ());
    }

    /// The place on the screen, in units from its top left, of the one that is (`x`, `y`) units
    /// from the top left inside the window.
    pub(crate) fn on_screen(self, x: f64, y: f64) -> Pair {
        let frame = send!(self.0, c"frame"; Rectangle);
        let inside = send!(self.0, c"contentRectForFrameRect:", frame => Rectangle; Rectangle);
        let screens = send!(class(c"NSScreen"), c"screens"; Handle);
        let first = send!(screens, c"firstObject"; Handle);
        let screen = send!(first, c"frame"; Rectangle);
        let top = inside.0.1 + inside.1.1;
        Pair(inside.0.0 + x, screen.1.1 - (top - y))
    }

    /// Puts a mouse event of `kind` into the program's queue, at (`x`, `y`) units from the top left
    /// inside, `height` being the units inside.
    pub(crate) fn mouse(self, kind: usize, x: f64, y: f64, height: f64) {
        let event = send!(
            class(c"NSEvent"),
            c"mouseEventWithType:location:modifierFlags:timestamp:windowNumber:context:\
              eventNumber:clickCount:pressure:",
            kind => usize, Pair(x, height - y) => Pair, 0 => usize, 0.0 => f64,
            self.number() => i64, null_mut() => Handle, 0 => i64, 1 => i64, 1.0 => f32;
            Handle
        );
        send!(application(), c"postEvent:atStart:", event => Handle, false => bool; ());
    }

    /// Puts the press and the release of the key numbered `key` into the program's queue, which
    /// types `text`, and `plain` without modifiers.
    pub(crate) fn key(self, key: u16, flags: usize, text: &str, plain: &str) {
        for kind in [10, 11] {
            let event = send!(
                class(c"NSEvent"),
                c"keyEventWithType:location:modifierFlags:timestamp:windowNumber:context:\
                  characters:charactersIgnoringModifiers:isARepeat:keyCode:",
                kind => usize, Pair(0.0, 0.0) => Pair, flags => usize, 0.0 => f64,
                self.number() => i64, null_mut() => Handle, object(text) => Handle,
                object(plain) => Handle, false => bool, key => u16; Handle
            );
            send!(application(), c"postEvent:atStart:", event => Handle, false => bool; ());
        }
    }

    /// What the screen shows of the window, or `None` when the system gives no picture.
    pub(crate) fn photograph(self) -> Option<Photo> {
        // Apple's newest headers leave the function out, but the system still has it.
        let everywhere = -2_isize as Handle;
        // SAFETY: the name ends in a zero byte, and -2 looks through every library loaded.
        let found = unsafe { dlsym(everywhere, c"CGWindowListCreateImage".as_ptr()) };
        if found.is_null() {
            return None;
        }
        // SAFETY: the function has this type in `CGWindow.h`.
        let function = unsafe { std::mem::transmute::<*const c_void, Photograph>(found) };
        let nowhere = Rectangle(Pair(f64::INFINITY, f64::INFINITY), Pair(0.0, 0.0));
        let number = u32::try_from(self.number()).ok()?;
        // 8 is this window alone; 1 leaves out its shadow and 8 takes every pixel.
        // SAFETY: the arguments are plain numbers.
        let image = unsafe { function(nowhere, 8, number, 1 | 8) };
        if image.is_null() {
            return None;
        }
        let new = send!(class(c"NSBitmapImageRep"), c"alloc"; Handle);
        let pixels = send!(new, c"initWithCGImage:", image => Handle; Handle);
        Some(Photo {
            pixels,
            width: send!(pixels, c"pixelsWide"; i64),
            height: send!(pixels, c"pixelsHigh"; i64),
        })
    }
}

/// A window as the screen shows it, its title bar included.
pub(crate) struct Photo {
    /// The `NSBitmapImageRep`.
    pixels: Handle,
    /// Its width in pixels.
    pub(crate) width: i64,
    /// Its height in pixels.
    pub(crate) height: i64,
}

impl Photo {
    /// The red, green and blue at the column `x` and the row `y`, from 0 to 1.
    pub(crate) fn color(&self, x: i64, y: i64) -> [f64; 3] {
        let color = send!(self.pixels, c"colorAtX:y:", x => i64, y => i64; Handle);
        let space = send!(class(c"NSColorSpace"), c"sRGBColorSpace"; Handle);
        let color = send!(color, c"colorUsingColorSpace:", space => Handle; Handle);
        if color.is_null() {
            return [-1.0; 3];
        }
        [
            send!(color, c"redComponent"; f64),
            send!(color, c"greenComponent"; f64),
            send!(color, c"blueComponent"; f64),
        ]
    }
}

/// Whether the system lets this program move the mouse and press keys.
pub(crate) fn may_send_input() -> bool {
    // SAFETY: the function takes nothing.
    unsafe { CGPreflightPostEventAccess() }
}

/// Sends `event` to the system as if from a person, and lets go of it.
fn post(event: Handle) {
    if event.is_null() {
        return;
    }
    // 0 is where the mouse and the keyboard themselves come in.
    // SAFETY: the event is a whole one that nothing else uses.
    unsafe { CGEventPost(0, event) };
    // SAFETY: the event was made by its caller and is not used again.
    unsafe { CFRelease(event) };
    std::thread::sleep(std::time::Duration::from_millis(50));
}

/// The real mouse does `kind` with `button`, 0 for the left one, at `place` on the screen.
pub(crate) fn real_mouse(kind: u32, place: Pair, button: u32) {
    // SAFETY: a null source is allowed, and the rest are plain numbers.
    post(unsafe { CGEventCreateMouseEvent(null_mut(), kind, place, button) });
}

/// The real wheel turns by `lines`, above 0 towards the start of a page.
pub(crate) fn real_wheel(lines: i32) {
    // SAFETY: a null source is allowed, and the rest are plain numbers; 1 counts in lines.
    post(unsafe { CGEventCreateScrollWheelEvent2(null_mut(), 1, 1, lines, 0, 0) });
}

/// The real key numbered `key` goes down and up with the modifiers `flags`.
pub(crate) fn real_key(key: u16, flags: u64) {
    for down in [true, false] {
        // SAFETY: a null source is allowed, and the rest are plain numbers.
        let event = unsafe { CGEventCreateKeyboardEvent(null_mut(), key, down) };
        if !event.is_null() {
            // SAFETY: the event was just made.
            unsafe { CGEventSetFlags(event, flags) };
        }
        post(event);
    }
}
