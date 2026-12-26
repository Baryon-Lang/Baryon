//! Opening a library of the operating system while a program runs, and finding its functions by
//! name (decision 0089).
//!
//! Nothing here is linked, so a compiled program starts on a machine without the library, and
//! the feature that needs it says what is missing. The GPU code opens the Vulkan loader this way
//! and the window code opens Xlib or `AppKit`.
//!
//! A library stays open until the program ends: its functions are handed out as plain function
//! pointers, which closing it would leave pointing at nothing.

#![allow(unsafe_code, reason = "opens libraries of the system by name")]

use std::ffi::{CStr, c_char, c_void};
use std::ptr::NonNull;

unsafe extern "C" {
    /// `dlopen(3)`: opens a shared library.
    fn dlopen(name: *const c_char, flags: i32) -> *mut c_void;
    /// `dlsym(3)`: finds a function in one.
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// `RTLD_NOW`, the same on Linux and macOS: find every function the library needs at once.
const NOW: i32 = 2;

/// An open library of the system.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SystemLibrary(NonNull<c_void>);

impl SystemLibrary {
    /// Opens the library with the file name `name`, or gives `None` when the machine has none.
    /// Opening one that is open already costs a look-up and gives the same library.
    pub(crate) fn open(name: &'static CStr) -> Option<Self> {
        // SAFETY: the name ends in a zero byte. Opening a library runs its own start-up code,
        // which any program that uses the system's libraries trusts.
        NonNull::new(unsafe { dlopen(name.as_ptr(), NOW) }).map(Self)
    }

    /// The address of the function `name`, or null when the library has none.
    pub(crate) fn function(self, name: &CStr) -> *const c_void {
        // SAFETY: the library is open, since nothing closes one, and the name ends in a zero
        // byte.
        unsafe { dlsym(self.0.as_ptr(), name.as_ptr()) }
    }
}

/// Declares a structure of a library's functions, each found by its name. Its `find` gives the
/// structure, or the name of the first function the library does not have.
macro_rules! functions {
    (
        $(#[$outer:meta])*
        $name:ident {
            $($(#[$inner:meta])* $field:ident: $symbol:literal => $ty:ty,)*
        }
    ) => {
        $(#[$outer])*
        pub(super) struct $name {
            $($(#[$inner])* pub(super) $field: $ty,)*
        }

        impl $name {
            /// Finds every function with `find`.
            ///
            /// # Errors
            ///
            /// The name of a function that `find` does not know.
            ///
            /// # Safety
            ///
            /// `find` gives null, or a function its argument names that has the type declared.
            pub(super) unsafe fn find(
                find: impl Fn(&std::ffi::CStr) -> *const std::ffi::c_void,
            ) -> Result<Self, &'static std::ffi::CStr> {
                Ok(Self {
                    $($field: {
                        let function = find($symbol);
                        if function.is_null() {
                            return Err($symbol);
                        }
                        // SAFETY: the function is not null, and the caller guarantees that it
                        // has this type.
                        unsafe {
                            std::mem::transmute::<*const std::ffi::c_void, $ty>(function)
                        }
                    },)*
                })
            }
        }
    };
}

pub(crate) use functions;

#[cfg(test)]
mod tests {
    use super::*;

    /// A library that no machine has is `None`, and a function no library has is null.
    #[test]
    fn what_is_missing_is_said() {
        assert!(SystemLibrary::open(c"libbaryon-has-no-such-library.so").is_none());
        #[cfg(target_os = "linux")]
        {
            let c = SystemLibrary::open(c"libc.so.6").map(|library| {
                let known = library.function(c"strlen").is_null();
                (
                    known,
                    library.function(c"baryon_no_such_function").is_null(),
                )
            });
            assert_eq!(c, Some((false, true)));
        }
    }
}
