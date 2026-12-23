//! The operations of the `warnings` module (decision 0082) a
//! [`Builtin::Warnings`](crate::Builtin::Warnings) call performs: issue a warning, add a filter,
//! remove every filter, save and restore the filters around a `catch_warnings` block, and
//! record the warnings of a `catch_warnings(record=True)` block and read them back.

/// An operation of the `warnings` module, called by
/// [`Builtin::Warnings`](crate::Builtin::Warnings). None can fail: a warning the filters turn
/// into an error panics, and so does a filter with an action Python does not know. Each is
/// blamed on the call's own place in the source, which the backend passes from the call's span.
///
/// A text argument is a `str` passed `Borrow`, or `Owned` for a literal. A category is passed as
/// its qualified name, such as `"erfa.ErfaWarning"` or `"UserWarning"`, a `str` constant the
/// stage that writes the call spells; `""` stands for `Warning`, which matches every category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum WarningsFunction {
    /// `warnings.warn(message, category)`: two arguments, the message and the category; the
    /// destination has type `None`.
    Warn,
    /// `warnings.filterwarnings(action, message, category, module, lineno, append)`, which
    /// `warnings.simplefilter` is with an empty message and module: six arguments, the action,
    /// the message's start, the category and the module, each text, then the line, an `i64`,
    /// and `append`, a `bool`; the destination has type `None`.
    Filter,
    /// `warnings.resetwarnings()`: no arguments; the destination has type `None`.
    Reset,
    /// The start of a `catch_warnings` block: no arguments; the destination is an `i64`, the
    /// number [`Restore`](Self::Restore) takes back.
    Save,
    /// The end of a `catch_warnings` block, on any way out of it: one argument, the `i64`
    /// [`Save`](Self::Save) gave; the destination has type `None`.
    Restore,
    /// The start of a `catch_warnings(record=True)` block, after [`Save`](Self::Save): no
    /// arguments; the destination is an `i64`, the number of the new log that shown warnings
    /// go to until the block ends.
    Record,
    /// How many warnings a log holds: one argument, the log's `i64`; the destination is an
    /// `i64`.
    Recorded,
    /// One text of a recorded warning: three `i64` arguments, the log, the warning's position
    /// in it and the field, 0 for the message, 1 for the category and 2 for the file; the
    /// destination is a new `str`.
    RecordText,
    /// The line of a recorded warning: two `i64` arguments, the log and the position; the
    /// destination is an `i64`.
    RecordLine,
    /// Frees a log, when the `catch_warnings` value that started it is dropped: one argument,
    /// the log's `i64`; the destination has type `None`.
    Close,
    /// The call's own place in the source, as an `i64`, passed to a function that warns at its
    /// caller's line: no arguments; the destination is an `i64`.
    CallSite,
    /// `warnings.warn(message, category, stacklevel=2)`: three arguments, the message, the
    /// category, and the `i64` [`CallSite`](Self::CallSite) of the call of the function that
    /// warns, which the warning is blamed on; the destination has type `None`.
    WarnAtCaller,
    /// A standard-library warning about one of many values, such as ERFA's `ERFA function
    /// "utctai" yielded 1 of "dubious year (Note 3)"`: three arguments, the text before the
    /// number, the text after it and the category; the destination has type `None`. In a
    /// `prange` loop the issues are added up and shown once with their number (decision 0082,
    /// rule 8).
    WarnCounted,
    /// Fails a `bytest.warns` block that saw no matching warning: one argument, the `str`
    /// pytest prints, such as `DID NOT WARN. No warnings of type ErfaWarning were emitted.`;
    /// the call panics with it and never returns.
    Fail,
}

impl WarningsFunction {
    /// The function's name in the source, for messages that mention a call.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(mir::WarningsFunction::Warn.name(), "warnings.warn");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Warn => "warnings.warn",
            Self::Filter => "warnings.filterwarnings",
            Self::Reset => "warnings.resetwarnings",
            Self::Save => "catch_warnings start",
            Self::Restore => "catch_warnings end",
            Self::Record => "catch_warnings recording",
            Self::Recorded => "recorded warnings count",
            Self::RecordText => "recorded warning text",
            Self::RecordLine => "recorded warning line",
            Self::Close => "recorded warnings free",
            Self::CallSite => "caller location",
            Self::WarnAtCaller => "warnings.warn at the caller",
            Self::WarnCounted => "a counted warning",
            Self::Fail => "bytest.warns failure",
        }
    }
}
