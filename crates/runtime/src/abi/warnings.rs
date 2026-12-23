//! The functions compiled code calls for the `warnings` module (decision 0082): issue a
//! warning, add a filter, remove every filter, and save and restore the filters around a
//! `catch_warnings` block. The logic lives in [`crate::warnings`]; these wrappers read the
//! pointers compiled code passes.
//!
//! A `str` reaches each as the address of its UTF-8 bytes and their count, with the static flag
//! of decision 0022 already masked off. A category is its qualified name, such as
//! `erfa.ErfaWarning` or `UserWarning`, or empty for `Warning`, which matches every category.

use super::strings::text;
use super::text::{OwnedText, owned};
use crate::Location;
use crate::panic::{Failure, panic};
use crate::warnings::{Action, Filter, Message, bare, warn, with_log, with_state};

/// Where a warning compiled code passed no location is blamed.
static UNKNOWN: Location = Location::new("<unknown>", 0, 0);

/// Issues a warning: `warnings.warn(message, category)` blamed on `location`, the place of the
/// call. The calling thread's filters decide whether it is shown on standard error, once or
/// every time, ignored, or turned into a panic.
///
/// # Safety
///
/// `message` points to `message_length` bytes of UTF-8 and `category` to `category_length`, or
/// the length is 0; `location` is null or points to a valid [`Location`] that lives as long as
/// the program.
///
/// # Example
///
/// ```
/// use runtime::{Location, baryon_rt_warn};
///
/// static HERE: Location = Location::new("orbit.byn", 12, 5);
/// let (message, category) = ("dubious year", "erfa.ErfaWarning");
/// // SAFETY: the texts and the location are constants that live as long as the program.
/// // Prints "orbit.byn:12: ErfaWarning: dubious year" to standard error.
/// unsafe {
///     baryon_rt_warn(message.as_ptr(), message.len(), category.as_ptr(), category.len(), &HERE)
/// };
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_warn(
    message: *const u8,
    message_length: usize,
    category: *const u8,
    category_length: usize,
    location: *const Location,
) {
    // SAFETY: the caller guarantees UTF-8 text at `message` for its length.
    let message = unsafe { text(message, message_length) };
    // SAFETY: the caller guarantees UTF-8 text at `category` for its length.
    let category = unsafe { text(category, category_length) };
    // SAFETY: the caller's promise about `location`, passed on.
    let location = unsafe { super::location(location) }.unwrap_or(&UNKNOWN);
    warn(Message::Plain(message), category, location);
}

/// Issues a standard-library warning about one of many values, whose text is `before`, the
/// number of values, then `after`. It is [`baryon_rt_warn`] with the number 1, but the issues
/// in one `prange` loop are added up and shown as one warning when the loop ends, as a Python
/// library warns once for an array (decision 0082, rule 8).
///
/// # Safety
///
/// `before`, `after` and `category` each point to their length of UTF-8 bytes, or the length
/// is 0; `location` is as [`baryon_rt_warn`] requires.
///
/// # Example
///
/// ```
/// use runtime::{Location, baryon_rt_warn_counted};
///
/// static HERE: Location = Location::new("<std>/erfa_common.byn", 90, 5);
/// let (before, after) = ("ERFA function \"dat\" yielded ", " of \"dubious year (Note 1)\"");
/// let category = "erfa.ErfaWarning";
/// // SAFETY: the texts and the location are constants that live as long as the program.
/// unsafe {
///     baryon_rt_warn_counted(
///         before.as_ptr(), before.len(), after.as_ptr(), after.len(), category.as_ptr(),
///         category.len(), &HERE,
///     )
/// };
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_warn_counted(
    before: *const u8,
    before_length: usize,
    after: *const u8,
    after_length: usize,
    category: *const u8,
    category_length: usize,
    location: *const Location,
) {
    // SAFETY: the caller guarantees UTF-8 text at `before` for its length.
    let before = unsafe { text(before, before_length) };
    // SAFETY: the caller guarantees UTF-8 text at `after` for its length.
    let after = unsafe { text(after, after_length) };
    // SAFETY: the caller guarantees UTF-8 text at `category` for its length.
    let category = unsafe { text(category, category_length) };
    // SAFETY: the caller's promise about `location`, passed on.
    let location = unsafe { super::location(location) }.unwrap_or(&UNKNOWN);
    warn(Message::Counted { before, after }, category, location);
}

