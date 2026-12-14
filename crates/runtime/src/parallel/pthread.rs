//! A mutex and a condition variable built on POSIX threads, which the pool uses in place of the
//! standard library's when the runtime is built with the `race-check` feature (roadmap 1.18.5).
//!
//! The nightly race check runs parallel programs under Valgrind's Helgrind, which learns the
//! order between threads from the `pthread_*` calls it intercepts. The standard library's
//! `Mutex` and `Condvar` on Linux wait on the kernel's futex directly, so Helgrind cannot see
//! that the pool's hand-off orders a loop body's writes before the caller reads them, and it
//! reports every such write as a race. With these types it sees each hand-off, so what it
//! reports is a real race in the compiled program. Ordinary builds never use them: the
//! standard types are faster, and they do not need `unsafe` code.
//!
//! Each type holds its `pthread` object inline, all zero bytes, which is the static initializer
//! (`PTHREAD_MUTEX_INITIALIZER`, `PTHREAD_COND_INITIALIZER`) on Linux with glibc, the one system
//! Helgrind runs on; the feature refuses to build anywhere else. So `new` is a `const fn`, and the
//! runtime's `static` locks can use these types too. POSIX forbids moving one of these objects
//! once it has been used; the runtime never does, since every lock lives in a `static`, behind an
//! `Arc` or in a `Box` of its own from before its first use. The calls cannot fail for a default
//! object used as the runtime uses it, so their results are not checked; `lock` and `wait` return
//! a `Result` only so that the runtime calls them as it calls the standard types.
//!
//! Neither type calls `pthread_mutex_destroy` or `pthread_cond_destroy` when dropped. For a
//! default object glibc's destroy frees nothing, and a statically initialized object that no
//! thread ever used, such as the lock of a `prange` loop with no iterations, is not one Valgrind's
//! DRD has seen made, so destroying it reads to DRD as destroying something that is not a lock
//! (issue #1406).

#![allow(unsafe_code, reason = "calls the POSIX thread functions")]

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
compile_error!(
    "the runtime's `race-check` feature builds only on Linux with glibc, where Helgrind runs"
);

use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::PoisonError;

/// Room for a `pthread_mutex_t` or `pthread_cond_t`: 40 and 48 bytes on Linux for x86-64 and
/// 64-bit Arm. 64 bytes, aligned for the `long` fields inside, holds either.
#[repr(C, align(8))]
struct Opaque([u8; 64]);

unsafe extern "C" {
    /// `pthread_mutex_lock(3)`.
    fn pthread_mutex_lock(mutex: *mut Opaque) -> i32;
    /// `pthread_mutex_unlock(3)`.
    fn pthread_mutex_unlock(mutex: *mut Opaque) -> i32;
    /// `pthread_cond_wait(3)`.
    fn pthread_cond_wait(condition: *mut Opaque, mutex: *mut Opaque) -> i32;
    /// `pthread_cond_broadcast(3)`.
    fn pthread_cond_broadcast(condition: *mut Opaque) -> i32;
}

/// A `pthread` object in its statically initialized state: all zero bytes on Linux with glibc.
const INITIAL: Opaque = Opaque([0; 64]);

/// A mutex over a `T`, as `std::sync::Mutex` but on `pthread_mutex_t`.
pub(crate) struct Mutex<T> {
    /// The `pthread_mutex_t`.
    raw: UnsafeCell<Opaque>,
    /// The value the mutex guards.
    value: UnsafeCell<T>,
}

// SAFETY: the value is reached only through a guard, which holds the mutex, so one thread at a
// time sees it, as for `std::sync::Mutex`.
unsafe impl<T: Send> Send for Mutex<T> {}
// SAFETY: as for `Send`.
unsafe impl<T: Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    /// A mutex holding `value`, unlocked.
    pub(crate) const fn new(value: T) -> Self {
        Self {
            raw: UnsafeCell::new(INITIAL),
            value: UnsafeCell::new(value),
        }
    }

    /// Locks the mutex, waiting for any thread that holds it. Never fails.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "returns what `std::sync::Mutex::lock` does, so the pool calls both alike"
    )]
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, T>, PoisonError<MutexGuard<'_, T>>> {
        // SAFETY: the mutex is statically initialized and, once used, never moves.
        unsafe { pthread_mutex_lock(self.raw.get()) };
        Ok(MutexGuard {
            mutex: self,
            on_this_thread: PhantomData,
        })
    }
}

/// Proof that this thread holds a [`Mutex`]; unlocks it when dropped.
pub(crate) struct MutexGuard<'a, T> {
    /// The locked mutex.
    mutex: &'a Mutex<T>,
    /// Keeps the guard on the thread that locked the mutex, as POSIX requires of the thread
    /// that unlocks it: a raw pointer is neither `Send` nor `Sync`, so neither is the guard.
    on_this_thread: PhantomData<*const ()>,
}

impl<T> Deref for MutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: this thread holds the mutex, so no other reference to the value is live.
        unsafe { &*self.mutex.value.get() }
    }
}

impl<T> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as for `deref`, and the guard is borrowed mutably.
        unsafe { &mut *self.mutex.value.get() }
    }
}

impl<T> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        // SAFETY: this thread locked the mutex when it made the guard.
        unsafe { pthread_mutex_unlock(self.mutex.raw.get()) };
    }
}

/// A condition variable, as `std::sync::Condvar` but on `pthread_cond_t`.
pub(crate) struct Condvar {
    /// The `pthread_cond_t`.
    raw: UnsafeCell<Opaque>,
}

// SAFETY: a `pthread_cond_t` may be waited on and signalled from any thread.
unsafe impl Send for Condvar {}
// SAFETY: as for `Send`.
unsafe impl Sync for Condvar {}

impl Condvar {
    /// A condition variable no thread waits on.
    pub(crate) const fn new() -> Self {
        Self {
            raw: UnsafeCell::new(INITIAL),
        }
    }

    /// Unlocks `guard`'s mutex, waits for a signal, and locks it again. Never fails.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "returns what `std::sync::Condvar::wait` does, so the pool calls both alike"
    )]
    pub(crate) fn wait<'a, T>(
        &self,
        guard: MutexGuard<'a, T>,
    ) -> Result<MutexGuard<'a, T>, PoisonError<MutexGuard<'a, T>>> {
        // SAFETY: this thread holds the mutex, as `pthread_cond_wait` requires, and both
        // objects are statically initialized and, once used, never move.
        unsafe { pthread_cond_wait(self.raw.get(), guard.mutex.raw.get()) };
        Ok(guard)
    }

    /// Wakes every waiting thread.
    pub(crate) fn notify_all(&self) {
        // SAFETY: the condition variable is statically initialized and, once used, never moves.
        unsafe { pthread_cond_broadcast(self.raw.get()) };
    }
}
