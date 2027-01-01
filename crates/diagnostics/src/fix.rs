//! What a program could say instead: the edits an editor makes when the reader picks a
//! diagnostic's suggestion.

use source::Span;

/// A change to the program that answers a diagnostic, such as `b = a.copy()` in place of `b = a`.
///
/// A note tells the reader what to write; a fix holds the same advice as edits, so that an editor
/// can make them. It is added with [`Diagnostic::with_fix`](crate::Diagnostic::with_fix) beside
/// the note, and only the note is shown on the command line.
///
/// A fix is a suggestion: applied as it stands, the program must no longer have the problem, but
/// whether it then does what its author meant is for the author to say. So nothing applies one
/// unasked. A diagnostic gets a fix only when its edits are known in full. Advice with a gap to
/// fill, such as "give it a name first", stays a note.
///
/// ```
/// use diagnostics::Diagnostic;
/// use source::{FileId, Span};
///
/// // `a` at byte 4 of `b = a` was moved.
/// let value = Span::new(FileId::from_index(0), 4, 5);
/// let diagnostic = Diagnostic::error("`a` was moved")
///     .with_note("to keep both, move a copy: `b = a.copy()`")
///     .with_fix("Move a copy of `a`", [(value, "a.copy()")]);
///
/// let fix = diagnostic.fix().expect("a fix was set");
/// assert_eq!(fix.title(), "Move a copy of `a`");
/// assert_eq!((fix.edits()[0].span(), fix.edits()[0].text()), (value, "a.copy()"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    /// What the fix does, as an editor's menu lists it.
    title: String,
    /// The edits, ordered by their place, none touching another's text.
    edits: Vec<Edit>,
}

impl Fix {
    /// A fix called `title` that puts each text in the place of its span, as
    /// [`Diagnostic::with_fix`](crate::Diagnostic::with_fix) takes them.
    ///
    /// # Panics
    ///
    /// Panics when there is no edit, or when two cover the same text: which of the two is meant
    /// could not be told.
    pub(crate) fn new<T: Into<String>>(
        title: impl Into<String>,
        edits: impl IntoIterator<Item = (Span, T)>,
    ) -> Self {
        let mut edits: Vec<Edit> = edits
            .into_iter()
            .map(|(span, text)| Edit {
                span,
                text: text.into(),
            })
            .collect();
        edits.sort_by_key(|edit| (edit.span.file(), edit.span.start(), edit.span.end()));
        assert!(!edits.is_empty(), "a fix changes something");
        assert!(
            edits.windows(2).all(|pair| {
                pair[0].span.file() != pair[1].span.file()
                    || pair[0].span.end() <= pair[1].span.start()
            }),
            "the edits of a fix lie apart"
        );
        Self {
            title: title.into(),
            edits,
        }
    }

    /// What the fix does, as an editor's menu lists it: a few words that start with a verb.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The edits, at least one, ordered by file and place. All are made together, and each span
    /// is a place in the text as it was before any of them.
    #[must_use]
    pub fn edits(&self) -> &[Edit] {
        &self.edits
    }
}

/// One replacement of a [`Fix`]: the text at a span gives way to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The text that goes. An empty span removes nothing, so the new text goes in there.
    span: Span,
    /// What stands there afterwards. Empty to remove the old text.
    text: String,
}

impl Edit {
    /// The text that goes. An empty span removes nothing: the new text is put in there.
    #[must_use]
    pub fn span(&self) -> Span {
        self.span
    }

    /// What stands there afterwards. Empty when the old text is only removed.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::Fix;
    use source::{FileId, Span};

    /// A span of the first file.
    fn span(start: u32, end: u32) -> Span {
        Span::new(FileId::from_index(0), start, end)
    }

    #[test]
    fn edits_are_ordered_by_their_place() {
        let fix = Fix::new("Rename", [(span(8, 9), "b"), (span(0, 0), "import m\n")]);
        let texts: Vec<&str> = fix.edits().iter().map(super::Edit::text).collect();
        assert_eq!(texts, ["import m\n", "b"]);
    }

    #[test]
    fn edits_may_touch() {
        let fix = Fix::new("Swap", [(span(0, 1), "b"), (span(1, 2), "a")]);
        assert_eq!(fix.edits().len(), 2);
    }

    #[test]
    #[should_panic(expected = "the edits of a fix lie apart")]
    fn edits_of_the_same_text_are_refused() {
        let _ = Fix::new("Both", [(span(0, 3), "a"), (span(2, 5), "b")]);
    }

    #[test]
    #[should_panic(expected = "a fix changes something")]
    fn a_fix_without_edits_is_refused() {
        let _ = Fix::new::<&str>("Nothing", []);
    }
}
