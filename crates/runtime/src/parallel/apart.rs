//! An address that several cores write at once, each a part of its own.

/// An address that the chunks of [`run`](super::run) write apart from one another.
pub(crate) struct Apart<T>(*mut T);

#[allow(unsafe_code, reason = "a raw pointer is `!Sync` by default")]
// SAFETY: each chunk writes a part of its own, as each use says.
unsafe impl<T: Send> Sync for Apart<T> {}

impl<T> Apart<T> {
    /// The address `data`, for several cores to write from.
    pub(crate) fn new(data: *mut T) -> Self {
        Self(data)
    }

    /// The address, taken from the whole struct so that a closure borrows that.
    pub(crate) fn address(&self) -> *mut T {
        self.0
    }
}
