//! Warnings inside a `prange` loop (decision 0082, rule 6, roadmap 1.7.24).
//!
//! The chunks of a loop run on several threads at once, in an order that depends on the thread
//! count. A `warn` in a chunk therefore decides nothing that depends on order: the chunk applies
//! a copy of the filters the loop's thread had when the loop began, drops what they ignore, and
//! holds the rest with the action they chose. When the loop ends, the loop's thread takes the
//! held warnings chunk by chunk, which is iteration order since chunks are contiguous runs of
//! iterations, and shows, records or panics on each exactly as it would have in a plain loop:
//! the show-once actions consult its own registries, and a `catch_warnings(record=True)` block
//! around the loop records them. The output is the same on one core and on a hundred.
//!
//! The `"error"` action is held too, so the panic names the first such warning in iteration
//! order, after the warnings before it are shown. A `catch_warnings` block inside the body
//! works on its thread's copy of the filters, and one that records keeps the body's warnings
//! itself.
//!
//! A log that a `catch_warnings(record=True)` block started before the loop can be read in the
//! body, and holds what it held as the loop began: the loop's own warnings reach it when the
//! loop ends (issue #2284). The chunks share those logs, so a log started in the body gets a
//! number none of them has.
//!
//! A chunk may call a function with a loop of its own, and when the outer loop has a single
//! chunk, the inner one runs on every core. Its chunks start with the outer chunk's filters and
//! logs, and its warnings go to that chunk when it ends.
//!
//! A counted warning, [`Message::Counted`], is kept once for the whole loop with the number of
//! times it was issued, and shown once with that number where it was first issued. So
//! `erfa.utctai` called in a loop over many dates warns as `pyerfa` does over an array:
//! `ERFA function "utctai" yielded 512 of "dubious year (Note 3)"` (decision 0082, rule 8).
//!
//! A plain warning that a chunk repeats is held once, when its action shows it once: a loop of
//! twenty million iterations that all warn the same holds a few entries, not twenty million.
//! Under `"always"` every one is shown, so every one is held.
//!
//! A loop costs nothing measurable until a chunk warns: [`LoopWarnings::new`] shares the loop
//! thread's filters and logs only when that thread has some, each thread sets up once per loop and
//! makes its own state on its first warning, and moving to the next chunk is one thread-local
//! write.

use super::{
    Action, Filter, Logs, Message, Record, STATE, State, Warning, finish, module_of, records,
};
use crate::Location;
// A race-check build uses POSIX thread locks, which Helgrind follows (`parallel/pthread.rs`).
#[cfg(feature = "race-check")]
use crate::parallel::pthread::Mutex;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
#[cfg(not(feature = "race-check"))]
use std::sync::Mutex;
use std::sync::{Arc, PoisonError};

/// A warning a chunk held back for the loop's thread.
#[derive(Debug)]
struct Held {
    /// The text passed to `warn`, or a counted warning's text before its number.
    message: Arc<str>,
    /// A counted warning's text after its number, and the number; `None` for a plain warning.
    counted: Option<(String, u64)>,
    /// The category's qualified name.
    category: String,
    /// Where the warning is blamed.
    location: &'static Location,
    /// What the chunk's filters chose for it: never [`Action::Ignore`].
    action: Action,
}

impl Held {
    /// Whether this holds the counted warning `message` of `category`, issued at `location`.
    fn counts(&self, message: Message<'_>, category: &str, location: &'static Location) -> bool {
        let Message::Counted { before, after } = message else {
            return false;
        };
        std::ptr::eq(self.location, location)
            && *self.message == *before
            && self.category == category
            && self.counted.as_ref().is_some_and(|(held, _)| held == after)
    }

    /// Adds the counted warning `other` to this one when both are the same warning, or gives
    /// it back.
    fn absorb(&mut self, other: Held) -> Result<(), Held> {
        let same = self.action == other.action
            && std::ptr::eq(self.location, other.location)
            && self.message == other.message
            && self.category == other.category;
        match (&mut self.counted, &other.counted) {
            (Some((after, count)), Some((other_after, more))) if same && after == other_after => {
                *count += more;
                Ok(())
            }
            _ => Err(other),
        }
    }

    /// The whole text of the warning, with its number written in when it is counted.
    fn text(&self) -> String {
        match &self.counted {
            Some((after, count)) => format!("{}{count}{after}", self.message),
            None => self.message.to_string(),
        }
    }
}

/// What the chunks of a loop start with: the state of the loop's thread as the loop began.
#[derive(Debug)]
struct Start {
    /// The thread's filters, or `None` when it has set none, so a chunk starts from the defaults
    /// as the thread would.
    filters: Option<Vec<Filter>>,
    /// The logs of the thread's `catch_warnings(record=True)` blocks, which the body may read.
    logs: Logs,
}

