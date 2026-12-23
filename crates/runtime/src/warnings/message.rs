//! The text of a warning on its way from compiled code to the filters.

use std::borrow::Cow;

/// The text of a warning as `warn` receives it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Message<'text> {
    /// The text a program passed to `warnings.warn`.
    Plain(&'text str),
    /// The text of a standard-library warning that says how many values it is about, such as
    /// `ERFA function "utctai" yielded 1 of "dubious year (Note 3)"`, in two parts around the
    /// number. One issue of it is about one value; in a `prange` loop the issues are added up
    /// and shown as one warning ([`super::loops`]).
    Counted {
        /// The text before the number.
        before: &'text str,
        /// The text after the number.
        after: &'text str,
    },
}

impl<'text> Message<'text> {
    /// The whole text, a counted warning's about one value, which is what the filters match.
    pub(super) fn text(self) -> Cow<'text, str> {
        match self {
            Self::Plain(text) => Cow::Borrowed(text),
            Self::Counted { before, after } => Cow::Owned(format!("{before}1{after}")),
        }
    }
}
