//! Calls that go too deep: the report in place of a silent crash when a function calls itself
//! without an end and the thread's stack runs out (roadmap 1.9.2178).
//!
//! Python counts its calls and raises `RecursionError` at 1,000. Counting would cost time in
//! every call, so Baryon lets the hardware notice: below each thread's stack lies a guard page
//! no program may touch, and the compiler has every function touch the pages of its locals one by
//! one from the top, so none can step over the guard page (the `llvm_backend` crate's
//! `debug::FRAME`). Touching it sends the thread the signal `SIGSEGV`, or `SIGBUS` on macOS. The
//! handler here prints the message and the calls, and ends the program with a panic's status. A
//! call costs nothing.
//!
//! A signal whose address is not at the end of the stack is another fault, a bug in Baryon or in
//! a library it calls. The handler puts the system's own answer back and returns, so the
//! instruction faults again and the program ends as it would have.
//!
//! Not every `clang` writes that touching for Apple silicon: from LLVM 18 on, while Baryon takes 15.
//! So on macOS a worker of a parallel loop forbids the last [`GUARD`] bytes of its stack as well,
//! which the frame of such an older compiler would have to step over whole. No frame is that large:
//! one of 1.6 MB, a `Fixed[f64, (200_000,)]`, already takes `clang` more than 13 GB of memory. The
//! system itself leaves such a gap, of 56 MB, below the main thread's stack.
//!
//! The handler runs in the middle of anything, `malloc` included, so it may not allocate, lock or
//! print as the rest of the runtime does:
//!
//! - It runs on a stack of its own, [`SPARE_STACK`] bytes for each thread, since the thread's is
//!   used up.
//! - While it runs, Rust's allocations come from [`Reserve`], memory taken from the system for the
//!   report alone. The program's `malloc` may be locked, or half way through a change.
//! - It writes to standard error's file directly, without the standard library's lock.
//! - It ends the process with `_exit`, which runs no clean-up.
//! - The system's own functions that find the calls and their names may still wait for a lock this
//!   thread holds: on macOS some of them call `malloc`. So a second signal, [`ALARM`], looks every
//!   [`LOOK`] seconds whether the report goes on, and ends one that waits, or that has worked for
//!   [`PATIENCE`], with the message alone. What counts is the time the thread had a processor: a
//!   report that shares four of them with fifty programs is slow, not stuck.
//!
//! The numbers and layouts of the two systems Baryon runs on, Linux and macOS, are in `system`.

#![allow(
    unsafe_code,
    reason = "a signal handler and the C library's calls that install it"
)]

mod reserve;
#[cfg_attr(target_os = "macos", path = "deep_calls/macos.rs")]
#[cfg_attr(not(target_os = "macos"), path = "deep_calls/linux.rs")]
mod system;

use crate::backtrace;
use crate::panic::{EXIT_STATUS, PANICKING};
use reserve::{Reserve, pthread_self};
use std::ffi::c_void;
use std::io::Write as _;
use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd as _;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

unsafe extern "C" {
    /// `mmap(2)`.
    fn mmap(
        address: *mut c_void,
        length: usize,
        protection: i32,
        flags: i32,
        file: i32,
        offset: i64,
    ) -> *mut c_void;
    /// `sigaction(2)`.
    fn sigaction(signal: i32, action: *const system::Action, old: *mut system::Action) -> i32;
    /// `sigaltstack(2)`.
    fn sigaltstack(stack: *const system::SpareStack, old: *mut system::SpareStack) -> i32;
    /// `alarm(2)`: sends the process [`ALARM`] after `seconds`, or no more when it is 0.
    safe fn alarm(seconds: u32) -> u32;
    /// `_exit(2)`: ends the process at once.
    fn _exit(status: i32) -> !;
}

/// The stack the handler runs on, in bytes. Reading the program's line tables is the deepest
/// thing it does. Only the pages it touches take memory.
const SPARE_STACK: usize = 1 << 20;

/// The stack of each worker of a parallel loop, in bytes: 4 MiB for its calls, and [`GUARD`]. Only
/// the pages it touches take memory.
pub(crate) const WORKER_STACK: usize = (4 << 20) + GUARD;

/// The part at the end of a worker's stack that is forbidden on macOS, in bytes.
const GUARD: usize = if cfg!(target_os = "macos") {
    64 << 20
} else {
    0
};

/// How far below the stack pointer a fault may be and still be the stack's end: a call writes 8
/// bytes below it, and a function without calls uses the 128 bytes of the red zone. A page more
/// covers the library functions that store a small frame at once.
const BELOW: usize = 8 << 10;

/// How far above the stack pointer it may be: a function moves the pointer first and then fills
/// its frame. A fault further into the frame of a `clang` that leaves out the touching ends the
/// program without a report.
const ABOVE: usize = 1 << 20;