/// Adds a warnings filter, as `warnings.filterwarnings(action, message, category, module,
/// lineno, append)` does; `warnings.simplefilter` passes empty `message` and `module`. The
/// filter goes first, or last when `append` is set. An `action` Python does not know panics
/// with Python's message, `invalid action: 'shout'`, blamed on `location`, and so does a negative
/// `line`, `lineno must be an int >= 0`.
///
/// # Safety
///
/// Each text pointer points to its length of UTF-8 bytes, or the length is 0; `location` is
/// null or points to a valid [`Location`] that lives as long as the program.
///
/// # Example
///
/// ```
/// use runtime::{Location, baryon_rt_warnings_filter};
///
/// static HERE: Location = Location::new("orbit.byn", 3, 1);
/// let (action, category) = ("ignore", "erfa.ErfaWarning");
/// // SAFETY: the texts and the location are constants that live as long as the program.
/// unsafe {
///     baryon_rt_warnings_filter(
///         action.as_ptr(), action.len(), "".as_ptr(), 0, category.as_ptr(), category.len(),
///         "".as_ptr(), 0, 0, false, &HERE,
///     )
/// };
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[allow(
    clippy::too_many_arguments,
    reason = "four texts, each a pointer and a length"
)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_warnings_filter(
    action: *const u8,
    action_length: usize,
    message: *const u8,
    message_length: usize,
    category: *const u8,
    category_length: usize,
    module: *const u8,
    module_length: usize,
    line: i64,
    append: bool,
    location: *const Location,
) {
    // SAFETY: the caller guarantees UTF-8 text at `action` for its length.
    let action = unsafe { text(action, action_length) };
    // SAFETY: the caller guarantees UTF-8 text at `message` for its length.
    let message = unsafe { text(message, message_length) };
    // SAFETY: the caller guarantees UTF-8 text at `category` for its length.
    let category = unsafe { text(category, category_length) };
    // SAFETY: the caller guarantees UTF-8 text at `module` for its length.
    let module = unsafe { text(module, module_length) };
    let Some(action) = Action::named(action) else {
        // SAFETY: the caller's promise about `location`, passed on.
        let location = unsafe { super::location(location) };
        panic(
            Failure::Message(&format!("invalid action: '{action}'")),
            location,
        );
    };
    let Ok(line) = u64::try_from(line) else {
        // SAFETY: the caller's promise about `location`, passed on.
        let location = unsafe { super::location(location) };
        panic(Failure::Message("lineno must be an int >= 0"), location);
    };
    let filter = Filter {
        action,
        message: message.to_lowercase(),
        category: category.to_owned(),
        module: module.to_owned(),
        whole_module: false,
        line,
    };
    with_state(|state| state.add(filter, append));
}

/// Removes every warnings filter, the defaults included, as `warnings.resetwarnings()` does.
///
/// # Example
///
/// ```
/// runtime::baryon_rt_warnings_reset();
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_reset() {
    with_state(crate::warnings::State::reset);
}

/// Saves the calling thread's warnings filters as a `catch_warnings` block begins, and gives
/// the number that [`baryon_rt_warnings_restore`] takes back when it ends.
///
/// # Example
///
/// ```
/// let depth = runtime::baryon_rt_warnings_save();
/// runtime::baryon_rt_warnings_reset();
/// runtime::baryon_rt_warnings_restore(depth);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_save() -> i64 {
    i64::try_from(with_state(crate::warnings::State::save)).unwrap_or(i64::MAX)
}

/// Puts back the filters the `catch_warnings` block numbered `depth` saved, as the block ends
/// on any way out. A number no open block has changes nothing.
///
/// # Example
///
/// See [`baryon_rt_warnings_save`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_restore(depth: i64) {
    if let Ok(depth) = usize::try_from(depth) {
        with_state(|state| state.restore(depth));
    }
}

