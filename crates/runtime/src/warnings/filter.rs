//! The warnings filters: which warnings each matches and what it does with them, and the entries
//! of `BARYON_WARNINGS` that write them.

use super::{Warning, bare};

/// What happens to a warning a filter matches: Python's actions, by the names Python gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// `"default"`: shown the first time for each place, category and message.
    Default,
    /// `"error"`: the program panics with the warning.
    Error,
    /// `"ignore"`: never shown.
    Ignore,
    /// `"always"` or `"all"`: shown every time.
    Always,
    /// `"module"`: shown the first time for each module, category and message.
    Module,
    /// `"once"`: shown the first time for each category and message, wherever it happens.
    Once,
}

impl Action {
    /// The action Python spells `name`, or `None` for a name Python does not know. Python also
    /// accepts any start of a name in `PYTHONWARNINGS`, such as `"e"` for `"error"`; so does
    /// [`Filter::parse`], but compiled calls pass the whole name.
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "default" => Some(Self::Default),
            "error" => Some(Self::Error),
            "ignore" => Some(Self::Ignore),
            "always" | "all" => Some(Self::Always),
            "module" => Some(Self::Module),
            "once" => Some(Self::Once),
            _ => None,
        }
    }
}

/// One warnings filter: which warnings it matches, and what happens to them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Filter {
    /// What happens to a warning this filter matches.
    pub(crate) action: Action,
    /// The start of the messages it matches, in lower case; empty matches every message. Python
    /// matches a regular expression at the message's start, ignoring case; Baryon matches the
    /// text as written, a departure listed in the reference.
    pub(crate) message: String,
    /// The category it matches, by its qualified name such as `erfa.ErfaWarning` or its bare
    /// name such as `UserWarning`, or several joined by commas for a tuple of categories, any
    /// of which matches; empty matches every category, as Python's `Warning` does.
    pub(crate) category: String,
    /// The start of the names of the modules it matches, such as `astropy`; empty matches every
    /// module.
    pub(crate) module: String,
    /// Whether `module` is a whole name, as Python takes it in an entry of `PYTHONWARNINGS` and in
    /// its default filters. It matches the modules inside that one too, which Python's does not,
    /// so that `erfa` covers the internal files of `erfa`.
    pub(crate) whole_module: bool,
    /// The line it matches, or 0 for every line. Wider than a line, so that a number no line has
    /// matches none, as in Python.
    pub(crate) line: u64,
}

impl Filter {
    /// A filter of `action` that matches every warning, as `simplefilter(action)` adds.
    pub(crate) fn every(action: Action) -> Self {
        Self {
            action,
            message: String::new(),
            category: String::new(),
            module: String::new(),
            whole_module: false,
            line: 0,
        }
    }

    /// Whether this filter matches `warning`.
    pub(super) fn matches(&self, warning: &Warning<'_>) -> bool {
        // A tuple of categories arrives as their names joined by commas.
        let category = self.category.is_empty()
            || self.category.split(',').any(|category| {
                category.is_empty()
                    || category == warning.category
                    || category == bare(warning.category)
            });
        // Python names a program's main script `__main__`, and ported filters spell it so.
        let (wanted, whole) = match self.module.as_str() {
            "__main__" => ("main", true),
            module => (module, self.whole_module),
        };
        let module = wanted.is_empty()
            || warning
                .module
                .strip_prefix(wanted)
                .is_some_and(|rest| !whole || rest.is_empty() || rest.starts_with('.'));
        category
            && module
            && (self.line == 0 || self.line == u64::from(warning.line))
            && warning.message.to_lowercase().starts_with(&self.message)
    }

    /// The filter one entry of `BARYON_WARNINGS` names, `action:message:category:module:line`,
    /// as `PYTHONWARNINGS` writes one; fields left off match everything.
    ///
    /// # Errors
    ///
    /// What is wrong with the entry, in Python's words, when its action is not a start of one of
    /// Python's, its line is not a number or it has more than five fields. A category that no
    /// class has is not found out: the runtime does not know the program's categories.
    pub(crate) fn parse(entry: &str) -> Result<Self, String> {
        let fields: Vec<&str> = entry.split(':').map(str::trim).collect();
        if fields.len() > 5 {
            return Err(format!("too many fields (max 5): '{entry}'"));
        }
        let field = |index: usize| fields.get(index).copied().unwrap_or_default();
        let action = [
            "default", "always", "ignore", "module", "once", "error", "all",
        ]
        .into_iter()
        .find(|name| name.starts_with(field(0)))
        .and_then(Action::named)
        .ok_or_else(|| format!("invalid action: '{}'", field(0)))?;
        let line = match field(4) {
            "" => 0,
            line => line
                .parse()
                .map_err(|_| format!("invalid lineno '{line}'"))?,
        };
        let category = if field(2) == "Warning" { "" } else { field(2) };
        Ok(Self {
            action,
            message: field(1).to_lowercase(),
            category: category.to_owned(),
            module: field(3).to_owned(),
            whole_module: !field(3).is_empty(),
            line,
        })
    }
}
