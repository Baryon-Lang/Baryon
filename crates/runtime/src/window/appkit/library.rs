//! Talking to `AppKit`: Objective-C's runtime, which delivers messages, and the few C functions
//! of Core Graphics that make a picture.
//!
//! A message is a method called by name. [`send`] writes one out: the object, the method's name
//! with its colons, each argument with its type, and the type of the answer. The types are the
//! ones Apple's documentation gives for the method, on a 64-bit ARM Mac, the only kind Baryon
//! builds for: there every message goes through one function, whatever it returns.

#![allow(unsafe_code, reason = "calls functions found by name")]

use super::super::Fault;
use crate::system_library::{SystemLibrary, functions};
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null_mut;

/// Objective-C's runtime.
const RUNTIME: &CStr = c"/usr/lib/libobjc.A.dylib";
/// `AppKit`, which loads everything it needs, Core Graphics and Core Foundation included.
const APPKIT: &CStr = c"/System/Library/Frameworks/AppKit.framework/AppKit";

/// An object of Objective-C or Core Foundation, or a class: an address only the system uses.
pub(super) type Handle = *mut c_void;

/// The runtime's unique address for the name of a method.
pub(super) type Selector = *const c_void;

/// `CGPoint`: a place in units of a design, from the bottom left.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Point {
    /// To the right.
    pub(super) x: f64,
    /// Upwards.
    pub(super) y: f64,
}

/// `CGRect`: a rectangle in units of a design.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rectangle {
    /// Its bottom left corner.
    pub(super) origin: Point,
    /// Its width.
    pub(super) width: f64,
    /// Its height.
    pub(super) height: f64,
}

functions! {
    /// The functions of Objective-C's runtime.
    Runtime {
        /// The class of a name, or null.
        class: c"objc_getClass" => unsafe extern "C" fn(*const c_char) -> Handle,
        /// The address of a method's name.
        selector: c"sel_registerName" => unsafe extern "C" fn(*const c_char) -> Selector,
        /// Starts collecting the objects that methods hand out.
        push: c"objc_autoreleasePoolPush" => unsafe extern "C" fn() -> Handle,
        /// Frees the ones collected since.
        pop: c"objc_autoreleasePoolPop" => unsafe extern "C" fn(Handle),
        /// Starts a new class.
        new_class: c"objc_allocateClassPair" =>
            unsafe extern "C" fn(Handle, *const c_char, usize) -> Handle,
        /// Gives a new class a method.
        add_method: c"class_addMethod" =>
            unsafe extern "C" fn(Handle, Selector, *const c_void, *const c_char) -> bool,
        /// Makes a new class ready.
        register: c"objc_registerClassPair" => unsafe extern "C" fn(Handle),
    }
}

functions! {
    /// The functions of Core Graphics and Core Foundation.
    Graphics {
        /// What the person's session has, or null when the program has no screen.
        session: c"CGSessionCopyCurrentDictionary" => unsafe extern "C" fn() -> Handle,
        /// Copies bytes into an object.
        data: c"CFDataCreate" => unsafe extern "C" fn(Handle, *const u8, isize) -> Handle,
        /// Lets an image read such an object.
        provider: c"CGDataProviderCreateWithCFData" => unsafe extern "C" fn(Handle) -> Handle,
        /// Makes an image.
        image: c"CGImageCreate" =>
            unsafe extern "C" fn(
                usize, usize, usize, usize, usize, Handle, u32, Handle, *const f64, bool, i32,
            ) -> Handle,
        /// Lets go of an object that a function here made.
        release: c"CFRelease" => unsafe extern "C" fn(Handle),
    }
}

/// Sends a message: `send!(calls, object, c"name:", argument => type; answer)`. A null object
/// answers 0.
///
/// Whoever writes one makes sure that the object has the method, that the types are its own, and
/// that every object it is given is still there. That is the promise each `SAFETY` below rests
/// on, since the compiler checks none of it.
macro_rules! send {
    ($calls:expr, $object:expr, $name:literal
        $(, $argument:expr => $type:ty)* ; $answer:ty) => {{
        let calls: &$crate::window::appkit::library::Calls = $calls;
        let name = calls.selector($name);
        // SAFETY: `objc_msgSend` takes the arguments of the method it calls and gives its
        // answer, and the types written are the method's.
        let function = unsafe {
            std::mem::transmute::<
                *const std::ffi::c_void,
                unsafe extern "C" fn(
                    $crate::window::appkit::library::Handle,
                    $crate::window::appkit::library::Selector
                    $(, $type)*
                ) -> $answer,
            >(calls.send)
        };
        // SAFETY: the object is null or has the method, and the arguments are of its types.
        unsafe { function($object, name $(, $argument)*) }
    }};
}