/// Starts recording, as `catch_warnings(record=True)` does after
/// [`baryon_rt_warnings_save`]: until that block's [`baryon_rt_warnings_restore`], warnings the
/// filters would show go to a new log instead of standard error. Gives the log's number, which
/// the other `record` functions read and [`baryon_rt_warnings_close`] frees.
///
/// # Example
///
/// ```
/// let depth = runtime::baryon_rt_warnings_save();
/// let log = runtime::baryon_rt_warnings_record();
/// runtime::baryon_rt_warnings_restore(depth);
/// assert_eq!(runtime::baryon_rt_warnings_recorded(log), 0);
/// runtime::baryon_rt_warnings_close(log);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_record() -> i64 {
    i64::try_from(with_state(crate::warnings::State::start_log)).unwrap_or(i64::MAX)
}

/// How many warnings the log numbered `log` holds: 0 for a log that is closed or was never
/// started.
///
/// # Example
///
/// See [`baryon_rt_warnings_record`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_recorded(log: i64) -> i64 {
    let count = with_log(index(log), <[_]>::len);
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// Writes one text of the warning numbered `position` in the log numbered `log` to `out`, a
/// new `str` the caller owns: `field` 0 is its message, 1 its category's class name and 2 its
/// file. A warning the log does not hold, or another `field`, gives `""`; the library asks
/// [`baryon_rt_warnings_recorded`] first, so it never does.
///
/// # Safety
///
/// `out` must be valid for a write of one `OwnedText`.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_warnings_record_text(
    log: i64,
    position: i64,
    field: i64,
    out: *mut OwnedText,
) {
    let found = with_log(index(log), |records| {
        records
            .get(index(position))
            .map(|record| match field {
                0 => record.message.clone(),
                1 => bare(&record.category).to_owned(),
                2 => record.file.clone(),
                _ => String::new(),
            })
            .unwrap_or_default()
    });
    // SAFETY: the caller guarantees `out` is writable.
    unsafe { out.write(owned(&found)) };
}

/// The line of the warning numbered `position` in the log numbered `log`, or 0 for a warning
/// the log does not hold.
///
/// # Example
///
/// See [`baryon_rt_warnings_record`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_record_line(log: i64, position: i64) -> i64 {
    with_log(index(log), |records| {
        records
            .get(index(position))
            .map_or(0, |record| i64::from(record.line))
    })
}

/// Frees the log numbered `log`, when the `catch_warnings` value that started it is dropped.
/// A number no log has changes nothing.
///
/// # Example
///
/// See [`baryon_rt_warnings_record`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_warnings_close(log: i64) {
    with_state(|state| state.close_log(index(log)));
}

/// Fails a `bytest.warns` block that saw no matching warning: panics with `message`, the text
/// pytest prints, blamed on `location`, the `with` statement's place. It never returns.
///
/// # Safety
///
/// `message` points to `message_length` bytes of UTF-8, and `location` is null or points to a
/// [`Location`] that lives as long as the program, as [`baryon_rt_warn`] requires.
///
/// # Example
///
/// Not run, since the call ends the process:
///
/// ```no_run
/// use runtime::{Location, baryon_rt_warnings_fail};
///
/// static HERE: Location = Location::new("test_time.byn", 8, 5);
/// let message = "DID NOT WARN. No warnings of type ErfaWarning were emitted.";
/// // SAFETY: the text and the location are constants that live as long as the program.
/// unsafe { baryon_rt_warnings_fail(message.as_ptr(), message.len(), &HERE) };
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_warnings_fail(
    message: *const u8,
    message_length: usize,
    location: *const Location,
) -> ! {
    // SAFETY: the caller guarantees UTF-8 text at `message` for its length.
    let message = unsafe { text(message, message_length) };
    // SAFETY: the caller's promise about `location`, passed on.
    let location = unsafe { super::location(location) };
    panic(Failure::Message(message), location)
}

/// `number` as an index, or one past any log or warning for a negative number.
fn index(number: i64) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}
