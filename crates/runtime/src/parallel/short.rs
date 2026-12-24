//! What the pool does about short work: which loops are too short to share, from how long each
//! took the last time, and how many chunks a thread takes at once.
//!
//! Waking the workers costs the thread that starts a loop 15 to 40 microseconds on four cores,
//! and more on a larger machine, however little the loop does. A library function whose loop
//! pays for itself on a large image lost that time on every small one: labelling 32 by 32 pixels
//! took 42 microseconds where 0.5.0 took 4 (roadmap 2.48). Neither the compiler nor the function
//! knows how long a loop will take, but a program that runs many short loops runs the same few
//! again and again, so the pool measures instead.
//!
//! The pool shares a loop the first time it meets it, and works out from the chunks the starting
//! thread ran how long the whole loop takes one core. When that is below [`SHORT`], the next run of
//! the same loop, with no more iterations, starts on its own thread and wakes nobody. It looks
//! at the clock as it goes, and wakes the workers for the chunks left as soon as it has taken
//! [`LONGEST_ALONE`], so a loop whose iterations have become longer loses one short stretch
//! once.
//!
//! Only who runs a chunk depends on the clock. The chunks and the order their results are
//! combined in do not, so no result does either.

use super::{ChunkBody, Task};
use std::time::{Duration, Instant};

/// The longest a whole loop may take one core and still run on its own thread next time.
///
/// Four cores need a quarter of the loop's time and the 15 to 40 microseconds it takes to wake
/// them, so they win from between 20 and 45 microseconds on, less where waking them is cheaper.
pub(super) const SHORT: Duration = Duration::from_micros(20);

/// How long a loop that was short runs on its own thread before the workers are woken after all.
/// Twice [`SHORT`], so that a loop near the limit does not wake them for its last chunks.
pub(super) const LONGEST_ALONE: Duration = Duration::from_micros(40);

/// How many loops the pool remembers: more than the inner parts of any program run in turn, and
/// 6 KiB. Two loops that share a place take it from each other, and are then always shared.
const PLACES: usize = 256;

/// A loop that was short: its body, which tells it from every other loop of the program, and
/// how many iterations it had.
#[derive(Clone, Copy)]
struct Seen {
    /// The compiled body.
    body: ChunkBody,
    /// The most iterations it has run with while short.
    iterations: i64,
}

/// The most chunks a thread takes at once from a loop that is shared. A sixty-fourth of the
/// largest loop, so that a stretch whose chunks suddenly take long keeps few of them from the
/// other threads.
const MOST_AT_ONCE: i64 = 16;

/// How long the chunks a thread takes at once should last: long beside the tenth of a
/// microsecond that taking them costs, short beside waking a thread.
const AT_ONCE: Duration = Duration::from_micros(3);

/// How many chunks a thread takes from a loop at once, and for how long it goes on.
pub(super) struct Pace {
    /// How many chunks it takes next.
    stretch: i64,
    /// The most it may take.
    most: i64,
    /// Whether the thread runs the loop on its own, and only for [`LONGEST_ALONE`].
    alone: bool,
    /// When it took the last chunks, or, alone, its first.
    since: Instant,
}

impl Pace {
    /// The pace of a thread that starts on a loop of `chunks` chunks.
    ///
    /// Alone nobody competes for the counter, but reading the clock takes as long as a short
    /// chunk, so it is read 32 times a loop at most.
    pub(super) fn new(chunks: i64, alone: bool) -> Self {
        let most = if alone {
            (chunks / 32).max(1)
        } else {
            (chunks / 64).clamp(1, MOST_AT_ONCE)
        };
        Self {
            stretch: if alone { most } else { 1 },
            most,
            alone,
            since: Instant::now(),
        }
    }

    /// How many chunks to take next.
    pub(super) fn stretch(&self) -> i64 {
        self.stretch
    }

    /// Settles the next stretch from how long the last one took. Whether the thread takes one at
    /// all: always, except alone for too long.
    pub(super) fn goes_on(&mut self) -> bool {
        if self.alone {
            return self.since.elapsed() < LONGEST_ALONE;
        }
        if self.most > 1 {
            let now = Instant::now();
            self.stretch = if now - self.since < AT_ONCE {
                (self.stretch * 2).min(self.most)
            } else {
                (self.stretch / 2).max(1)
            };
            self.since = now;
        }
        true
    }
}

