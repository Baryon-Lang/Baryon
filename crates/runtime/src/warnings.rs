//! Warnings (decision 0082): what `warnings.warn` does with a warning, and the filters that
//! decide it, as Python's `warnings` module does.
//!
//! A warning tells the user that a call returned a result it does not fully trust, without
//! stopping the call. Each thread keeps its own [`State`]: an ordered list of [`Filter`]s, the
//! first of which that matches a warning decides its [`Action`], and the registries that remember
//! which warnings were already shown for the actions that show a warning once. The state starts
//! with Python's default filters, then the filters the `BARYON_WARNINGS` environment variable
//! names, in `PYTHONWARNINGS`'s syntax, read once when the thread first warns or changes a
//! filter.
//!
//! A shown warning is one line on standard error, `file:line: Category: message`, Python's form
//! without the source line, which a compiled program does not carry. The `"error"` action panics
//! instead (rule 4 of the decision): the program's errors are checked when it is compiled, so a
//! filter set while it runs cannot turn a warning into an error a caller could catch.
//!
//! Nothing here runs unless a program warns or changes a filter, so a program that never warns
//! pays nothing. Inside a `prange` loop the chunks start with the loop thread's filters and hold
//! their warnings until the loop ends, so the output does not depend on the thread count
//! ([`loops`]).

use crate::Location;
use crate::panic::{Failure, panic};
pub(crate) use filter::{Action, Filter};
pub(crate) use message::Message;
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::{Arc, Once};

/// The part of a qualified category name after its last dot: `ErfaWarning` for
/// `erfa.ErfaWarning`, the name Python shows.
pub(crate) fn bare(category: &str) -> &str {
    category.rsplit('.').next().unwrap_or(category)
}

/// The module a source file holds, as filters name modules: its path without `.byn`, with dots
/// for slashes, so `physics/nbody.byn` holds `physics.nbody` and `main.byn` holds `main`. A
/// file of the standard library, under `<std>/`, holds the module it is named after, and an
/// internal file of a library module, such as `<std>/erfa_time.byn`, a module inside it,
/// `erfa.time`, so a filter for `erfa` matches all of ERFA's files as it does in Python.
fn module_of(file: &str) -> String {
    let Some(library) = file.strip_prefix("<std>/") else {
        return file.strip_suffix(".byn").unwrap_or(file).replace('/', ".");
    };
    let module = library.strip_suffix(".byn").unwrap_or(library);
    // A public module such as `photutils.psf_matching` has its dot in its file's name.
    if module.contains('.') {
        return module.to_owned();
    }
    module.replacen('_', ".", 1)
}

/// One warning on its way through the filters.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Warning<'text> {
    /// The text the program passed to `warn`.
    pub(crate) message: &'text str,
    /// The category's qualified name, such as `erfa.ErfaWarning` or `UserWarning`.
    pub(crate) category: &'text str,
    /// The source file the warning is blamed on.
    pub(crate) file: &'text str,
    /// The module that file holds.
    pub(crate) module: &'text str,
    /// The line it is blamed on.
    pub(crate) line: u32,
}

impl Warning<'_> {
    /// The line a shown warning prints: `file:line: Category: message`, as Python prints it
    /// without the source line.
    pub(crate) fn report(&self) -> String {
        format!(
            "{}:{}: {}: {}\n",
            self.file,
            self.line,
            bare(self.category),
            self.message
        )
    }
}

/// A thread's warnings: its filters, the filters each open `catch_warnings` block saved, and
/// which warnings the show-once actions have shown.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The filters, the first that matches deciding; `None` until the thread first needs them,
    /// when [`defaults`] fills them.
    filters: Option<Vec<Filter>>,
    /// The filters and the recording log each open `catch_warnings` block found when it
    /// began, innermost last.
    saved: Vec<(Vec<Filter>, Option<usize>)>,
    /// The log shown warnings go to instead of standard error, inside a
    /// `catch_warnings(record=True)` block; its index in [`logs`](Self::logs).
    recording: Option<usize>,
    /// The warnings each `catch_warnings(record=True)` block recorded, by the number
    /// [`start_log`](Self::start_log) gave it; `None` once its block's value is dropped.
    logs: Logs,
    /// What `"default"` has shown: file, line, category and message.
    shown: HashSet<(String, u32, String, String)>,
    /// What `"module"` has shown: module, category and message.
    shown_in_module: HashSet<(String, String, String)>,
    /// What `"once"` has shown: category and message.
    shown_once: HashSet<(String, String)>,
}

/// The logs of `catch_warnings(record=True)` blocks by number, each shared rather than copied with
/// the threads of a `prange` loop, which may read it but add nothing to it.
type Logs = Vec<Option<Arc<Vec<Record>>>>;

/// One warning a `catch_warnings(record=True)` block recorded: Python's `WarningMessage`
/// without the warning object, which a compiled program does not make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    /// The text passed to `warn`.
    pub(crate) message: String,
    /// The category's qualified name, such as `erfa.ErfaWarning`.
    pub(crate) category: String,
    /// The source file the warning is blamed on.
    pub(crate) file: String,
    /// The line it is blamed on.
    pub(crate) line: u32,
}

