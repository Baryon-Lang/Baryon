//! The functions `crates/driver/library/urllib_sockets.byn` declares with `@builtin` (decision
//! 0072): connections to other computers, plain or encrypted (roadmap 3.30.5).
//!
//! A connection is an `int` to Baryon: its number among the open connections, 1 or more. A call
//! with any other number fails or does nothing, because a program can write one into a value of
//! its own. What failed is a text that [`baryon_rt_urllib_sockets_take_failure`] hands over.
//!
//! # Example
//!
//! ```
//! use runtime::{NetText, baryon_rt_urllib_sockets_close, baryon_rt_urllib_sockets_failure,
//!     baryon_rt_urllib_sockets_open};
//!
//! let host = NetText { bytes: b"127.0.0.1".as_ptr(), length: 9 };
//! // SAFETY: the name's bytes are readable.
//! let connection = unsafe { baryon_rt_urllib_sockets_open(&host, 0, 1.0) };
//! // No server has port 0, so there is something to say.
//! assert!(baryon_rt_urllib_sockets_failure(connection) > 0);
//! baryon_rt_urllib_sockets_close(connection);
//! ```

#![allow(unsafe_code, reason = "exported to compiled code")]

use super::strings::text;
use crate::net::open;

/// A `str` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct NetText {
    /// The UTF-8 bytes.
    pub bytes: *const u8,
    /// How many there are, with the two flags of a `str`'s length word in the top bits.
    pub length: u64,
}

/// The header of an `Array[u8, 1]` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct NetSent {
    /// The first element.
    pub data: *const u8,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The same that compiled code lends for writing.
#[repr(C)]
#[derive(Debug)]
pub struct NetReceived {
    /// The first element.
    pub data: *mut u8,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The text of `name`.
///
/// # Safety
///
/// `name` points to a [`NetText`] whose bytes are readable for as long as the text is used.
unsafe fn written<'a>(name: *const NetText) -> &'a str {
    // SAFETY: the caller guarantees that the pointer is readable.
    let name = unsafe { &*name };
    let length = crate::length_word::byte_count(name.length);
    // SAFETY: the caller guarantees the bytes.
    unsafe { text(name.bytes, length) }
}

/// The bytes of `array`, to write into.
///
/// # Panics
///
/// When they do not lie side by side, as in a view with steps, which the library never passes.
///
/// # Safety
///
/// `array` points to the header of an `Array[u8, 1]` that nothing else uses for as long as the
/// bytes are used.
unsafe fn writable<'a>(array: *mut NetReceived) -> &'a mut [u8] {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*array };
    let length = usize::try_from(header.length).unwrap_or(0);
    if length == 0 {
        return &mut [];
    }
    assert!(length == 1 || header.stride == 1);
    // SAFETY: the caller guarantees the elements, which lie side by side.
    unsafe { std::slice::from_raw_parts_mut(header.data, length) }
}

/// Connects to `port` of the computer `host`, and waits at most `limit` seconds for it and for
/// every answer later; a `limit` below 0 is none. Gives the connection's number, also when it
/// could not be made: [`baryon_rt_urllib_sockets_failure`] is then above 0.
///
/// Cost: a look-up of the name and one way there and back.
///
/// # Safety
///
/// `host` points to a [`NetText`] with readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_urllib_sockets_open(
    host: *const NetText,
    port: i64,
    limit: f64,
) -> i64 {
    // SAFETY: the caller guarantees the text.
    let host = unsafe { written(host) };
    open::open(host, u16::try_from(port).unwrap_or(0), limit)
}

/// Encrypts `connection` from here on once the server has proved that it is `name`, and gives 1,
/// or 0 when it did not or the connection is not open. There is no way to skip the check.
///
/// Cost: one or two ways there and back. The first call of a program reads the system's trusted
/// authorities as well, about ten milliseconds.
///
/// # Safety
///
/// `name` points to a [`NetText`] with readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_urllib_sockets_secure(
    connection: i64,
    name: *const NetText,
) -> i64 {
    // SAFETY: the caller guarantees the text.
    let name = unsafe { written(name) };
    open::with(connection, |connection| connection.secure(name)).map_or(0, |()| 1)
}

/// Sends `bytes` over `connection` and gives 1, or 0 when that failed.
///
/// # Panics
///
/// When the bytes do not lie side by side.
///
/// # Safety
///
/// `bytes` points to the header of an `Array[u8, 1]` whose elements are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_urllib_sockets_send(
    connection: i64,
    bytes: *const NetSent,
) -> i64 {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*bytes };
    let length = usize::try_from(header.length).unwrap_or(0);
    let bytes = if length == 0 {
        &[]
    } else {
        assert!(length == 1 || header.stride == 1);
        // SAFETY: the caller guarantees the elements, which lie side by side.
        unsafe { std::slice::from_raw_parts(header.data, length) }
    };
    open::with(connection, |connection| connection.send(bytes)).map_or(0, |()| 1)
}

/// Waits for the next bytes of `connection`, writes them to the start of `bytes` and gives how
/// many; 0 when the server has sent its last, and -1 when something failed.
///
/// # Panics
///
/// When the array's bytes do not lie side by side.
///
/// # Safety
///
/// `bytes` points to the header of an `Array[u8, 1]` that nothing else uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_urllib_sockets_receive(
    connection: i64,
    bytes: *mut NetReceived,
) -> i64 {
    // SAFETY: the caller guarantees the array.
    let bytes = unsafe { writable(bytes) };
    open::with(connection, |connection| connection.receive(bytes))
        .and_then(|count| i64::try_from(count).ok())
        .unwrap_or(-1)
}

/// Closes `connection` and frees what it held.
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_urllib_sockets_close(connection: i64) {
    open::close(connection);
}

/// How many bytes of text say what failed in `connection`, 0 when nothing did.
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_urllib_sockets_failure(connection: i64) -> i64 {
    i64::try_from(open::failure(connection)).unwrap_or(i64::MAX)
}

/// Writes that text, as UTF-8, to `bytes` and forgets it.
///
/// # Panics
///
/// When `bytes` holds another number of elements than [`baryon_rt_urllib_sockets_failure`] gave,
/// or not side by side.
///
/// # Safety
///
/// `bytes` points to the header of an `Array[u8, 1]` that nothing else uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_urllib_sockets_take_failure(
    connection: i64,
    bytes: *mut NetReceived,
) {
    // SAFETY: the caller guarantees the array.
    let bytes = unsafe { writable(bytes) };
    bytes.copy_from_slice(open::take_failure(connection).as_bytes());
}
