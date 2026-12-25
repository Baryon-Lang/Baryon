//! The functions compiled code calls to read a clock, for Python's `time.perf_counter`,
//! `time.monotonic` and `time.time` (roadmap 1.13.19), and to wait, for `time.sleep` (roadmap
//! 1.7.92).
//!
//! Both clocks read Rust's standard library. A monotonic reading is an [`Instant`], which is
//! `CLOCK_MONOTONIC` on Linux, the clock Python reads for `perf_counter` and `monotonic` there,
//! and `CLOCK_UPTIME_RAW` on macOS. An `Instant` has no number of its own, only differences, so
//! the first monotonic reading of the program fixes the zero and every reading is the seconds
//! since it. Python leaves the zero of these clocks undefined too: only a difference means
//! anything. Counting from the program's first reading keeps an `f64` exact to well under a
//! nanosecond for the first few days of a run, where seconds since boot would lose digits on a
//! machine that has been up for months.

use super::Location;
use crate::panic::{Failure, panic};
use std::ffi::c_char;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The program's first monotonic reading, the zero of every later one.
static ORIGIN: OnceLock<Instant> = OnceLock::new();

/// Seconds on a clock that never goes back and that setting the system's date does not move:
/// `time.perf_counter()` and `time.monotonic()`. The first call of the program gives 0.0 or a
/// little more; only the difference of two readings means anything. Neither Linux's nor
/// macOS's clock counts time the machine sleeps.
///
/// # Example
///
/// ```
/// let start = runtime::baryon_rt_monotonic_clock();
/// let end = runtime::baryon_rt_monotonic_clock();
/// assert!(end >= start && start >= 0.0);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_monotonic_clock() -> f64 {
    let now = Instant::now();
    now.duration_since(*ORIGIN.get_or_init(|| now))
        .as_secs_f64()
}

/// Seconds since 1970-01-01 00:00:00 UTC on the system's clock, with a fraction: `time.time()`.
/// That clock moves when the system's date is set, so it can go back; time a computation with
/// [`baryon_rt_monotonic_clock`] instead. A clock set before 1970 gives a negative number, as
/// in Python.
///
/// # Example
///
/// ```
/// // 2026-01-01 00:00:00 UTC.
/// assert!(runtime::baryon_rt_wall_clock() > 1_767_225_600.0);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_wall_clock() -> f64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs_f64(),
        Err(before) => -before.duration().as_secs_f64(),
    }
}

/// What C's `localtime_r` fills in, `struct tm`, laid out alike on Linux and macOS.
#[repr(C)]
struct BrokenDownTime {
    /// Second, minute, hour, day of the month, month, year, weekday, day of the year and whether
    /// it is summer time, none of which is read here.
    fields: [i32; 9],
    /// `tm_gmtoff`: how many seconds the clock is ahead of UTC.
    ahead: i64,
    /// `tm_zone`: the zone's short name, which the C library owns.
    zone: *const c_char,
}

#[allow(
    unsafe_code,
    reason = "Rust's standard library does not know the time zone"
)]
unsafe extern "C" {
    /// `localtime_r(3)`: the moment `seconds` after 1970 began in UTC on the computer's own
    /// clock, written into `result`. Null when its year does not fit.
    fn localtime_r(seconds: *const i64, result: *mut BrokenDownTime) -> *mut BrokenDownTime;
}

/// How many seconds the computer's own clock is ahead of UTC at the moment `seconds` after 1970
/// began in UTC, summer time included: for the standard `datetime` module. The zone is the one
/// the environment variable `TZ` names, or the system's. 0 for a year C cannot count.
///
/// # Example
///
/// ```
/// // No clock on Earth is a day away from UTC.
/// assert!(runtime::baryon_rt_local_offset(1_800_000_000).abs() < 86_400);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_local_offset(seconds: i64) -> i64 {
    let mut local = BrokenDownTime {
        fields: [0; 9],
        ahead: 0,
        zone: std::ptr::null(),
    };
    // SAFETY: both pointers are to values that live through the call, and `BrokenDownTime` has
    // the layout of C's `struct tm`, which `localtime_r` writes.
    unsafe { localtime_r(&raw const seconds, &raw mut local) };
    local.ahead
}

/// A number the operating system knows, chosen by `what`: 0, nanoseconds on the clock of
/// [`baryon_rt_monotonic_clock`]; 1, nanoseconds since 1970 began in UTC on the system's clock; 2, the
/// number of the running program, its process id; 3, how many threads the machine runs at once, or
/// fewer where the system lets the program use fewer. For the library's `time.perf_counter_ns`,
/// `time.time_ns`, `os.getpid` and `os.cpu_count` (roadmap 1.7.155).
///
/// # Example
///
/// ```
/// let start = runtime::baryon_rt_system_number(0);
/// assert!(runtime::baryon_rt_system_number(0) >= start);
/// assert!(runtime::baryon_rt_system_number(3) >= 1);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_system_number(what: i64) -> i64 {
    let nanoseconds = |span: Duration| i64::try_from(span.as_nanos()).unwrap_or(i64::MAX);
    match what {
        0 => {
            let now = Instant::now();
            nanoseconds(now.duration_since(*ORIGIN.get_or_init(|| now)))
        }
        1 => match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(since) => nanoseconds(since),
            Err(before) => -nanoseconds(before.duration()),
        },
        2 => i64::from(std::process::id()),
        _ => std::thread::available_parallelism()
            .map_or(1, |count| i64::try_from(count.get()).unwrap_or(i64::MAX)),
    }
}

/// Stops the thread that calls it for `seconds`, or a little longer, using no processor time:
/// `time.sleep(seconds)`. Other threads run on, so inside a parallel loop only one iteration
/// waits.
///
/// # Panics
///
/// Ends the program with a panic, reporting `location`, when `seconds` is negative or NaN, or
/// more than the system's clock can count, about 585 billion years. Python raises a `ValueError`
/// or an `OverflowError` there.
///
/// # Safety
///
/// `location` is null or points to a valid [`Location`] that lives as long as the program.
///
/// # Example
///
/// ```
/// let start = runtime::baryon_rt_monotonic_clock();
/// // SAFETY: a null location is allowed.
/// unsafe { runtime::baryon_rt_sleep(0.01, std::ptr::null()) };
/// assert!(runtime::baryon_rt_monotonic_clock() - start >= 0.01);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sleep(seconds: f64, location: *const Location) {
    let Ok(wait) = Duration::try_from_secs_f64(seconds) else {
        let message = format!("`time.sleep` cannot wait {seconds} seconds");
        // SAFETY: the caller's promise about `location`, passed on.
        panic(Failure::Message(&message), unsafe {
            super::location(location)
        });
    };
    std::thread::sleep(wait);
}
