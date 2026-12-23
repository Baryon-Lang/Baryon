//! One `prange` loop being run: which chunks are taken, by whom, and when all have finished.
//!
//! Two things cost more than a short chunk does, so a loop of many short chunks avoids both:
//!
//! - **A turn at the shared counter.** With a turn for every chunk, 1,000 iterations of a few
//!   nanoseconds took 174 microseconds on four cores and 11 on one: the threads spent the time
//!   passing the counter from core to core. So a thread takes twice as many chunks as the last
//!   time while its turns stay under [`SHORT_TURN`], but never more than its share of a quarter of
//!   what is left, so that the threads still end together when the later chunks take longer.
//! - **Waking the workers.** That takes several microseconds, so the calling thread starts a loop
//!   of [`ALONE_CHUNKS`] or more by itself and wakes them only if the loop outlasts [`ALONE`].
//!
//! Neither changes a chunk's boundaries or the order the results are combined in, so neither
//! changes a result.

use super::{Chunk, Condvar, Mutex, Task, chunk, lock};
use crate::warnings::LoopWarnings;
use std::sync::PoisonError;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

/// A turn that took less than this makes the thread's next turn twice as many chunks. It is some
/// thirty times what a contended turn at the counter costs.
const SHORT_TURN: Duration = Duration::from_micros(5);

/// How long the calling thread runs a loop before it wakes the workers: about as long as they take
/// to wake.
const ALONE: Duration = Duration::from_micros(20);

/// The fewest chunks of a loop the calling thread starts alone. A chunk may take any time at all,
/// and the first one runs while no other thread helps, so it must be a small part of the loop.
const ALONE_CHUNKS: i64 = 64;

/// One loop being run: its task, the next chunk to take, and how many chunks are finished.
pub(super) struct Job {
    /// The loop.
    task: Task,
    /// How many chunks the loop has.
    chunks: i64,
    /// How many threads may run its chunks.
    threads: i64,
    /// The index of the next chunk no thread has taken yet; `chunks` when none is left.
    next: AtomicI64,
    /// How many chunks have finished running.
    finished: Mutex<i64>,
    /// Signalled when `finished` reaches `chunks`.
    all_finished: Condvar,
    /// The warnings its chunks hold for the loop's thread; `None` for a loop that a chunk runs
    /// alone, whose warnings that chunk holds.
    pub(super) warnings: Option<LoopWarnings>,
}

impl Job {
    /// A job for `task`, with no chunk taken yet, whose chunks `threads` threads may run.
    pub(super) fn new(task: Task, chunks: i64, threads: i64) -> Self {
        Self {
            task,
            chunks,
            threads,
            next: AtomicI64::new(0),
            finished: Mutex::new(0),
            all_finished: Condvar::new(),
            warnings: LoopWarnings::new(threads > 1),
        }
    }

    /// Takes the next `wanted` chunks, or fewer near the end of the loop: the first one and one past
    /// the last. `None` when no chunk is left. Those of one turn lie together, so the chunks taken and
    /// not finished are never more stretches than there are threads, which bounds the memory of the
    /// copies an accumulated array keeps (decision 0024).
    fn take(&self, wanted: i64) -> Option<(i64, i64)> {
        // `Relaxed` is enough: the counter only hands out distinct indices. Writes the body makes
        // are published by the `finished` mutex.
        let mut first = self.next.load(Ordering::Relaxed);
        while first < self.chunks {
            let share = (self.chunks - first) / (4 * self.threads);
            let end = first + wanted.min(share).max(1);
            match self
                .next
                .compare_exchange_weak(first, end, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return Some((first, end)),
                Err(taken) => first = taken,
            }
        }
        None
    }

    /// Takes chunks and runs them until none is left, then records how many this thread ran.
    ///
    /// # Safety
    ///
    /// Calling the task's body for any of its chunks, on this thread, while other threads run
    /// other chunks, is sound: the promise `baryon_rt_parallel_for`'s caller makes.
    #[allow(unsafe_code, reason = "calls the compiled loop body")]
    pub(super) unsafe fn work(&self) {
        // SAFETY: the caller's promise, passed on.
        unsafe { self.work_for(None) };
    }

