//! What the pool remembers of the loops it ran, so that short work is not spent on sharing it.
//!
//! Waking the workers costs the thread that starts a loop 15 to 40 microseconds on four cores,
//! and more on a larger machine, however little the loop does. A library function whose loop
//! pays for itself on a large image lost that time on every small one: labelling 32 by 32 pixels
//! took 42 microseconds where 0.5.0 took 4 (roadmap 2.48). Then each chunk a thread takes costs
//! it a tenth of a microsecond when several cores change the counter at once, which for 1,024
//! tiny chunks was longer than their work. Neither the compiler nor the function knows how long a
//! loop will take, but a program that runs many short loops runs the same few again and again, so
//! the pool measures instead.
//!
//! The first run of a loop is shared, a chunk at a time. What it learns decides the [`Start`] of
//! the next: when all its chunks were short, threads take several at once, and when the
//! whole loop would have taken one core less than [`SHORT`], it starts on its own thread and
//! wakes nobody. That thread looks at the clock as it goes, and wakes the workers for the chunks
//! left as soon as it has taken [`LONGEST_ALONE`]. So a loop whose iterations have become longer
//! loses one short stretch, once; and a loop with a long chunk, such as one that works only on
//! the few rows that hold a star, is always shared a chunk at a time.
//!
//! A shared run can make a tiny loop look long. Workers that are awake (`awake.rs`) join it at once,
//! and then most of its time goes into cache lines that the cores take from each other: 1,000
//! numbers that one core writes in half a microsecond seemed to need 20 to 60. So a loop that a
//! shared run finds only somewhat long is started alone once, to see how long it takes one core
//! undisturbed, and again after every [`UNTIL_NEXT_TRY`] shared runs. [`LONGEST_ALONE`] keeps
//! what that costs a loop that is long after all to less than a hundredth.
//!
//! Only who runs a chunk depends on the clock. The chunks and the order their results are
//! combined in do not, so no result does either.

use super::{ChunkBody, Task};
use std::time::{Duration, Instant};

/// The longest a whole loop may take one core and still run on its own thread next time.
///
/// Four cores need a quarter of the loop's time and the 15 to 40 microseconds it takes to wake
/// them, so they win from between 20 and 45 microseconds on, less where waking them is cheaper.
const SHORT: Duration = Duration::from_micros(20);

/// How long a loop that was short runs on its own thread before the workers are woken after all.
/// Twice [`SHORT`], so that a loop near the limit does not wake them for its last chunks.
const LONGEST_ALONE: Duration = Duration::from_micros(40);

/// The longest that a shared run may make a loop look and still leave it in doubt, so that it is
/// tried alone: well above the 60 microseconds that sharing makes of the tiniest loops.
const DOUBTFUL: Duration = Duration::from_micros(320);

/// How many shared runs follow a try alone that showed a loop to be long, before the next try.
const UNTIL_NEXT_TRY: u8 = 100;

/// How long the chunks a thread takes at once should last: long beside the tenth of a
/// microsecond that taking them costs, short beside waking a thread.
const AT_ONCE: Duration = Duration::from_micros(3);

/// The most chunks a thread takes at once from a loop that is shared: a sixty-fourth of the
/// largest loop, so that one whose chunks suddenly take long keeps few from the other threads.
const MOST_AT_ONCE: i64 = 16;

/// How many loops the pool remembers: more than the inner parts of any program run in turn, and
/// 6 KiB. Two loops that share a place take it from each other, and each runs as if new.
const PLACES: usize = 256;

/// How a run of a loop starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Start {
    /// On every core, each thread taking one chunk at a time.
    OneAtOnce,
    /// On every core, each thread taking several chunks at once while they are short.
    SeveralAtOnce,
    /// On the thread that starts it, which wakes the others after [`LONGEST_ALONE`].
    Alone,
    /// On the thread that starts it to the end, without a look at the clock: there are no other
    /// threads, or they are busy with the loop around it.
    Unshared,
}

/// A loop whose chunks were all short: its body, which tells it from every other loop of the
/// program, and the runs that were short as a whole.
#[derive(Clone, Copy)]
struct Seen {
    /// The compiled body.
    body: ChunkBody,
    /// The most iterations it has run with in less than [`SHORT`], or 0.
    short: i64,
    /// How many shared runs are left until it is tried alone, or `None` when nothing is in doubt.
    next_try: Option<u8>,
}

/// The loops whose chunks were all short when they last ran.
pub(super) struct KnownLoops {
    /// Each loop at the place its body's address gives, or `None`.
    places: [Option<Seen>; PLACES],
}

impl KnownLoops {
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

    /// What is known of the loop with this `body`.
    fn seen(&self, body: ChunkBody) -> Option<Seen> {
        self.places[Self::place(body)].filter(|seen| std::ptr::fn_addr_eq(seen.body, body))
    }