/// The loops that were short when they last ran.
pub(super) struct ShortLoops {
    /// Each loop at the place its body's address gives, or `None`.
    places: [Option<Seen>; PLACES],
}

impl ShortLoops {
    /// No loop met yet.
    pub(super) const fn new() -> Self {
        Self {
            places: [None; PLACES],
        }
    }

    /// The place of the loop with this `body`. Compiled functions start at multiples of 16.
    fn place(body: ChunkBody) -> usize {
        let address = body as usize >> 4;
        (address ^ (address >> 8)) % PLACES
    }

    /// Whether `task` should start on its own thread: it was short the last time it ran, with at
    /// least as many iterations.
    ///
    /// Never in a race-check build, whose purpose is that the threads take turns.
    pub(super) fn holds(&self, task: &Task) -> bool {
        !cfg!(feature = "race-check")
            && self.places[Self::place(task.body)].is_some_and(|seen| {
                std::ptr::fn_addr_eq(seen.body, task.body) && task.iterations <= seen.iterations
            })
    }

    /// Remembers that `ran` of the `chunks` chunks of `task` took one thread `time`, from which
    /// the time of them all follows. Nothing is learned from a thread that ran none.
    pub(super) fn note(&mut self, task: &Task, chunks: i64, ran: i64, time: Duration) {
        let whole = time.as_nanos() * u128::from(chunks.unsigned_abs());
        let short = whole < SHORT.as_nanos() * u128::from(ran.unsigned_abs());
        if ran == 0 || (short && self.holds(task)) {
            return;
        }
        let place = &mut self.places[Self::place(task.body)];
        if short {
            *place = Some(Seen {
                body: task.body,
                iterations: task.iterations,
            });
        } else if place.is_some_and(|seen| std::ptr::fn_addr_eq(seen.body, task.body)) {
            *place = None;
        }
    }
}

#[cfg(test)]
#[cfg(not(feature = "race-check"))]
#[allow(unsafe_code, reason = "a loop's body is an unsafe function")]
mod tests {
    use super::super::run;
    use super::*;
    use std::collections::HashSet;
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::time::Instant;

    /// A loop body that does nothing.
    ///
    /// # Safety
    ///
    /// Always sound: it reads nothing.
    unsafe extern "C" fn nothing(_: *mut c_void, _: i64, _: i64, _: i64) {}

    /// A loop of `iterations` empty iterations.
    fn empty(iterations: i64) -> Task {
        Task {
            body: nothing,
            context: std::ptr::null_mut(),
            iterations,
        }
    }

    #[test]
    fn a_loop_is_short_once_it_has_run_in_less_than_the_limit() {
        let mut loops = ShortLoops::new();
        assert!(!loops.holds(&empty(100)));
        // A quarter of the chunks took 4 microseconds, so all take 16.
        loops.note(&empty(100), 100, 25, Duration::from_micros(4));
        assert!(loops.holds(&empty(100)));
        assert!(loops.holds(&empty(8)));
        assert!(!loops.holds(&empty(101)), "more iterations may take longer");
        loops.note(&empty(100), 100, 0, Duration::from_micros(500));
        assert!(
            loops.holds(&empty(100)),
            "a thread with no chunk knows nothing"
        );
        loops.note(&empty(100), 100, 25, Duration::from_micros(6));
        assert!(!loops.holds(&empty(100)), "24 microseconds are too long");
    }

    #[test]
    fn a_shorter_run_does_not_forget_the_longer_one() {
        let mut loops = ShortLoops::new();
        loops.note(&empty(100), 100, 100, Duration::from_micros(5));
        loops.note(&empty(8), 8, 8, Duration::from_micros(1));
        assert!(loops.holds(&empty(100)));
    }

    #[test]
    fn a_short_loop_that_turns_long_gets_the_other_threads() {
        if std::thread::available_parallelism().map_or(1, usize::from) == 1 {
            return;
        }
        let pause = Mutex::new(Duration::ZERO);
        let threads = Mutex::new(HashSet::new());
        let body = |_| {
            let pause = *pause.lock().unwrap();
            if !pause.is_zero() {
                std::thread::sleep(pause);
                threads.lock().unwrap().insert(std::thread::current().id());
            }
        };
        for _ in 0..50 {
            run(32, &body);
        }
        *pause.lock().unwrap() = Duration::from_millis(5);
        let start = Instant::now();
        run(32, &body);
        assert!(threads.lock().unwrap().len() > 1, "{:?}", start.elapsed());
    }
}
