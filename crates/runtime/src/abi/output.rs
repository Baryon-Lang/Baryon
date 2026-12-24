//! The functions compiled code calls for `print`, one per kind of value (the `print` module).
//!
//! Each takes the stream first: 2 writes to standard error, anything else, 1 by convention, to
//! standard output. A narrower integer is widened before the call: signed types to `i64`,
//! unsigned ones to `u64`. `print(a, b)` with an `i32` and an `f64` compiles to these calls:
//!
//! ```
//! use runtime::{baryon_rt_print_f64, baryon_rt_print_i64, baryon_rt_print_str};
//!
//! // SAFETY: each pointer and length is a string constant's.
//! unsafe {
//!     baryon_rt_print_i64(1, 7);
//!     baryon_rt_print_str(1, " ".as_ptr(), 1);
//!     baryon_rt_print_f64(1, 0.5);
//!     baryon_rt_print_str(1, "\n".as_ptr(), 1);
//! }
//! ```
//!
//! That prints `7 0.5`.

use crate::paths::missing_note;
use crate::print;
use crate::shortest::shortest;

/// Prints a signed integer in decimal, as Python does: `-12`.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_print_i64(1, -12);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_print_i64(stream: i32, value: i64) {
    print::write(stream, &value.to_string());
}

/// Prints an unsigned integer in decimal, as Python does: `18446744073709551615`.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_print_u64(1, u64::MAX);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_print_u64(stream: i32, value: u64) {
    print::write(stream, &value.to_string());
}

/// Prints an `f64` as Python's `repr` writes a float: `0.1`, `2.0`, `1e+16`, `nan`.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_print_f64(1, 0.1 + 0.2); // 0.30000000000000004
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_print_f64(stream: i32, value: f64) {
    print::write(stream, &print::float(&shortest(value)));
}

/// Prints an `f32` with the fewest digits that read back as the same `f32`, placed as `NumPy`'s
/// `str` of a `float32` places them: `0.1`, not the `0.10000000149011612` of the same value
/// widened, and `1.234567e+06` from `1e6` up and below `1e-4`.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_print_f32(1, 0.1);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_print_f32(stream: i32, value: f32) {
    print::write(stream, &print::float32(value, &shortest(value)));
}

/// Prints a `bool` as Python does: `True` or `False`.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_print_bool(1, true);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_print_bool(stream: i32, value: bool) {
    print::write(stream, print::bool(value));
}

/// Prints `length` bytes of UTF-8 text at `text` as Python's `repr` writes a `str`: quoted, with
/// the quote, the backslash and control characters escaped, as `'it\\'s'`. A `str` inside a
/// printed tuple or struct, and a field of the report of an error that ends `main`, is written
/// this way, so a field holding `", b=1"` cannot be mistaken for another field. Bytes that are not UTF-8, which only a compiler bug passes,
/// print as replacement characters.
///
/// # Safety
///
/// `text` points to `length` readable bytes.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_print_str_quoted;
///
/// let name = "pressure";
/// // SAFETY: the pointer and length are the constant's. Prints `'pressure'`.
/// unsafe { baryon_rt_print_str_quoted(2, name.as_ptr(), name.len()) }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_print_str_quoted(stream: i32, text: *const u8, length: usize) {
    // SAFETY: the caller guarantees `text` points to `length` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(text, length) };
    print::write(stream, &print::quoted(&String::from_utf8_lossy(bytes)));
}

/// Prints `length` bytes of UTF-8 text at `text` as they are: a `str` argument, and the space
/// between arguments and the line end that compiled code writes itself. Bytes that are not UTF-8,
/// which only a compiler bug passes, print as replacement characters.
///
/// # Safety
///
/// `text` points to `length` readable bytes.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_print_str;
///
/// let line = "converged\n";
/// // SAFETY: the pointer and length are the constant's.
/// unsafe { baryon_rt_print_str(1, line.as_ptr(), line.len()) }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_print_str(stream: i32, text: *const u8, length: usize) {
    // SAFETY: the caller guarantees `text` points to `length` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(text, length) };
    print::write(stream, &String::from_utf8_lossy(bytes));
}

/// Prints a second line about an `OSError` that ended the program, to standard error: which folder
/// was looked in when `errno` says that nothing is at the `length` bytes of UTF-8 at `path`, or
/// which folder of that path is missing. Prints nothing for any other error, or for a file missing
/// from a folder named from the root.
///
/// # Safety
///
/// `path` points to `length` readable bytes.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_print_missing_file;
///
/// let path = "night/sky.fits";
/// // SAFETY: the pointer and length are the constant's.
/// unsafe { baryon_rt_print_missing_file(2, path.as_ptr(), path.len()) }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_print_missing_file(errno: i32, path: *const u8, length: usize) {
    // SAFETY: the caller guarantees `path` points to `length` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(path, length) };
    if let Some(note) = missing_note(errno, &String::from_utf8_lossy(bytes)) {
        print::write(2, &format!("  = note: {note}\n"));
    }
}

/// Writes out what `print` left in standard output's buffer, a line not yet ended, as
/// `print("done", end="")` leaves. The C `main` calls it before it returns, since a program's
/// exit from C does not run Rust's clean-up, which would otherwise write it.
///
/// # Example
///
/// ```
/// use runtime::{baryon_rt_flush, baryon_rt_print_str};
///
/// let text = "no line end";
/// // SAFETY: the pointer and length are the constant's.
/// unsafe { baryon_rt_print_str(1, text.as_ptr(), text.len()) };
/// baryon_rt_flush();
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_flush() {
    print::flush();
}