impl Start {
    /// What a loop that the thread with `state` runs starts with, or `None` when that is
    /// nothing but the defaults.
    fn of(state: &State) -> Option<Arc<Self>> {
        (state.filters.is_some() || !state.logs.is_empty()).then(|| {
            Arc::new(Self {
                filters: state.filters.clone(),
                logs: state.logs.clone(),
            })
        })
    }
}

/// The warnings side of one `prange` loop: what its chunks start with, and the warnings they
/// held, by chunk.
pub(crate) struct LoopWarnings {
    /// What the chunks start with, or `None` when that is the defaults. [`replay`](Self::replay)
    /// empties the lock, so that the logs are the loop thread's alone again before it adds to
    /// them: a thread that wakes late may keep the loop itself for longer.
    start: Option<Mutex<Option<Arc<Start>>>>,
    /// Each chunk that held a warning, in the order they finished.
    held: Mutex<Vec<Kept>>,
}

/// What one chunk held.
struct Kept {
    /// The chunk's index.
    index: i64,
    /// The chunk's [`refiltered`](Chunk::refiltered). A chunk that is handed these warnings by a
    /// loop it ran takes it over, as equal ones among them may have different actions (issue
    /// #2350).
    refiltered: bool,
    /// Its warnings, in iteration order.
    held: Vec<Held>,
}

/// Takes the lock once before the list is freed, in a race-check build only.
///
/// The last thread to let go of the loop frees the list, which the loop's thread emptied in
/// [`replay`](LoopWarnings::replay). The count of the loop's `Arc` orders the two, and Helgrind
/// does not follow it, so it would report the free as a race with the emptying (issue #2281).
#[cfg(feature = "race-check")]
impl Drop for LoopWarnings {
    fn drop(&mut self) {
        drop(self.held.lock().unwrap_or_else(PoisonError::into_inner));
    }
}

/// The texts of warnings, shared with the entries that hold them.
type Texts = HashSet<Arc<str>>;

/// The plain warnings a thread's chunks hold that need no second entry, looked up without
/// making a copy of the text: by the address of the place, the category, then the text.
#[derive(Debug, Default)]
struct Repeats(HashMap<usize, Vec<(String, Texts)>>);

impl Repeats {
    /// Whether the warning `message` of `category` at `location` is held already.
    fn holds(&self, message: &str, category: &str, location: &'static Location) -> bool {
        self.0
            .get(&std::ptr::from_ref(location).addr())
            .is_some_and(|categories| {
                categories
                    .iter()
                    .any(|(held, messages)| held == category && messages.contains(message))
            })
    }

    /// Adds the warning `message` of `category` at `location`, now held.
    fn add(&mut self, message: Arc<str>, category: &str, location: &'static Location) {
        let categories = self
            .0
            .entry(std::ptr::from_ref(location).addr())
            .or_default();
        match categories.iter_mut().find(|(held, _)| held == category) {
            Some((_, messages)) => {
                messages.insert(message);
            }
            None => categories.push((category.to_owned(), HashSet::from([message]))),
        }
    }
}

/// The warnings of the chunks this thread is running, while it runs a loop's chunks.
#[derive(Debug)]
pub(crate) struct Chunk {
    /// The index of the chunk the thread is running.
    index: i64,
    /// What the chunk starts with, or `None` for the defaults.
    start: Option<Arc<Start>>,
    /// The thread's own state for this loop, made on its first warning or filter change and
    /// kept from one of its chunks to the next, as a plain loop keeps one state throughout.
    state: Option<State>,
    /// Whether the body, or that of a loop inside it, changed the filters or opened a
    /// `catch_warnings` block, so that two equal warnings may get different actions.
    refiltered: bool,
    /// The warnings the current chunk held, in iteration order.
    held: Vec<Held>,
    /// The warnings held once by this chunk or by one the thread ran before it, which comes
    /// earlier in iteration order.
    repeats: Repeats,
}

impl Chunk {
    /// The thread's state for the loop, made from the loop's start the first time.
    fn state(&mut self) -> &mut State {
        let start = self.start.as_deref();
        self.state.get_or_insert_with(|| State {
            filters: start.and_then(|start| start.filters.clone()),
            logs: start.map(|start| start.logs.clone()).unwrap_or_default(),
            ..State::default()
        })
    }