/// `SIGALRM`, the same number on both systems.
const ALARM: i32 = 14;

/// How often a report is looked at, in seconds.
const LOOK: u32 = 5;

/// How long the calls may take to be found, in microseconds of the thread's own processor time: ten
/// times what a full stack of 8 MB takes.
const PATIENCE: u64 = 10_000_000;

/// The processor time between two looks that shows a report at work, in microseconds. A thread that
/// waits for a lock uses none.
const AT_WORK: u64 = 1_000;

/// The message when the function's name is not known.
const NAMELESS: &str = "panic: too many nested calls: the stack ran out\n";

/// What `pthread_self` gives in the thread that reports a panic or calls that went too deep, 0
/// while none does. Not a thread-local variable, whose first use may allocate on macOS.
static REPORTER: AtomicUsize = AtomicUsize::new(0);

/// The processor time the reporting thread had used when it began to look for the calls, in
/// microseconds.
static BEGAN: AtomicU64 = AtomicU64::new(0);

/// The processor time it had used at the last look.
static SEEN: AtomicU64 = AtomicU64::new(0);

/// Notes that this thread is the one that reports a panic: when its stack runs out while it does,
/// the program ends there in place of waiting for itself.
pub(crate) fn reporting() {
    REPORTER.store(pthread_self().addr(), Ordering::Relaxed);
}

/// Memory from `mmap`, `bytes` long and zero, or null when the system refuses.
fn map(bytes: usize) -> *mut c_void {
    /// `PROT_READ | PROT_WRITE`.
    const READ_AND_WRITE: i32 = 3;
    // SAFETY: a new private mapping at an address the system chooses touches no other memory.
    let start = unsafe {
        mmap(
            std::ptr::null_mut(),
            bytes,
            READ_AND_WRITE,
            system::MAPPING,
            -1,
            0,
        )
    };
    // `MAP_FAILED` is -1.
    if start.addr() == usize::MAX {
        std::ptr::null_mut()
    } else {
        start
    }
}

/// [`watch`], for a worker of a parallel loop, whose stack is [`WORKER_STACK`] bytes long.
pub(crate) fn watch_worker() {
    #[cfg(target_os = "macos")]
    system::forbid_stack_end();
    watch();
}

/// Has calls that go too deep on this thread reported, from now on. The C `main` calls it first
/// ([`baryon_rt_start`](crate::baryon_rt_start)).
///
/// Cost: three system calls, some microseconds. When the system refuses one, such calls end the
/// program without a message, as they do in C.
pub(crate) fn watch() {
    let start = map(SPARE_STACK);
    if start.is_null() {
        return;
    }
    let spare = system::SpareStack {
        start,
        flags: 0,
        size: SPARE_STACK,
    };
    // SAFETY: the spare stack is mapped for the rest of the process, and the structure is laid out
    // as the system's.
    if unsafe { sigaltstack(&raw const spare, std::ptr::null_mut()) } == 0 {
        let handler: extern "C" fn(i32, *const c_void, *const c_void) = handle;
        for signal in system::SIGNALS {
            answer(signal, handler as usize, system::FLAGS);
        }
    }
}

/// Has the system answer `signal` by calling `handler`, a function of the form `flags` ask for,
/// or in its own way when it is 0, `SIG_DFL`.
fn answer(signal: i32, handler: usize, flags: i32) {
    let action = system::Action::new(handler, flags);
    // SAFETY: the structure is laid out as the system's, and the only handlers are [`handle`]
    // and [`look`].
    unsafe {
        sigaction(signal, &raw const action, std::ptr::null_mut());
    }
}

/// The number `bytes` into a structure the system filled in.
///
/// # Safety
///
/// The structure holds an address or a register there.
unsafe fn read(structure: *const c_void, bytes: usize) -> usize {
    // SAFETY: the caller's promise.
    unsafe {
        structure
            .wrapping_byte_add(bytes)
            .cast::<usize>()
            .read_unaligned()
    }
}

/// Whether a fault at `address` is the end of the stack that `stack_pointer` points into. Memory
/// so near the pointer is the stack's own but at its end.
fn is_stack_end(address: usize, stack_pointer: usize) -> bool {
    let lowest = stack_pointer.saturating_sub(BELOW);
    (lowest..stack_pointer.saturating_add(ABOVE)).contains(&address)
}

/// The signal handler: reports calls that went too deep, and leaves any other fault to the system.
extern "C" fn handle(signal: i32, fault: *const c_void, context: *const c_void) {
    // SAFETY: the system passes a `siginfo_t`, since the action asks for it.
    let address = unsafe { read(fault, system::ADDRESS) };
    // SAFETY: the system passes a `ucontext_t`, since the action asks for it.
    let stack_pointer = unsafe { system::stack_pointer(context) };
    if is_stack_end(address, stack_pointer) {
        report();
    }
    answer(signal, 0, 0);
}