/// Python's default filters for a release build, then the filters `environment` names, each
/// later one put first as Python puts them: `DeprecationWarning` shown in `main`, the program's
/// own module, and ignored elsewhere, as Python shows it in `__main__`;
/// `PendingDeprecationWarning`, `ImportWarning` and `ResourceWarning` ignored; everything else
/// shown once per place by the `"default"` action every unmatched warning gets.
pub(crate) fn defaults(environment: Option<&str>) -> Vec<Filter> {
    let ignored = |category: &str| Filter {
        category: category.to_owned(),
        ..Filter::every(Action::Ignore)
    };
    let mut filters = vec![
        Filter {
            category: "DeprecationWarning".to_owned(),
            module: "main".to_owned(),
            whole_module: true,
            ..Filter::every(Action::Default)
        },
        ignored("DeprecationWarning"),
        ignored("PendingDeprecationWarning"),
        ignored("ImportWarning"),
        ignored("ResourceWarning"),
    ];
    for filter in entries(environment).filter_map(Result::ok) {
        filters.insert(0, filter);
    }
    filters
}

/// The filters `environment`, the value of `BARYON_WARNINGS`, names in order, or what is wrong
/// with each entry that names none. Empty entries are passed over, as Python passes them over.
fn entries(environment: Option<&str>) -> impl Iterator<Item = Result<Filter, String>> {
    environment
        .unwrap_or_default()
        .split(',')
        .filter(|entry| !entry.is_empty())
        .map(Filter::parse)
}

/// Python's line for each entry of `environment` that cannot be read.
fn complaints(environment: Option<&str>) -> String {
    entries(environment)
        .filter_map(Result::err)
        .fold(String::new(), |lines, problem| {
            lines + "Invalid -W option ignored: " + &problem + "\n"
        })
}

impl State {
    /// The thread's filters, filled with [`defaults`] and `BARYON_WARNINGS` the first time. The
    /// first thread to read the variable names on standard error the entries it cannot read.
    fn filters(&mut self) -> &mut Vec<Filter> {
        /// Runs the report of the entries once for all the program's threads.
        static REPORTED: Once = Once::new();
        self.filters.get_or_insert_with(|| {
            let environment = std::env::var("BARYON_WARNINGS").ok();
            REPORTED.call_once(|| {
                let text = complaints(environment.as_deref());
                if !text.is_empty() {
                    crate::print::write(crate::print::STDERR, &text);
                }
            });
            defaults(environment.as_deref())
        })
    }

    /// Forgets what the show-once actions have shown, as Python does whenever the filters
    /// change, so a warning `"default"` showed before a `simplefilter("always")` shows again.
    fn forget_shown(&mut self) {
        self.shown.clear();
        self.shown_in_module.clear();
        self.shown_once.clear();
    }

    /// Adds `filter`, first unless `append` puts it last, as `simplefilter` and `filterwarnings`
    /// do. A filter put first takes the place of one equal to it; one put last changes nothing
    /// when it is there already (roadmap 1.9.2126).
    pub(crate) fn add(&mut self, filter: Filter, append: bool) {
        let filters = self.filters();
        if !append {
            filters.retain(|old| *old != filter);
            filters.insert(0, filter);
        } else if !filters.contains(&filter) {
            filters.push(filter);
        }
        self.forget_shown();
    }

    /// Removes every filter, defaults included, as `resetwarnings` does: every warning then gets
    /// the `"default"` action.
    pub(crate) fn reset(&mut self) {
        self.filters = Some(Vec::new());
        self.forget_shown();
    }

    /// Saves the filters as a `catch_warnings` block begins, and gives the number of blocks
    /// that were open before it, which [`restore`](Self::restore) takes back. What was shown is
    /// forgotten, as Python forgets it, so the block shows, or records, a warning that was shown
    /// before it (roadmap 1.9.2125).
    pub(crate) fn save(&mut self) -> usize {
        let filters = self.filters().clone();
        self.saved.push((filters, self.recording));
        self.forget_shown();
        self.saved.len() - 1
    }

    /// Puts back the filters the block [`save`](Self::save) numbered `depth` found, closing it
    /// and any block left open inside it. A `depth` no open block has changes nothing.
    pub(crate) fn restore(&mut self, depth: usize) {
        if depth < self.saved.len() {
            let (filters, recording) = self.saved.swap_remove(depth);
            self.saved.truncate(depth);
            self.filters = Some(filters);
            self.recording = recording;
            self.forget_shown();
        }
    }

    /// Starts a new log that shown warnings go to until the block that started it ends, as
    /// `catch_warnings(record=True)` does after [`save`](Self::save), and gives its number.
    pub(crate) fn start_log(&mut self) -> usize {
        let free = self.logs.iter().position(Option::is_none);
        let log = free.unwrap_or(self.logs.len());
        if log == self.logs.len() {
            self.logs.push(Some(Arc::default()));
        } else {
            self.logs[log] = Some(Arc::default());
        }
        self.recording = Some(log);
        log
    }

