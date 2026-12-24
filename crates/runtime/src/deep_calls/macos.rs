//! The numbers and layouts of macOS on Apple silicon and 64-bit Intel processors, for the calls
//! [`deep_calls`](super) makes.

use std::ffi::c_void;

unsafe extern "C" {
    /// `pthread_self(3)`.
    fn pthread_self() -> *mut c_void;
    /// The highest address of a thread's stack.
    fn pthread_get_stackaddr_np(thread: *mut c_void) -> *mut c_void;
    /// The length of a thread's stack in bytes.
    fn pthread_get_stacksize_np(thread: *mut c_void) -> usize;
    /// `mprotect(2)`.
    fn mprotect(address: *mut c_void, length: usize, protection: i32) -> i32;
}

/// Forbids the last [`GUARD`](super::GUARD) bytes of this worker's stack. On failure the guard
/// page is left, as before.
pub(super) fn forbid_stack_end() {
    // SAFETY: the call has no conditions.
    let thread = unsafe { pthread_self() };
    // SAFETY: the thread is this one.
    let size = unsafe { pthread_get_stacksize_np(thread) };
    // SAFETY: as above.
    let top = unsafe { pthread_get_stackaddr_np(thread) };
    if size >= super::WORKER_STACK {
        // SAFETY: the range is the far end of this thread's own stack, of which a worker that has
        // just started uses a few hundred bytes at the other end.
        unsafe { mprotect(top.wrapping_byte_sub(size), super::GUARD, 0) };
    }
}

/// `SIGSEGV` and `SIGBUS`: macOS sends either for a guard page.
pub(super) const SIGNALS: [i32; 2] = [11, 10];
/// `SA_SIGINFO | SA_ONSTACK`: the handler is given the fault, and runs on the spare stack.
pub(super) const FLAGS: i32 = 0x40 | 0x1;
/// `MAP_PRIVATE | MAP_ANON | MAP_NORESERVE`.
pub(super) const MAPPING: i32 = 0x2 | 0x1000 | 0x40;
/// Where `siginfo_t` holds the address that faulted, in bytes.
pub(super) const ADDRESS: usize = 24;

/// `struct sigaction`.
#[repr(C)]
pub(super) struct Action {
    /// The handler's address, or 0 for the system's own answer.
    pub(super) handler: usize,
    /// The signals blocked while it runs: none more.
    pub(super) mask: u32,
    /// [`FLAGS`].
    pub(super) flags: i32,
}

impl Action {
    /// The action that calls `handler` with `flags`.
    pub(super) const fn new(handler: usize, flags: i32) -> Self {
        Self {
            handler,
            mask: 0,
            flags,
        }
    }
}

/// `stack_t`.
#[repr(C)]
pub(super) struct SpareStack {
    /// Its lowest address.
    pub(super) start: *mut c_void,
    /// Its length in bytes.
    pub(super) size: usize,
    /// Zero: in use.
    pub(super) flags: i32,
}

/// The stack pointer of the interrupted code, from the handler's `ucontext_t`.
///
/// # Safety
///
/// `context` is the third argument the system gave a signal handler.
pub(super) unsafe fn stack_pointer(context: *const c_void) -> usize {
    // The registers follow 16 bytes on the fault. On Apple silicon `sp` comes after `x0` to
    // `x28`, `fp` and `lr`, and on x86-64 `rsp` is the eighth.
    let at = if cfg!(target_arch = "aarch64") {
        16 + 31 * 8
    } else {
        16 + 7 * 8
    };
    // SAFETY: the caller's promise: the address of the registers is 48 bytes in.
    let registers = unsafe { super::read(context, 48) };
    // SAFETY: as above, and the offset is within the structure on both.
    unsafe { super::read(std::ptr::with_exposed_provenance(registers), at) }
}