    /// How `task` should start: alone when it was short the last time, with at least as many
    /// iterations, or when it is time to try it alone.
    ///
    /// Always one at a time in a race-check build, whose purpose is that the threads take turns.
    pub(super) fn start(&self, task: &Task) -> Start {
        match self.seen(task.body) {
            _ if cfg!(feature = "race-check") => Start::OneAtOnce,
            None => Start::OneAtOnce,
            Some(seen) if task.iterations <= seen.short => Start::Alone,
            Some(seen) if seen.next_try == Some(0) => Start::Alone,
            Some(_) => Start::SeveralAtOnce,
        }
    }

    /// Remembers a run of `task` that began as `start` says: `ran` of its `chunks` chunks took one thread `time`, from which
    /// the time of them all follows, and `longest` is the longest that chunks taken at once
    /// took any thread.
    pub(super) fn note(
        &mut self,
        task: &Task,
        start: Start,
        chunks: i64,
        ran: i64,
        time: Duration,
        longest: Duration,
    ) {
        let seen = self.seen(task.body);
        if longest >= SHORT {
            if seen.is_some() {
                self.places[Self::place(task.body)] = None;
            }
            return;
        }
        let whole = time.as_nanos() * u128::from(chunks.unsigned_abs());
        let limit = |time: Duration| time.as_nanos() * u128::from(ran.unsigned_abs());
        let (mut short, mut next_try) = seen.map_or((0, None), |seen| (seen.short, seen.next_try));
        if ran == 0 {
            // The thread came too late for a chunk, and knows nothing of the whole.
        } else if whole < limit(SHORT) {
            short = short.max(task.iterations);
            next_try = None;
        } else {
            if task.iterations <= short {
                short = 0;
            }
            next_try = match next_try {
                _ if start == Start::Alone => Some(UNTIL_NEXT_TRY),
                None if whole < limit(DOUBTFUL) => Some(0),
                next_try => next_try.map(|runs| runs.saturating_sub(1)),
            };
        }
        self.places[Self::place(task.body)] = Some(Seen {
            body: task.body,
            short,
            next_try,
        });
    }
}

/// How many chunks a thread takes from a loop at once, and for how long it goes on.
pub(super) struct Pace {
    /// How the run started, or how it goes on once the workers are awake.
    start: Start,
    /// How many chunks it takes next.
    stretch: i64,
    /// The most it may take.
    most: i64,
    /// When it took its first chunks and when the last ones, or `None` when nothing depends on it.
    clock: Option<(Instant, Instant)>,
    /// The chunks left when the thread is alone, counting those it takes next.
    left: i64,
    /// The longest that chunks taken at once have lasted.
    longest: Duration,
}

impl Pace {
    /// The pace of a thread that starts on a loop of `chunks` chunks.
    ///
    /// Reading the clock can take longer than a short chunk: once for each of the 90 chunks of a
    /// loop over 90 numbers doubled the time of `docs/examples/conjugate_gradient.byn` on one core.
    /// So a thread alone takes ever more chunks between two looks while they are short, but at most
    /// a quarter of those left, so that the last ones find the other threads if they turn long: 100
    /// iterations whose last tenth did took 5.8 to 7.4 ms without that limit and 2 with it. An
    /// unshared loop has no clock.
    pub(super) fn new(chunks: i64, start: Start) -> Self {
        let most = match start {
            Start::OneAtOnce => 1,
            Start::SeveralAtOnce => (chunks / 64).clamp(1, MOST_AT_ONCE),
            Start::Alone | Start::Unshared => chunks,
        };
        let shared = start != Start::Unshared;
        Self {
            start,
            stretch: if shared { 1 } else { most },
            most,
            left: chunks,
            clock: shared.then(Instant::now).map(|now| (now, now)),
            longest: Duration::ZERO,
        }
    }

    /// How many chunks to take next.
    pub(super) fn stretch(&self) -> i64 {
        self.stretch
    }

    /// The longest that chunks taken at once have lasted.
    pub(super) fn longest(&self) -> Duration {
        self.longest
    }