/// Everything the windows call.
pub(super) struct Calls {
    /// Objective-C's runtime.
    pub(super) runtime: Runtime,
    /// Core Graphics and Core Foundation.
    pub(super) graphics: Graphics,
    /// `objc_msgSend`, whose type is that of the method it calls.
    pub(super) send: *const c_void,
    /// The way of waiting for events that a program without a menu open uses.
    pub(super) mode: Handle,
}

impl Calls {
    /// Opens the system's libraries and finds the functions.
    ///
    /// # Errors
    ///
    /// [`Fault::NoLibrary`] when one is missing, and [`Fault::NoScreen`] when no one is logged in
    /// to a screen, as over a remote shell.
    pub(super) fn open() -> Result<Self, Fault> {
        let objective = SystemLibrary::open(RUNTIME).ok_or(Fault::NoLibrary)?;
        let kit = SystemLibrary::open(APPKIT).ok_or(Fault::NoLibrary)?;
        // SAFETY: the runtime exports each of these with the type `objc/runtime.h` declares.
        let runtime = unsafe { Runtime::find(|name| objective.function(name)) }
            .map_err(|_| Fault::NoLibrary)?;
        // SAFETY: the frameworks export each of these with the type their headers declare, and
        // `dlsym` looks through the libraries that `AppKit` loads.
        let graphics =
            unsafe { Graphics::find(|name| kit.function(name)) }.map_err(|_| Fault::NoLibrary)?;
        let send = objective.function(c"objc_msgSend");
        let mode = kit.function(c"NSDefaultRunLoopMode").cast::<Handle>();
        // SAFETY: `AppKit` exports a constant that holds the address of a text.
        let mode = unsafe { mode.as_ref() }.copied().unwrap_or(null_mut());
        if send.is_null() || mode.is_null() {
            return Err(Fault::NoLibrary);
        }
        // SAFETY: the function takes nothing and gives an object to let go of, or null.
        let session = unsafe { (graphics.session)() };
        if session.is_null() {
            return Err(Fault::NoScreen);
        }
        // SAFETY: the object was just made, and nothing else uses it.
        unsafe { (graphics.release)(session) };
        Ok(Self {
            runtime,
            graphics,
            send,
            mode,
        })
    }

    /// The class `name`, or null, which answers 0 to every message.
    pub(super) fn class(&self, name: &CStr) -> Handle {
        // SAFETY: the name ends in a zero byte.
        unsafe { (self.runtime.class)(name.as_ptr()) }
    }

    /// The address of the method name `name`.
    pub(super) fn selector(&self, name: &CStr) -> Selector {
        // SAFETY: the name ends in a zero byte.
        unsafe { (self.runtime.selector)(name.as_ptr()) }
    }

    /// Runs `work` and then frees the objects that methods handed out during it, which would
    /// otherwise pile up in a program with no `AppKit` loop of its own.
    pub(super) fn pooled<T>(&self, work: impl FnOnce() -> T) -> T {
        // SAFETY: each pool started is ended below, in order.
        let pool = unsafe { (self.runtime.push)() };
        let result = work();
        // SAFETY: the pool is the last one started, and `work` keeps no object it was handed.
        unsafe { (self.runtime.pop)(pool) };
        result
    }

    /// `text` as an object, which the pool frees.
    pub(super) fn text(&self, text: &str) -> Handle {
        let new = send!(self, self.class(c"NSString"), c"alloc"; Handle);
        // 4 is UTF-8.
        let new = send!(
            self, new, c"initWithBytes:length:encoding:",
            text.as_ptr() => *const u8, text.len() => usize, 4 => usize; Handle
        );
        send!(self, new, c"autorelease"; Handle)
    }
}

pub(super) use send;
