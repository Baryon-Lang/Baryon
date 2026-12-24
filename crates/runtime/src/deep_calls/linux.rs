//! The numbers and layouts of Linux's C library on 64-bit x86 and Arm processors, for the calls
//! [`deep_calls`](super) makes.

use std::ffi::c_void;

/// `SIGSEGV`, for memory a thread may not touch, and `SIGBUS`.
pub(super) const SIGNALS: [i32; 2] = [11, 7];
/// `SA_SIGINFO | SA_ONSTACK`: the handler is given the fault, and runs on the spare stack.
pub(super) const FLAGS: i32 = 0x4 | 0x0800_0000;
/// `MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE`.
pub(super) const MAPPING: i32 = 0x2 | 0x20 | 0x4000;
/// Where `siginfo_t` holds the address that faulted, in bytes.
pub(super) const ADDRESS: usize = 16;

/// `struct sigaction`.
#[repr(C)]
pub(super) struct Action {
    /// The handler's address, or 0 for the system's own answer.
    pub(super) handler: usize,
    /// The signals blocked while it runs: none more.
    pub(super) mask: [u64; 16],
    /// [`FLAGS`].
    pub(super) flags: i32,
    /// Set by the C library.
    pub(super) restorer: usize,
}

impl Action {
    /// The action that calls `handler` with `flags`.
    pub(super) const fn new(handler: usize, flags: i32) -> Self {
        Self {
            handler,
            mask: [0; 16],
            flags,
            restorer: 0,
        }
    }
}

/// `stack_t`.
#[repr(C)]
pub(super) struct SpareStack {
    /// Its lowest address.
    pub(super) start: *mut c_void,
    /// Zero: in use.
    pub(super) flags: i32,
    /// Its length in bytes.
    pub(super) size: usize,
}

/// The stack pointer of the interrupted code, from the handler's `ucontext_t`.
///
/// # Safety
///
/// `context` is the third argument the system gave a signal handler.
pub(super) unsafe fn stack_pointer(context: *const c_void) -> usize {
    // On x86-64, 40 bytes come before the registers, of which `rsp` is the sixteenth. On 64-bit
    // Arm, the signal mask and the fault's address do too, and `sp` follows 31 others.
    let at = if cfg!(target_arch = "x86_64") {
        40 + 15 * 8
    } else {
        184 + 31 * 8
    };
    // SAFETY: the caller's promise, and the offset is within the structure on both.
    unsafe { super::read(context, at) }
}