    /// The warnings the log numbered `log` holds, none for a log that is closed or was never
    /// started.
    pub(crate) fn log(&self, log: usize) -> &[Record] {
        records(&self.logs, log)
    }

    /// Frees the log numbered `log`, when the value of the block that started it is dropped.
    pub(crate) fn close_log(&mut self, log: usize) {
        if let Some(slot) = self.logs.get_mut(log) {
            *slot = None;
        }
        while self.logs.last().is_some_and(Option::is_none) {
            self.logs.pop();
        }
        if self.recording == Some(log) {
            self.recording = None;
        }
    }

    /// Records `warning` in the log of the innermost recording block and gives `true`, or
    /// gives `false` when no block records.
    fn record(&mut self, warning: &Warning<'_>) -> bool {
        let recording = self.recording.and_then(|log| self.logs.get_mut(log));
        let Some(log) = recording.and_then(Option::as_mut) else {
            return false;
        };
        Arc::make_mut(log).push(Record {
            message: warning.message.to_owned(),
            category: warning.category.to_owned(),
            file: warning.file.to_owned(),
            line: warning.line,
        });
        true
    }

    /// The action the first filter that matches `warning` gives it, `"default"` when none
    /// matches.
    pub(crate) fn action(&mut self, warning: &Warning<'_>) -> Action {
        self.filters()
            .iter()
            .find(|filter| filter.matches(warning))
            .map_or(Action::Default, |filter| filter.action)
    }

    /// What happens to `warning`: `Some(text)` to show it, or `None`. The `"error"` action is
    /// returned as [`Action::Error`] in `Err` for the caller to panic with.
    pub(crate) fn decide(&mut self, warning: &Warning<'_>) -> Result<Option<String>, Action> {
        let action = self.action(warning);
        self.apply(warning, action)
    }

    /// What `action` does with `warning`, the registries of the show-once actions consulted
    /// and updated: `Some(text)` to show it, `None`, or `Err` for `"error"`.
    pub(crate) fn apply(
        &mut self,
        warning: &Warning<'_>,
        action: Action,
    ) -> Result<Option<String>, Action> {
        let (category, message) = (warning.category.to_owned(), warning.message.to_owned());
        let first = match action {
            Action::Error => return Err(Action::Error),
            Action::Ignore => false,
            Action::Always => true,
            Action::Default => {
                self.shown
                    .insert((warning.file.to_owned(), warning.line, category, message))
            }
            Action::Module => {
                self.shown_in_module
                    .insert((warning.module.to_owned(), category, message))
            }
            Action::Once => self.shown_once.insert((category, message)),
        };
        Ok(first.then(|| warning.report()))
    }
}

/// The warnings the log numbered `log` of `logs` holds, none when there is no such log.
fn records(logs: &Logs, log: usize) -> &[Record] {
    logs.get(log)
        .and_then(Option::as_ref)
        .map_or(&[], |records| records.as_slice())
}

thread_local! {
    /// The calling thread's warnings.
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// Runs `change` on the calling thread's [`State`], or on its chunk's while it runs a chunk
/// of a `prange` loop ([`loops`]).
pub(crate) fn with_state<T>(change: impl FnOnce(&mut State) -> T) -> T {
    match loops::with_chunk(change) {
        Ok(result) => result,
        Err(change) => STATE.with_borrow_mut(change),
    }
}

/// Gives `read` the warnings of the log numbered `log`: the chunk's, while the calling thread runs
/// a chunk of a `prange` loop, where a log from before the loop holds what it held as the loop
/// began ([`loops`]).
pub(crate) fn with_log<T>(log: usize, read: impl FnOnce(&[Record]) -> T) -> T {
    match loops::with_chunk_log(log, read) {
        Ok(result) => result,
        Err(read) => STATE.with_borrow(|state| read(state.log(log))),
    }
}

/// Issues a warning of `category` with `message`, blamed on `location`: shows it on standard
/// error, or records it inside a `catch_warnings(record=True)` block, ignores it, or panics,
/// as the calling thread's filters decide. Inside a chunk of a `prange` loop it is held for
/// the loop's thread instead ([`loops`]).
pub(crate) fn warn(message: Message<'_>, category: &str, location: &'static Location) {
    if loops::hold(message, category, location) {
        return;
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
    let decided = STATE.with_borrow_mut(|state| state.decide(&warning));
    finish(&warning, decided, location);
}

/// Does what `decided` says with `warning` on the calling thread: records a shown warning in
/// its innermost recording block or prints it, does nothing, or panics for `"error"`, blamed
/// on `location`.
fn finish(warning: &Warning<'_>, decided: Result<Option<String>, Action>, location: &Location) {
    match decided {
        Ok(Some(text)) => {
            if !STATE.with_borrow_mut(|state| state.record(warning)) {
                crate::print::write(crate::print::STDERR, &text);
            }
        }
        Ok(None) => {}
        Err(_) => panic(
            Failure::Message(&format!(
                "{}: {} (a warning the \"error\" filter turned into an error)",
                bare(warning.category),
                warning.message
            )),
            Some(location),
        ),
    }
}

mod filter;
mod loops;
mod message;

pub(crate) use loops::LoopWarnings;

#[cfg(test)]
mod tests;
