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
//! A loop costs nothing measurable until a chunk warns: [`LoopWarnings::new`] shares the loop
//! thread's filters only when that thread has set some, each thread sets up once per loop and
//! makes its own state on its first warning, and moving to the next chunk is one thread-local
//! write.

use super::{Action, Filter, STATE, State, Warning, finish, module_of};
use crate::Location;
use std::cell::RefCell;
use std::sync::{Arc, Mutex, PoisonError};

/// A warning a chunk held back for the loop's thread.
#[derive(Debug)]
struct Held {
    /// The text passed to `warn`.
    message: String,
    /// The category's qualified name.
    category: String,
    /// Where the warning is blamed.
    location: &'static Location,
    /// What the chunk's filters chose for it: never [`Action::Ignore`].
    action: Action,
}

/// The warnings side of one `prange` loop: the filters its chunks start with, and the warnings
/// they held, by chunk.
#[derive(Debug)]
pub(crate) struct LoopWarnings {
    /// The loop thread's filters when the loop began, or `None` when that thread has set none,
    /// so a chunk starts from the defaults as the loop thread would.
    filters: Option<Arc<Vec<Filter>>>,
    /// Each chunk that held a warning: its index and its warnings, in the order they finished.
    held: Mutex<Vec<(i64, Vec<Held>)>>,
}

/// The warnings of the chunks this thread is running, while it runs a loop's chunks.
#[derive(Debug)]
struct Chunk {
    /// The index of the chunk the thread is running.
    index: i64,
    /// The filters the chunk starts with.
    filters: Option<Arc<Vec<Filter>>>,
    /// The thread's own state for this loop, made on its first warning or filter change and
    /// kept from one of its chunks to the next, as a plain loop keeps one state throughout.
    state: Option<State>,
    /// The warnings the current chunk held, in iteration order.
    held: Vec<Held>,
}

impl Chunk {
    /// The thread's state for the loop, made from the loop's filters the first time.
    fn state(&mut self) -> &mut State {
        let filters = &self.filters;
        self.state.get_or_insert_with(|| State {
            filters: filters.as_deref().cloned(),
            ..State::default()
        })
    }
}

thread_local! {
    /// The chunk this thread is running, if it is running one.
    static CHUNK: RefCell<Option<Chunk>> = const { RefCell::new(None) };
}

impl LoopWarnings {
    /// The warnings of a loop the calling thread is about to run, sharing its filters; `None`
    /// when the thread is running a chunk already, which then holds the inner loop's warnings
    /// as its own.
    pub(crate) fn new() -> Option<Self> {
        if CHUNK.with_borrow(Option::is_some) {
            return None;
        }
        let filters = STATE.with_borrow(|state| state.filters.clone().map(Arc::new));
        Some(Self {
            filters,
            held: Mutex::new(Vec::new()),
        })
    }

    /// Marks the calling thread as running chunks of this loop, before it takes its first.
    pub(crate) fn enter(&self) {
        CHUNK.set(Some(Chunk {
            index: 0,
            filters: self.filters.clone(),
            state: None,
            held: Vec::new(),
        }));
    }

    /// Moves the calling thread on to chunk `index`, keeping what the chunk before held. This
    /// runs once per chunk, so it does no more than one thread-local write while no chunk
    /// warns.
    pub(crate) fn chunk(&self, index: i64) {
        CHUNK.with_borrow_mut(|chunk| {
            if let Some(chunk) = chunk {
                if !chunk.held.is_empty() {
                    self.keep(chunk.index, std::mem::take(&mut chunk.held));
                }
                chunk.index = index;
            }
        });
    }

    /// Marks the calling thread as done with this loop's chunks, keeping what the last held.
    pub(crate) fn leave(&self) {
        if let Some(chunk) = CHUNK.take()
            && !chunk.held.is_empty()
        {
            self.keep(chunk.index, chunk.held);
        }
    }

    /// Keeps the warnings chunk `index` held, for [`replay`](Self::replay).
    fn keep(&self, index: i64, held: Vec<Held>) {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((index, held));
    }

    /// Shows, records or panics on every held warning in iteration order, on the loop's thread
    /// once every chunk has finished.
    pub(crate) fn replay(&self) {
        let mut held =
            std::mem::take(&mut *self.held.lock().unwrap_or_else(PoisonError::into_inner));
        held.sort_unstable_by_key(|(index, _)| *index);
        for held in held.into_iter().flat_map(|(_, held)| held) {
            let file = held.location.file();
            let module = module_of(&file);
            let warning = Warning {
                message: &held.message,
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

/// Runs `change` on the state of the chunk this thread is running, as filter changes and
/// `catch_warnings` blocks in a loop body do, or gives `change` back outside a chunk.
pub(super) fn with_chunk<T, Change: FnOnce(&mut State) -> T>(change: Change) -> Result<T, Change> {
    CHUNK.with_borrow_mut(|chunk| match chunk.as_mut() {
        Some(chunk) => Ok(change(chunk.state())),
        None => Err(change),
    })
}

/// Holds a warning for the loop's thread when this thread is running a chunk, and gives
/// whether it did. A `catch_warnings(record=True)` block inside the body records the warning
/// at once instead, as a plain loop would.
pub(super) fn hold(message: &str, category: &str, location: &'static Location) -> bool {
    CHUNK.with_borrow_mut(|chunk| {
        let Some(chunk) = chunk.as_mut() else {
            return false;
        };
        let file = location.file();
        let module = module_of(&file);
        let warning = Warning {
            message,
            category,
            file: &file,
            module: &module,
            line: location.line(),
        };
        let state = chunk.state();
        let action = state.action(&warning);
        if state.recording.is_some() && action != Action::Error {
            if let Ok(Some(_)) = state.apply(&warning, action) {
                state.record(&warning);
            }
            return true;
        }
        if action != Action::Ignore {
            chunk.held.push(Held {
                message: message.to_owned(),
                category: category.to_owned(),
                location,
                action,
            });
        }
        true
    })
}