    /// Runs the first chunks on the calling thread, before any other knows of the loop, for about
    /// [`ALONE`], and returns whether that was all of them. Runs none when the loop has fewer than
    /// [`ALONE_CHUNKS`], or in a race check, which must see the chunks run on several threads.
    ///
    /// # Safety
    ///
    /// As for [`work`](Self::work).
    #[allow(unsafe_code, reason = "calls the compiled loop body")]
    pub(super) unsafe fn start_alone(&self) -> bool {
        if self.chunks < ALONE_CHUNKS || cfg!(feature = "race-check") {
            return false;
        }
        // SAFETY: the caller's promise, passed on.
        unsafe { self.work_for(Some(ALONE)) };
        self.next.load(Ordering::Relaxed) == self.chunks
    }

    /// [`work`](Self::work), but with a `limit` takes no more chunks once that long has passed.
    ///
    /// # Safety
    ///
    /// As for [`work`](Self::work).
    #[allow(unsafe_code, reason = "calls the compiled loop body")]
    unsafe fn work_for(&self, limit: Option<Duration>) {
        let mut ran = 0;
        // Read once, so a chunk touches nothing beside the counter that other threads change.
        let warnings = self.warnings.as_ref();
        // The outer chunk to go back to, once this thread has a chunk to run. A thread that comes
        // too late for one must not touch the loop's start, which `replay` takes back.
        let mut outer = None;
        let mut wanted = 1;
        let started = Instant::now();
        let mut turn = started;
        while let Some((first, end_chunk)) = self.take(wanted) {
            if let (0, Some(warnings)) = (ran, warnings) {
                outer = warnings.enter();
            }
            for index in first..end_chunk {
                let Chunk { start, end, .. } = chunk(self.task.iterations, index);
                if let Some(warnings) = warnings {
                    warnings.chunk(index);
                }
                // SAFETY: `index` is a chunk of this task that no other thread took, and the caller
                // guarantees the body may run it here.
                unsafe { (self.task.body)(self.task.context, index, start, end) };
            }
            ran += end_chunk - first;
            let now = Instant::now();
            if limit.is_some_and(|limit| now - started >= limit) {
                break;
            }
            wanted = if now - turn < SHORT_TURN {
                2 * (end_chunk - first)
            } else {
                1
            };
            turn = now;
        }
        if ran > 0 {
            if let Some(warnings) = warnings {
                warnings.leave(outer);
            }
            let mut finished = lock(&self.finished);
            *finished += ran;
            if *finished == self.chunks {
                self.all_finished.notify_all();
            }
        }
    }

    /// Blocks until every chunk has finished. The mutex makes every write the body made on any
    /// thread visible to the caller once this returns.
    pub(super) fn wait(&self) {
        let mut finished = lock(&self.finished);
        while *finished < self.chunks {
            finished = self
                .all_finished
                .wait(finished)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
#[allow(unsafe_code, reason = "a task's body is an unsafe function")]
mod tests {
    use super::*;

    /// A body that does nothing.
    unsafe extern "C" fn nothing(_: *mut std::ffi::c_void, _: i64, _: i64, _: i64) {}

    /// Turns hand out every chunk once and in order, and never more at a time than a quarter of
    /// each thread's share of what is left, however many a thread wants.
    #[test]
    fn turns_cover_every_chunk_and_shrink_toward_the_end() {
        let task = Task {
            body: nothing,
            context: std::ptr::null_mut(),
            iterations: 1000,
        };
        let job = Job::new(task, 1000, 4);
        assert_eq!(job.take(1), Some((0, 1)));
        assert_eq!(job.take(8), Some((1, 9)));
        assert_eq!(job.take(1000), Some((9, 9 + 991 / 16)));
        let mut next = 9 + 991 / 16;
        while let Some((first, end)) = job.take(1000) {
            assert_eq!(first, next);
            assert_eq!(end - first, ((1000 - first) / 16).max(1));
            next = end;
        }
        assert_eq!(next, 1000);
        assert_eq!(job.take(1), None);
    }

    /// A loop of few chunks is not started alone, since its first chunk may be a large part of it.
    #[test]
    fn a_loop_of_few_chunks_wakes_the_workers_at_once() {
        let task = Task {
            body: nothing,
            context: std::ptr::null_mut(),
            iterations: 63,
        };
        let job = Job::new(task, 63, 4);
        // SAFETY: the body does nothing.
        assert!(!unsafe { job.start_alone() });
        assert_eq!(job.take(1), Some((0, 1)));
    }
}