/// The signal handler of [`ALARM`], which any thread may be given: ends a report that waits for a
/// lock its thread holds, or that has more calls to find than anyone waits for, and looks again
/// later at one that goes on.
extern "C" fn look(_signal: i32, _fault: *const c_void, _context: *const c_void) {
    let used = system::processor_time(REPORTER.load(Ordering::Relaxed));
    if used.is_some_and(|now| goes_on(now, SEEN.swap(now, Ordering::Relaxed))) {
        alarm(LOOK);
        return;
    }
    write(NAMELESS);
    end();
}

/// Whether a report whose thread has used `now` microseconds of a processor, and had used `before`
/// at the last look, is at work and has some of its [`PATIENCE`] left.
fn goes_on(now: u64, before: u64) -> bool {
    let began = BEGAN.load(Ordering::Relaxed);
    now.saturating_sub(before) > AT_WORK && now.saturating_sub(began) < PATIENCE
}

/// Prints the message and the calls, and ends the process.
fn report() -> ! {
    if REPORTER.load(Ordering::Relaxed) == pthread_self().addr() {
        // The stack ran out while this thread reported a panic, whose text is lost.
        write(NAMELESS);
        end();
    }
    if PANICKING.swap(true, Ordering::AcqRel) {
        loop {
            std::thread::park();
        }
    }
    reporting();
    let used = system::processor_time(pthread_self().addr()).unwrap_or_default();
    BEGAN.store(used, Ordering::Relaxed);
    SEEN.store(used, Ordering::Relaxed);
    let handler: extern "C" fn(i32, *const c_void, *const c_void) = look;
    answer(ALARM, handler as usize, system::FLAGS);
    alarm(LOOK);
    let reserve = map(reserve::SIZE);
    if !reserve.is_null() {
        Reserve::open(reserve.addr());
        // What the program printed comes first, as for a panic, unless it was printing just now:
        // then the standard library refuses, by a panic that says nothing here.
        std::panic::set_hook(Box::new(|_| {}));
        let _ = std::panic::catch_unwind(crate::print::flush);
    }
    // The message goes first, so that it is there whatever becomes of the calls.
    let calls = if reserve.is_null() {
        backtrace::Calls::default()
    } else {
        backtrace::capture()
    };
    alarm(0);
    write(&message(calls.most_open.as_deref()));
    write(&calls.text);
    end();
}

/// The first line of the report, which names the function with the most calls open.
fn message(function: Option<&str>) -> String {
    match function {
        Some(function) => {
            format!("panic: too many nested calls of `{function}`: the stack ran out\n")
        }
        None => NAMELESS.to_owned(),
    }
}

/// Writes `text` to standard error past the standard library's lock, which this thread may hold.
fn write(text: &str) {
    // SAFETY: standard error stays open, and is not closed here.
    let mut error = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(2) });
    // A failed write cannot be reported anywhere; the exit status still says what happened.
    let _ = error.write_all(text.as_bytes());
}

/// Ends the process with a panic's status.
fn end() -> ! {
    // SAFETY: `_exit` has no conditions.
    unsafe { _exit(EXIT_STATUS) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_near_the_stack_pointer_is_the_stack_end() {
        let pointer = 0x7fff_0000_0000;
        for near in [pointer, pointer - 8, pointer - 128, pointer + 40_000] {
            assert!(is_stack_end(near, pointer));
        }
        for far in [0, 8, pointer - (1 << 20), pointer + (1 << 30)] {
            assert!(!is_stack_end(far, pointer));
        }
    }

    #[test]
    fn a_report_goes_on_while_its_thread_works() {
        // Slow, on a busy machine: 20 milliseconds of a processor in five seconds.
        assert!(goes_on(20_000, 0));
        assert!(goes_on(9_000_000, 8_980_000));
        // Waiting for a lock, and with too many calls.
        assert!(!goes_on(400_000, 400_000));
        assert!(!goes_on(10_000_000, 5_000_000));
    }

    #[test]
    fn the_processor_time_of_a_thread_grows_only_while_it_works() {
        let thread = pthread_self().addr();
        let used = || system::processor_time(thread).unwrap();
        let start = used();
        while used() < start + 2_000 {
            std::hint::spin_loop();
        }
        let before = used();
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(used() - before < 10_000);
        // Another thread can ask, as the one that is given the signal does.
        assert!(
            std::thread::spawn(move || system::processor_time(thread))
                .join()
                .unwrap()
                >= Some(before)
        );
    }

    #[test]
    fn the_message_names_the_function() {
        assert_eq!(
            message(Some("main.down")),
            "panic: too many nested calls of `main.down`: the stack ran out\n"
        );
        assert_eq!(
            message(None),
            "panic: too many nested calls: the stack ran out\n"
        );
    }
}
