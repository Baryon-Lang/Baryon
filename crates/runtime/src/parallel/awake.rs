//! How a worker waits for the next loop: it looks for one for a moment before it sleeps.
//!
//! Waking a sleeping thread takes the system 15 to 40 microseconds, and a program that runs one
//! short loop after another paid that for each: a call that measures a few stars in three loops
//! took longer on four cores than on one. A worker that has just worked on a loop is awake, and
//! the next loop often follows within microseconds, so it keeps looking for [`LOOKING`] and
//! starts on such a loop at once. A program with no loop to follow loses nothing it would have
//! used: its own thread goes on, and the others sleep once the moment is over.
//!
//! The number of the newest job is held here a second time, outside the lock, so that looking
//! takes no lock that the thread publishing a job needs. It says only that there is a job; the
//! worker still takes the job itself under the lock.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How long a worker looks for the next loop before it sleeps: about as long as waking it takes,
/// so looking in vain never costs a core much more than the sleep would have cost the program.
/// Looking longer, 100 or 300 microseconds, gained nothing more.
///
/// Helgrind does not follow atomic values, so a race-check build does not look at all.
pub(super) const LOOKING: Duration =
    Duration::from_micros(if cfg!(feature = "race-check") { 0 } else { 30 });

/// The generation of the newest job on the board, as the workers read it without the board's lock.
pub(super) struct Newest(AtomicU64);

impl Newest {
    /// No job published yet.
    pub(super) const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// Notes that the job of `generation` is on the board.
    pub(super) fn publish(&self, generation: u64) {
        self.0.store(generation, Ordering::Release);
    }

    /// Looks for a job newer than `seen` for at most `limit`, and returns whether there is one.
    pub(super) fn look(&self, seen: u64, limit: Duration) -> bool {
        if limit.is_zero() {
            return false;
        }
        let began = Instant::now();
        while self.0.load(Ordering::Acquire) == seen {
            if began.elapsed() >= limit {
                return false;
            }
            std::hint::spin_loop();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_job_is_seen_at_once() {
        let newest = Newest::new();
        newest.publish(4);
        assert!(newest.look(3, Duration::from_hours(1)));
    }

    #[test]
    fn a_job_published_while_looking_is_seen() {
        let newest = Newest::new();
        std::thread::scope(|scope| {
            let looking = scope.spawn(|| newest.look(0, Duration::from_hours(1)));
            newest.publish(1);
            assert!(looking.join().unwrap());
        });
    }

    #[test]
    fn looking_ends_when_no_job_comes() {
        let newest = Newest::new();
        newest.publish(7);
        assert!(!newest.look(7, Duration::from_micros(50)));
        assert!(!newest.look(7, Duration::ZERO));
    }
}
