//! The function compiled code calls for a format specification that the program made as it ran
//! (roadmap 1.7.75).

use super::string_methods::text;
use crate::format::FormatSpec;
use crate::format::parsing::{Class, parse};
use crate::location::Location;
use crate::panic::{Failure, panic};

/// Reads the format specification at `text` for a value of the class `class`, 0 for an integer,
/// 1 for a float, 2 for a `bool`, 3 for a complex number and 4 for a `str`, and writes its parts
/// to `spec`, for the function that appends the value.
///
/// # Panics
///
/// Ends the program with a panic at `location` when the text is not a specification, or holds a
/// part a value of the class does not take, where Python raises `ValueError`.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0; `spec` points to writable
/// memory for a [`FormatSpec`]; and `location` is null or points to a valid [`Location`] that
/// lives as long as the program.
///
/// # Example
///
/// ```
/// use runtime::{FormatSpec, baryon_rt_format_spec};
///
/// let written = ">10.3f";
/// let mut spec = FormatSpec::DEFAULT;
/// // SAFETY: the pointers are the constant's and the variable's.
/// unsafe {
///     baryon_rt_format_spec(written.as_ptr(), written.len(), 1, &raw mut spec, std::ptr::null());
/// }
/// assert_eq!((spec.align, spec.width, spec.precision), (b'>', 10, 3));
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_format_spec(
    text: *const u8,
    length: usize,
    class: u8,
    spec: *mut FormatSpec,
    location: *const Location,
) {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    let written = unsafe { self::text(text, length) };
    match parse(written, Class::from_code(class)) {
        // SAFETY: the caller guarantees `spec` points to writable memory for one.
        Ok(parts) => unsafe { spec.write(parts) },
        // SAFETY: the caller's promise about `location`, passed on.
        Err(message) => panic(Failure::Message(&message), unsafe {
            super::location(location)
        }),
    }
}
