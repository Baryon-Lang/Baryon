//! What the file system keeps beside a file's bytes under names of their own: lists of who may use
//! it, the tags of a file manager, labels of the system. Writing into a file keeps them, and a new
//! file that takes its place has not got them, so [`Replacement::begin`] compares the two here
//! (roadmap 4.8.258).
//!
//! [`Replacement::begin`]: super::replacing::Replacement::begin

use std::ffi::{CStr, c_char, c_int, c_void};
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::ptr;

#[cfg(target_os = "linux")]
#[allow(unsafe_code, reason = "the standard library does not read attributes")]
// SAFETY: declared as the C library's headers declare them.
unsafe extern "C" {
    /// `flistxattr(2)`: the names, each with a 0 at its end, and how many bytes they take.
    fn flistxattr(file: c_int, names: *mut c_char, size: usize) -> isize;
    /// `fgetxattr(2)`: the value under one name, and how many bytes it takes.
    fn fgetxattr(file: c_int, name: *const c_char, value: *mut c_void, size: usize) -> isize;
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "the standard library does not read attributes")]
// SAFETY: declared as the system's headers declare them.
unsafe extern "C" {
    /// `flistxattr(2)`: the names, each with a 0 at its end, and how many bytes they take.
    fn flistxattr(file: c_int, names: *mut c_char, size: usize, options: c_int) -> isize;
    /// `fgetxattr(2)`: the value under one name from a place on, and how many bytes it takes.
    fn fgetxattr(
        file: c_int,
        name: *const c_char,
        value: *mut c_void,
        size: usize,
        position: u32,
        options: c_int,
    ) -> isize;
    /// `acl_get_fd(3)`: the list of who may use a file, which macOS does not count as an attribute,
    /// or null when there is none.
    fn acl_get_fd(file: c_int) -> *mut c_void;
    /// `acl_free(3)`: gives back what `acl_get_fd` gave.
    fn acl_free(list: *mut c_void) -> c_int;
}

/// Whether the attributes of `one` are those of `other`, names and values. Two files made alike in
/// one folder have the same, also where the system gives each a label.
///
/// # Errors
///
/// Fails as the operating system does. A file system without attributes is no failure.
pub(super) fn are_same(one: &File, other: &File) -> io::Result<bool> {
    if has_list(one) || has_list(other) {
        return Ok(false);
    }
    Ok(all_of(one)? == all_of(other)?)
}

/// The attributes of `file`, by name.
///
/// # Errors
///
/// As [`are_same`].
fn all_of(file: &File) -> io::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let names = match filled(|names, size| list(file, names, size)) {
        Err(error) if error.kind() == io::ErrorKind::Unsupported => return Ok(Vec::new()),
        names => names?,
    };
    let mut found = Vec::new();
    for name in names.split_inclusive(|&byte| byte == 0) {
        let text = CStr::from_bytes_with_nul(name).map_err(io::Error::other)?;
        found.push((
            name.to_vec(),
            filled(|value, size| get(file, text, value, size))?,
        ));
    }
    found.sort();
    Ok(found)
}

/// The bytes that `ask` writes to a place of a given size. It says how many there are when it is
/// given no place.
///
/// # Errors
///
/// Fails as `ask` does, by a number below 0.
fn filled(ask: impl Fn(*mut u8, usize) -> isize) -> io::Result<Vec<u8>> {
    let count = |given: isize| usize::try_from(given).map_err(|_| io::Error::last_os_error());
    let mut bytes = vec![0; count(ask(ptr::null_mut(), 0))?];
    if !bytes.is_empty() {
        let written = count(ask(bytes.as_mut_ptr(), bytes.len()))?;
        bytes.truncate(written);
    }
    Ok(bytes)
}

/// `flistxattr` of `file` into the `size` bytes at `names`.
#[allow(unsafe_code, reason = "calls the system")]
fn list(file: &File, names: *mut u8, size: usize) -> isize {
    // SAFETY: the file is open, and `filled` gives a place of `size` bytes, or none and 0.
    unsafe {
        flistxattr(
            file.as_raw_fd(),
            names.cast(),
            size,
            #[cfg(target_os = "macos")]
            0,
        )
    }
}

/// `fgetxattr` of what `file` has under `name`, into the `size` bytes at `value`.
#[allow(unsafe_code, reason = "calls the system")]
fn get(file: &File, name: &CStr, value: *mut u8, size: usize) -> isize {
    // SAFETY: the file is open, the name ends in a 0, and `filled` gives a place of `size` bytes,
    // or none and 0.
    unsafe {
        fgetxattr(
            file.as_raw_fd(),
            name.as_ptr(),
            value.cast(),
            size,
            #[cfg(target_os = "macos")]
            0,
            #[cfg(target_os = "macos")]
            0,
        )
    }
}

/// Whether `file` has a list of who may use it that is no attribute. Linux has none such.
#[cfg(target_os = "linux")]
fn has_list(_file: &File) -> bool {
    false
}

/// Whether `file` has a list of who may use it that is no attribute.
#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "calls the system")]
fn has_list(file: &File) -> bool {
    // SAFETY: the file is open.
    let list = unsafe { acl_get_fd(file.as_raw_fd()) };
    if list.is_null() {
        return false;
    }
    // SAFETY: `acl_get_fd` gave the list, and nothing uses it afterwards.
    unsafe { acl_free(list) };
    true
}
