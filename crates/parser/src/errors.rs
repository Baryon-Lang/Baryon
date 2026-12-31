//! Syntax errors as this language's diagnostics.
//!
//! Ruff words its errors for Python programmers using Ruff. This module rewrites the common ones
//! for someone writing this language: lower-case like every other compiler message, pointing at
//! the problem, with a note on how to fix it where one helps. Errors with no rewrite keep Ruff's
//! wording, lower-cased.

use crate::slips::{is_about_blocks, mixed_indentation, print_without_parentheses};
use diagnostics::Diagnostic;
use ruff_python_parser::{LexicalErrorType, ParseError, ParseErrorType, UnsupportedSyntaxError};
use ruff_text_size::{Ranged, TextRange};
use source::{FileId, Span};

/// Converts Ruff's parse errors and newer-than-3.12 syntax errors in `text` into diagnostics.
///
/// Tabs mixed with spaces are reported once: where the blocks of the lines after them start and
/// end is a guess, so the errors about that are left out.
pub(crate) fn diagnostics(
    file: FileId,
    text: &str,
    errors: &[ParseError],
    unsupported: &[UnsupportedSyntaxError],
) -> Vec<Diagnostic> {
    let mixed = errors
        .iter()
        .filter(|error| is_about_blocks(&error.error))
        .find_map(|error| mixed_indentation(file, text, error.location.start().to_usize()));
    let is_told = mixed.is_some();
    errors
        .iter()
        .filter(|error| !(is_told && is_about_blocks(&error.error)))
        .map(|error| parse_error(file, text, error))
        .chain(mixed)
        .chain(
            unsupported
                .iter()
                .map(|error| unsupported_syntax(file, error)),
        )
        .collect()
}

/// One parse error in `text` as a diagnostic.
fn parse_error(file: FileId, text: &str, error: &ParseError) -> Diagnostic {
    let span = span(file, error.location);
    match &error.error {
        ParseErrorType::ExpectedToken { expected, found } => {
            Diagnostic::error(format!("expected {expected}, found {found}"))
                .with_primary(span, format!("expected {expected}"))
        }
        ParseErrorType::ExpectedExpression => Diagnostic::error("expected an expression")
            .with_primary(span, "an expression should be here"),
        ParseErrorType::UnexpectedIndentation => Diagnostic::error("unexpected indentation")
            .with_primary(span, "this line is indented more than the one before it")
            .with_note("indent only the lines of a block, after a line that ends in `:`"),
        ParseErrorType::Lexical(LexicalErrorType::IndentationError) => {
            Diagnostic::error("this line's indentation matches no enclosing block")
                .with_primary(span, "unindented to here")
                .with_note("each block is indented 4 spaces deeper than the line that opens it")
        }
        ParseErrorType::Lexical(LexicalErrorType::UnclosedStringError) => {
            Diagnostic::error("this string is never closed")
                .with_primary(span, "the string starts here")
                .with_note("close it with the same quote it opens with")
        }
        ParseErrorType::SimpleStatementsOnSameLine
        | ParseErrorType::SimpleAndCompoundStatementOnSameLine => {
            print_without_parentheses(text, span).unwrap_or_else(|| {
                Diagnostic::error("two statements on one line")
                    .with_primary(span, "a new statement starts here")
                    .with_note("put each statement on its own line")
            })
        }
        ParseErrorType::Lexical(LexicalErrorType::UnrecognizedToken { tok })
            if let Some((name, plain)) = typeset(*tok) =>
        {
            Diagnostic::error(format!("`{tok}` is {name}, which a program cannot use"))
                .with_primary(span, format!("write `{plain}`"))
                .with_note(
                    "word processors, web pages and chat programs put these in place of the \
                     characters on the keyboard; write programs in a code editor",
                )
        }
        other => Diagnostic::error(lower_first(&other.to_string())).with_primary(span, ""),
    }
}

/// What `character` is and what a program has in its place, for one that comes from typeset text:
/// the quotes and dashes that a word processor puts in as one types.
fn typeset(character: char) -> Option<(&'static str, char)> {
    Some(match character {
        '\u{201c}'..='\u{201f}' | '\u{ab}' | '\u{bb}' => ("a typeset quote", '"'),
        '\u{2018}'..='\u{201b}' => ("a typeset quote", '\''),
        '\u{2010}'..='\u{2015}' => ("a typeset dash", '-'),
        '\u{2212}' => ("a typeset minus sign", '-'),
        '\u{d7}' => ("a typeset multiplication sign", '*'),
        '\u{f7}' => ("a typeset division sign", '/'),
        _ => return None,
    })
}

/// The one error for a file that holds rich text, `None` for any other. A Mac's own editor saves
/// that unless told otherwise, whatever the file is called, and its codes would otherwise give an
/// error each.
pub(crate) fn rich_text(file: FileId, text: &str) -> Option<Diagnostic> {
    /// What every rich text file starts with.
    const START: &str = "{\\rtf";
    text.starts_with(START).then(|| {
        Diagnostic::error("this file is rich text, with fonts and margins, not a program")
            .with_primary(Span::new(file, 0, 5), "rich text starts like this")
            .with_note(
                "save it as plain text: in TextEdit, choose Format > Make Plain Text; in a word \
                 processor, save it as a text file, or use a code editor",
            )
    })
}

/// Syntax that is valid in a newer Python than 3.12 as a diagnostic.
fn unsupported_syntax(file: FileId, error: &UnsupportedSyntaxError) -> Diagnostic {
    Diagnostic::error(lower_first(&error.to_string()))
        .with_primary(span(file, error.range()), "")
        .with_note("source files use Python 3.12 syntax, so every Python tool can read them")
}

/// A Ruff range as a span in `file`.
fn span(file: FileId, range: TextRange) -> Span {
    Span::new(file, range.start().into(), range.end().into())
}

/// `message` with its first letter in lower case, the style of every compiler message.
fn lower_first(message: &str) -> String {
    let mut characters = message.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(characters).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typeset_characters_are_named_with_the_plain_one() {
        assert_eq!(typeset('\u{201d}'), Some(("a typeset quote", '"')));
        assert_eq!(typeset('\u{2019}'), Some(("a typeset quote", '\'')));
        assert_eq!(typeset('\u{2013}'), Some(("a typeset dash", '-')));
        assert_eq!(typeset('?'), None);
    }

    #[test]
    fn lower_first_lowers_only_the_first_letter() {
        assert_eq!(lower_first("Expected an `Array`"), "expected an `Array`");
        assert_eq!(lower_first(""), "");
    }
}