    /// Holds one more warning, or records it when a `catch_warnings(record=True)` block of the
    /// body is open. A warning equal to one held already is not held twice where showing it
    /// twice is not possible either.
    fn hold(&mut self, held: Held) {
        let text = held.text();
        let file = held.location.file();
        let module = module_of(&file);
        let warning = Warning {
            message: &text,
            category: &held.category,
            file: &file,
            module: &module,
            line: held.location.line(),
        };
        let state = self.state();
        if state.recording.is_some() && held.action != Action::Error {
            if let Ok(Some(_)) = state.apply(&warning, held.action) {
                state.record(&warning);
            }
            return;
        }
        if held.action == Action::Ignore {
            return;
        }
        // The first error ends the program, so a second is as needless as a second showing.
        if held.counted.is_none() && held.action != Action::Always && !self.refiltered {
            let (message, category) = (&held.message, &held.category);
            if self.repeats.holds(message, category, held.location) {
                return;
            }
            self.repeats
                .add(Arc::clone(message), category, held.location);
        }
        self.held.push(held);
    }
}

thread_local! {
    /// The chunk this thread is running, if it is running one.
    static CHUNK: RefCell<Option<Chunk>> = const { RefCell::new(None) };
}

impl LoopWarnings {
    /// The warnings of a loop the calling thread is about to run, `pooled` when several threads
    /// run its chunks, sharing the thread's filters and logs, or those of the chunk it is
    /// running. `None` when the thread is running a chunk and runs the inner loop alone too: that
    /// chunk then holds the inner loop's warnings as its own.
    pub(crate) fn new(pooled: bool) -> Option<Self> {
        let start = CHUNK.with_borrow(|chunk| match chunk {
            Some(_) if !pooled => None,
            Some(chunk) => Some(match &chunk.state {
                Some(state) => Start::of(state),
                None => chunk.start.clone(),
            }),
            None => Some(STATE.with_borrow(Start::of)),
        })?;
        Some(Self {
            start: start.map(|start| Mutex::new(Some(start))),
            held: Mutex::new(Vec::new()),
        })
    }

    /// Marks the calling thread as running chunks of this loop, before its first. Gives the
    /// chunk of an outer loop that it was running, for [`leave`](Self::leave) to go back to.
    pub(crate) fn enter(&self) -> Option<Chunk> {
        let start = self.start.as_ref().and_then(|start| {
            let start = start.lock().unwrap_or_else(PoisonError::into_inner);
            start.clone()
        });
        CHUNK.replace(Some(Chunk {
            index: 0,
            start,
            state: None,
            refiltered: false,
            held: Vec::new(),
            repeats: Repeats::default(),
        }))
    }

    /// Moves the calling thread on to chunk `index`, keeping what the chunk before held. This
    /// runs once per chunk, so it does no more than one thread-local write while no chunk
    /// warns.
    pub(crate) fn chunk(&self, index: i64) {
        CHUNK.with_borrow_mut(|chunk| {
            if let Some(chunk) = chunk {
                self.keep(chunk);
                // A thread takes its chunks in order. Were one to come early, its warnings would
                // be the first of their kind.
                if index < chunk.index {
                    chunk.repeats = Repeats::default();
                }
                chunk.index = index;
            }
        });
    }

    /// Marks the calling thread as done with this loop's chunks, keeping what the last held, and
    /// back in the chunk `outer` that [`enter`](Self::enter) gave.
    pub(crate) fn leave(&self, outer: Option<Chunk>) {
        if let Some(mut chunk) = CHUNK.replace(outer) {
            self.keep(&mut chunk);
        }
    }

    /// Takes the warnings `chunk` holds, if any, for [`replay`](Self::replay). This runs once per
    /// chunk, so the usual case, a chunk that held none, is only a test in the caller's own code.
    #[inline]
    fn keep(&self, chunk: &mut Chunk) {
        if !chunk.held.is_empty() {
            self.keep_held(chunk);
        }
    }

    /// Takes the warnings `chunk` holds, apart from [`keep`](Self::keep) so that the compiler
    /// builds the test there into its callers. With both in one function, a loop of many small
    /// chunks ran 2.7 percent more instructions (roadmap 1.9.2162).
    #[cold]
    fn keep_held(&self, chunk: &mut Chunk) {
        let kept = Kept {
            index: chunk.index,
            refiltered: chunk.refiltered,
            held: std::mem::take(&mut chunk.held),
        };
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(kept);
    }

    /// How many warnings the loop holds, for the tests.
    #[cfg(test)]
    pub(super) fn entries(&self) -> usize {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.iter().map(|kept| kept.held.len()).sum()
    }

