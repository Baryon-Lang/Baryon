//! The registry of the files open for writing, which `sys.exit` writes out before it ends the
//! program, and through which a second handle on a file finds it (decision 0036).

use super::OpenFile;
use std::collections::BTreeMap;
// A race-check build uses POSIX thread locks, which Helgrind follows (`parallel/pthread.rs`).
#[cfg(feature = "race-check")]
use crate::parallel::pthread::{Mutex, MutexGuard};
#[cfg(not(feature = "race-check"))]
use std::sync::{Mutex, MutexGuard};

/// The files open for writing: the address of each one's [`OpenFile`], so [`flush_all`] can write
/// out each buffer, and a number no other file has had, so a second handle, a
/// [`Stream::Shared`](super::Stream::Shared), knows its own file from a later one at the same
/// address. A file is listed when it opens and removed when it closes.
#[derive(Debug)]
pub(super) struct Writers {
    /// The number of each open file, by its address.
    pub(super) open: BTreeMap<usize, u64>,
    /// The number the next file gets.
    pub(super) next: u64,
}

/// The process's one registry of files open for writing.
static WRITERS: Mutex<Writers> = Mutex::new(Writers {
    open: BTreeMap::new(),
    next: 0,
});

/// Runs `write` on the open file at `address` that the registry lists as `number`, or gives
/// `None` when that file has been closed.
pub(super) fn through_handle<T>(
    address: usize,
    number: u64,
    write: impl FnOnce(&mut OpenFile) -> T,
) -> Option<T> {
    // Held while writing, so the file cannot be closed on the way.
    let writers = writers();
    if writers.open.get(&address) != Some(&number) {
        return None;
    }
    // SAFETY: a listed address with this number is a live `OpenFile`: it is removed before
    // the file is freed. The caller holds a handle, which is another object, and a program can
    // write to a file from one thread only, since a parallel loop's body may not change
    // what it shares, so nothing else refers to it now.
    #[allow(unsafe_code, reason = "a handle writes to a file compiled code owns")]
    let file = unsafe { &mut *(address as *mut OpenFile) };
    Some(write(file))
}

/// The registry of files open for writing. A thread that panicked while holding it left it as
/// it was, which is still a valid map.
pub(super) fn writers() -> MutexGuard<'static, Writers> {
    WRITERS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Writes out the buffer of every file open for writing, for `sys.exit`, which ends the program
/// without dropping anything. A write that fails here cannot be reported, as at the end of a C
/// program.
pub(crate) fn flush_all() {
    flush_where(|_| true);
}

/// Writes out the buffer of each file open for writing whose address `chosen` accepts.
/// [`flush_all`] chooses every file; a test chooses only its own, because the files other
/// tests write at the same moment are not this thread's to touch.
pub(super) fn flush_where(chosen: impl Fn(usize) -> bool) {
    for &address in writers().open.keys().filter(|&&address| chosen(address)) {
        // SAFETY: a listed address is a live `OpenFile`: it is removed before the file is
        // freed, and `sys.exit` runs on a thread that holds no reference to it.
        #[allow(unsafe_code, reason = "flushes files compiled code owns, at exit")]
        let file = unsafe { &mut *(address as *mut OpenFile) };
        let _ = file.flush();
    }
}