    /// Settles the next stretch from how long the last one took. Whether the thread takes one at
    /// all: always, except alone for too long.
    pub(super) fn goes_on(&mut self) -> bool {
        let Some((began, took)) = self.clock else {
            return true;
        };
        let now = Instant::now();
        let lasted = now - took;
        self.clock = Some((began, now));
        self.longest = self.longest.max(lasted);
        if self.start == Start::Alone {
            self.left -= self.stretch;
            self.most = (self.left / 4).max(1);
        }
        self.stretch = if lasted < AT_ONCE {
            (self.stretch * 2).min(self.most)
        } else {
            (self.stretch / 2).max(1)
        };
        self.start != Start::Alone || now - began < LONGEST_ALONE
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

    /// The time of a chunk that is short.
    const LITTLE: Duration = Duration::from_micros(1);

    #[test]
    fn a_loop_is_short_once_it_has_run_in_less_than_the_limit() {
        let mut loops = KnownLoops::new();
        assert_eq!(loops.start(&empty(100)), Start::OneAtOnce);
        // A quarter of the chunks took 4 microseconds, so all take 16.
        loops.note(
            &empty(100),
            Start::OneAtOnce,
            100,
            25,
            Duration::from_micros(4),
            LITTLE,
        );
        assert_eq!(loops.start(&empty(100)), Start::Alone);
        assert_eq!(loops.start(&empty(8)), Start::Alone);
        // More iterations may take longer.
        assert_eq!(loops.start(&empty(101)), Start::SeveralAtOnce);
        // A thread that ran no chunk knows nothing.
        loops.note(
            &empty(100),
            Start::Alone,
            100,
            0,
            Duration::from_micros(500),
            LITTLE,
        );
        assert_eq!(loops.start(&empty(100)), Start::Alone);
        // 24 microseconds are too long, but its chunks are short.
        loops.note(
            &empty(100),
            Start::Alone,
            100,
            25,
            Duration::from_micros(6),
            LITTLE,
        );
        assert_eq!(loops.start(&empty(100)), Start::SeveralAtOnce);
    }

    #[test]
    fn a_loop_with_a_long_chunk_is_shared_one_at_a_time() {
        let mut loops = KnownLoops::new();
        loops.note(&empty(100), Start::OneAtOnce, 100, 25, LITTLE, LITTLE);
        assert_eq!(loops.start(&empty(100)), Start::Alone);
        // The starting thread met only short ones; another had a long one.
        loops.note(
            &empty(100),
            Start::Alone,
            100,
            25,
            LITTLE,
            Duration::from_micros(90),
        );
        assert_eq!(loops.start(&empty(100)), Start::OneAtOnce);
    }

    #[test]
    fn a_shorter_run_does_not_forget_the_longer_one() {
        let mut loops = KnownLoops::new();
        loops.note(
            &empty(100),
            Start::Alone,
            100,
            100,
            Duration::from_micros(5),
            LITTLE,
        );
        loops.note(&empty(8), Start::Alone, 8, 8, LITTLE, LITTLE);
        assert_eq!(loops.start(&empty(100)), Start::Alone);
    }

    #[test]
    fn a_loop_that_sharing_made_look_long_is_tried_alone() {
        let mut loops = KnownLoops::new();
        let microseconds = Duration::from_micros;
        // A quarter of the chunks took 10 microseconds, so all seem to take 40.
        loops.note(
            &empty(100),
            Start::OneAtOnce,
            100,
            25,
            microseconds(10),
            LITTLE,
        );
        assert_eq!(loops.start(&empty(100)), Start::Alone);
        // Alone it is short, and stays alone.
        loops.note(&empty(100), Start::Alone, 100, 100, LITTLE, LITTLE);
        assert_eq!(loops.start(&empty(100)), Start::Alone);
    }

    #[test]
    fn a_loop_that_is_long_alone_is_tried_again_after_many_runs() {
        let mut loops = KnownLoops::new();
        let ran = Duration::from_micros(10);
        loops.note(&empty(100), Start::OneAtOnce, 100, 25, ran, LITTLE);
        // Its 40 microseconds alone were over before the end, so the others took the rest.
        loops.note(&empty(100), Start::Alone, 100, 20, ran, LITTLE);
        for _ in 0..UNTIL_NEXT_TRY {
            assert_eq!(loops.start(&empty(100)), Start::SeveralAtOnce);
            loops.note(&empty(100), Start::SeveralAtOnce, 100, 25, ran, LITTLE);
        }
        assert_eq!(loops.start(&empty(100)), Start::Alone);
        // One that takes a millisecond is not in doubt.
        let mut loops = KnownLoops::new();
        loops.note(&empty(100), Start::OneAtOnce, 100, 25, 25 * ran, LITTLE);
        assert_eq!(loops.start(&empty(100)), Start::SeveralAtOnce);
    }

    #[test]
    fn a_thread_takes_more_chunks_while_they_are_short() {
        let mut pace = Pace::new(1024, Start::SeveralAtOnce);
        assert_eq!(pace.stretch(), 1);
        std::thread::sleep(AT_ONCE);
        assert!(pace.goes_on());
        assert_eq!(pace.stretch(), 1);
        assert!(pace.longest() >= AT_ONCE);
        assert_eq!(Pace::new(1024, Start::OneAtOnce).most, 1);
    }

    #[test]
    fn a_thread_alone_looks_at_the_clock_a_few_times() {
        let mut pace = Pace::new(1024, Start::Alone);
        let mut taken = 0;
        let mut looks = 0;
        while taken < 1024 && looks < 1024 {
            taken += pace.stretch();
            looks += 1;
            pace.goes_on();
        }
        assert!(looks < 200, "{looks} looks at the clock");
        std::thread::sleep(LONGEST_ALONE);
        assert!(!pace.goes_on());
    }

    #[test]
    fn a_thread_alone_leaves_most_of_the_last_chunks() {
        let mut pace = Pace::new(100, Start::Alone);
        let mut left = 100;
        while left > 4 {
            assert!(pace.stretch() <= (left / 4).max(1), "{left} left");
            left -= pace.stretch();
            pace.goes_on();
        }
    }

    #[test]
    fn an_unshared_loop_never_looks_at_the_clock() {
        let mut pace = Pace::new(1024, Start::Unshared);
        assert_eq!(pace.stretch(), 1024);
        assert!(pace.clock.is_none());
        std::thread::sleep(LONGEST_ALONE);
        assert!(pace.goes_on());
        assert_eq!(pace.longest(), Duration::ZERO);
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