    /// Shows, records or panics on every held warning in iteration order, on the loop's thread
    /// once every chunk has finished, or hands them to the chunk that thread is running.
    pub(crate) fn replay(&self) {
        if let Some(start) = &self.start {
            *start.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
        let mut held =
            std::mem::take(&mut *self.held.lock().unwrap_or_else(PoisonError::into_inner));
        held.sort_unstable_by_key(|kept| kept.index);
        if held.iter().any(|kept| kept.refiltered) {
            CHUNK.with_borrow_mut(|chunk| {
                if let Some(chunk) = chunk {
                    chunk.refiltered = true;
                }
            });
        }
        for held in merged(held.into_iter().flat_map(|kept| kept.held)) {
            let Some(held) = CHUNK.with_borrow_mut(|chunk| match chunk {
                Some(chunk) => {
                    chunk.hold(held);
                    None
                }
                None => Some(held),
            }) else {
                continue;
            };
            let file = held.location.file();
            let module = module_of(&file);
            let text = held.text();
            let warning = Warning {
                message: &text,
                category: &held.category,
                file: &file,
                module: &module,
                line: held.location.line(),
            };
            let decided = STATE.with_borrow_mut(|state| state.apply(&warning, held.action));
            finish(&warning, decided, held.location);
        }
    }
}

/// The warnings `held`, in iteration order, with each counted warning kept once, where it was
/// first issued, with the sum of its numbers.
fn merged(held: impl Iterator<Item = Held>) -> Vec<Held> {
    let mut plain = Vec::new();
    // Where each counted warning is in `plain`: a loop has few that differ.
    let mut counted: Vec<usize> = Vec::new();
    for next in held {
        let is_counted = next.counted.is_some();
        let left = counted.iter().try_fold(next, |next, &place| {
            match plain
                .get_mut(place)
                .map(|kept: &mut Held| kept.absorb(next))
            {
                Some(Err(next)) => Ok(next),
                _ => Err(()),
            }
        });
        if let Ok(next) = left {
            if is_counted {
                counted.push(plain.len());
            }
            plain.push(next);
        }
    }
    plain
}

/// Runs `change` on the state of the chunk this thread is running, as filter changes and
/// `catch_warnings` blocks in a loop body do, or gives `change` back outside a chunk.
pub(super) fn with_chunk<T, Change: FnOnce(&mut State) -> T>(change: Change) -> Result<T, Change> {
    CHUNK.with_borrow_mut(|chunk| match chunk.as_mut() {
        Some(chunk) => {
            chunk.refiltered = true;
            Ok(change(chunk.state()))
        }
        None => Err(change),
    })
}

/// Gives `read` the warnings of the log numbered `log` as the chunk this thread is running sees
/// it, or gives `read` back outside a chunk. Reading changes nothing in the chunk.
pub(super) fn with_chunk_log<T, Read: FnOnce(&[Record]) -> T>(
    log: usize,
    read: Read,
) -> Result<T, Read> {
    CHUNK.with_borrow(|chunk| {
        let Some(chunk) = chunk else {
            return Err(read);
        };
        let logs = match (&chunk.state, &chunk.start) {
            (Some(state), _) => &state.logs,
            (None, Some(start)) => &start.logs,
            (None, None) => return Ok(read(&[])),
        };
        Ok(read(records(logs, log)))
    })
}

/// Holds a warning for the loop's thread when this thread is running a chunk, and gives
/// whether it did. A `catch_warnings(record=True)` block inside the body records the warning
/// at once instead, as a plain loop would.
pub(super) fn hold(message: Message<'_>, category: &str, location: &'static Location) -> bool {
    CHUNK.with_borrow_mut(|chunk| {
        let Some(chunk) = chunk.as_mut() else {
            return false;
        };
        if !chunk.refiltered {
            if let Message::Plain(text) = message
                && chunk.repeats.holds(text, category, location)
            {
                return true;
            }
            let mut held = chunk.held.iter_mut();
            let same = held.find(|held| held.counts(message, category, location));
            if let Some((_, count)) = same.and_then(|held| held.counted.as_mut()) {
                *count += 1;
                return true;
            }
        }
        let text = message.text();
        let file = location.file();
        let module = module_of(&file);
        let warning = Warning {
            message: &text,
            category,
            file: &file,
            module: &module,
            line: location.line(),
        };
        let action = chunk.state().action(&warning);
        if action != Action::Ignore {
            let (text, counted) = match message {
                Message::Plain(text) => (text, None),
                Message::Counted { before, after } => (before, Some((after.to_owned(), 1))),
            };
            chunk.hold(Held {
                message: Arc::from(text),
                counted,
                category: category.to_owned(),
                location,
                action,
            });
        }
        true
    })
}
