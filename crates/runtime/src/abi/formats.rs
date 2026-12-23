//! The functions compiled code calls for a format specification that the program made as it ran
//! (roadmap 1.7.75): [`baryon_rt_format_spec`] reads one from its text, and
//! [`baryon_rt_format_filled`] checks one whose width or precision alone is a value of the
//! program's, `f"{x:{width}.{digits}f}"`, which needs no text.

use super::string_methods::text;
use crate::format::FormatSpec;
use crate::format::parsing::{Class, filled, parse};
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

/// A format specification whose parts the compiler read, but for the width, the precision or both,
/// which are numbers the program computed.
///
/// # Example
///
/// `f"{x:>{w}.3f}"` with `w` 10:
///
/// ```
/// use runtime::{FilledSpec, FormatSpec};
///
/// let parts = FormatSpec { align: b'>', width: 10, precision: 3, ..FormatSpec::DEFAULT };
/// let spec = FilledSpec { parts, computed: FilledSpec::WIDTH };
/// assert_eq!(spec.computed & FilledSpec::PRECISION, 0);
/// ```
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FilledSpec {
    /// The parts, with the computed numbers in place.
    pub parts: FormatSpec,
    /// Which numbers were computed: [`WIDTH`](Self::WIDTH), [`PRECISION`](Self::PRECISION) or
    /// their sum.
    pub computed: u8,
}

impl FilledSpec {
    /// The bit of `computed` for the width.
    pub const WIDTH: u8 = 1;
    /// The bit of `computed` for the precision.
    pub const PRECISION: u8 = 2;
}

/// Checks the computed numbers of `spec`, for a value of the class `class`, as
/// [`baryon_rt_format_spec`] numbers them, and leaves in its `parts` what the text with those
/// numbers in it would mean, for the function that appends the value.
///
/// Cost: a few comparisons, so `f"{x:{width}}"` costs what `f"{x:10}"` does.
///
/// # Panics
///
/// Ends the program with a panic at `location` when the text would not be a specification, as with
/// a negative precision, where Python raises `ValueError`.
///
/// # Safety
///
/// `spec` points to a [`FilledSpec`] that nothing else uses, and `location` is null or points to a
/// valid [`Location`] that lives as long as the program.
///
/// # Example
///
/// ```
/// use runtime::{FilledSpec, FormatSpec, baryon_rt_format_filled};
///
/// let parts = FormatSpec { width: 0, ..FormatSpec::DEFAULT };
/// let mut spec = FilledSpec { parts, computed: FilledSpec::WIDTH };
/// // SAFETY: the pointer is the variable's.
/// unsafe { baryon_rt_format_filled(&raw mut spec, 1, std::ptr::null()) };
/// assert_eq!(spec.parts.width, -1); // `f"{x:{0}}"` has no width, as `f"{x:0}"` has none
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_format_filled(
    spec: *mut FilledSpec,
    class: u8,
    location: *const Location,
) {
    // SAFETY: the caller guarantees `spec` points to a `FilledSpec` that is only ours.
    let spec = unsafe { &mut *spec };
    let width = spec.computed & FilledSpec::WIDTH != 0;
    let precision = spec.computed & FilledSpec::PRECISION != 0;
    if let Err(message) = filled(&mut spec.parts, (width, precision), Class::from_code(class)) {
        // SAFETY: the caller's promise about `location`, passed on.
        panic(Failure::Message(&message), unsafe {
            super::location(location)
        });
    }
}
