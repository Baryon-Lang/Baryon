//! The functions compiled code calls to note where an error was raised and the calls it left, and
//! to print them when it ends the program. Only a debug build calls them.

use crate::trail::{Site, Trail, passed, raised, report, started};

/// Notes that the error whose trail is at `trail` is raised at `site`: a trail of its own starts
/// there when it has none, null or all zero, and otherwise that one goes on to the caller.
///
/// Cost: a few stores, and no memory of its own.
///
/// # Safety
///
/// `site` points to a `Site` constant that lives as long as the program, and `trail` is
/// null or points to a `Trail` that this module wrote or that is all zero.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_error_raised(site: *const Site, trail: *const Trail) {
    // SAFETY: the caller guarantees null or a valid trail.
    raised(site, unsafe { trail.as_ref() });
}

/// Notes that the `raise` at `site` puts its error aside, for an `except` of the same function or
/// until a `finally` has run: a trail starts there, at `trail`, unless that holds one.
///
/// Cost: a few stores, and no memory of its own.
///
/// # Safety
///
/// `site` points to a `Site` constant that lives as long as the program, and `trail` to a
/// `Trail` that this module wrote or that is all zero.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_error_started(site: *const Site, trail: *mut Trail) {
    // SAFETY: the caller guarantees a valid trail.
    let known = unsafe { trail.read() };
    // SAFETY: the caller guarantees `trail` can be written.
    unsafe { trail.write(started(site, known)) }
}

/// Notes that an error left the call at `site`, and writes its trail to `trail`. `noted` says that
/// the callee was compiled code, which noted its own part.
///
/// Cost: a few stores, and no memory of its own.
///
/// # Safety
///
/// `site` points to a `Site` constant that lives as long as the program, and `trail` to memory
/// for a `Trail`.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_error_passed(site: *const Site, noted: bool, trail: *mut Trail) {
    // SAFETY: the caller guarantees `trail` can be written.
    unsafe { trail.write(passed(site, noted)) }
}

/// Prints the trail of the error that reached the end of `main` to standard error, as
/// `backtrace, most recent call last:` and a line for each call; nothing when it has none.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_error_trail() {
    report();
}
