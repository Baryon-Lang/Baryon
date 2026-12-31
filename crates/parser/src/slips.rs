//! Three slips of a first program, each reported once and by its own name (roadmap 1.11.12).
//!
//! A single `=` in a condition, `if x = 5:`, breaks the statement in a place where the parser
//! cannot tell what was meant, so it reports the condition, the colon and the block after it, and
//! none of those errors names `==`. [`mend`] puts a comparison of the same length in its place, so
//! that the rest of the file is read as it was meant, and the slip gets the one error of
//! [`single_equals`]. `print "hi"` of Python 2 and a line indented with a tab below one indented
//! with spaces keep their place in the parser's errors and get [`print_without_parentheses`] and
//! [`mixed_indentation`] as their texts.

use diagnostics::Diagnostic;
use ruff_python_parser::{ParseErrorType, ParseOptions, Parsed, parse_unchecked};
use source::{FileId, Span};

/// The words that a condition follows.
const CONDITIONS: [&str; 4] = ["if", "elif", "while", "assert"];

/// `text` parsed with each `=` that stands where a condition compares read as a comparison: the
/// parsed file, its text as parsed when that is another one, and the places of the `=`s, in source
/// order. The other text has `<` for each of them, one byte for one, so that every place in the
/// tree is a place in `text`.
///
/// Cost: one parse for a file without the slip, and one more for each level at which it occurs:
/// two for a file with any number of `if x = 5:`, three for one with `if x = y = 5:`.
pub(crate) fn mend(
    text: &str,
    options: &ParseOptions,
) -> (Parsed<ruff_python_ast::Mod>, Option<String>, Vec<usize>) {
    let mut parsed = parse_unchecked(text, options.clone());
    let mut mended: Option<String> = None;
    let mut places = Vec::new();
    loop {
        let current = mended.as_deref().unwrap_or(text);
        let mut found: Vec<usize> = parsed
            .errors()
            .iter()
            .map(|error| error.location.start().to_usize())
            .filter(|&place| is_single_equals(current, place))
            .collect();
        found.sort_unstable();
        found.dedup();
        if found.is_empty() {
            places.sort_unstable();
            return (parsed, mended, places);
        }
        let mut next = current.to_owned();
        for &place in &found {
            next.replace_range(place..=place, "<");
        }
        places.append(&mut found);
        parsed = parse_unchecked(&next, options.clone());
        mended = Some(next);
    }
}

/// Whether the byte at `place` of `text` is a lone `=` that follows a condition's word on its
/// line, as in `elif x = 5:` and `[a for a in values if a = 2]`.
fn is_single_equals(text: &str, place: usize) -> bool {
    let Some(rest) = text.get(place..) else {
        return false;
    };
    rest.starts_with('=')
        && !rest.starts_with("==")
        && line_before(text, place)
            .split(|character: char| !character.is_alphanumeric() && character != '_')
            .any(|word| CONDITIONS.contains(&word))
}

/// The error for the `=` at `place` that stands where a condition compares.
pub(crate) fn single_equals(file: FileId, place: usize) -> Option<Diagnostic> {
    let start = u32::try_from(place).ok()?;
    Some(
        Diagnostic::error("a condition compares with `==`, not `=`")
            .with_primary(Span::new(file, start, start + 1), "write `==`")
            .with_note("`=` gives a name its value and is a statement of its own"),
    )
}

/// The error for a second statement at `span` when what stands before it on its line is `print`
/// alone, as in Python 2; `None` for any other. The note has the call to write, when the rest of
/// the line is what to print and nothing else.
pub(crate) fn print_without_parentheses(text: &str, span: Span) -> Option<Diagnostic> {
    let start = usize::try_from(span.start()).ok()?;
    let before = line_before(text, start);
    let statement = before.rsplit([':', ';']).next()?;
    if statement.trim() != "print" {
        return None;
    }
    let printed = text.get(start..)?.lines().next()?.trim_end();
    let error = Diagnostic::error("`print` needs parentheses around what it prints")
        .with_primary(span, "this is not inside the parentheses");
    Some(
        if printed.contains(['#', ';']) || printed.ends_with([',', '(', '[', '{', '\\']) {
            error.with_note("`print` is a function: `print(\"hi\")`")
        } else {
            error.with_note(format!("write `print({printed})`"))
        },
    )
}

/// The error for a wrong indentation at `place` when its line is indented with one of tabs and
/// spaces and the line before it with the other, or either with both; `None` when both lines use
/// the same.
pub(crate) fn mixed_indentation(file: FileId, text: &str, place: usize) -> Option<Diagnostic> {
    let start = place - line_before(text, place).len();
    let own = indentation(text.get(start..)?);
    let above = text
        .get(..start)?
        .lines()
        .rev()
        .map(indentation)
        .find(|above| !above.is_empty())?;
    let kinds = |blank: &str| (blank.contains('\t'), blank.contains(' '));
    let (tabs, spaces) = kinds(own);
    let (tabs_above, spaces_above) = kinds(above);
    if !((tabs || tabs_above) && (spaces || spaces_above)) {
        return None;
    }
    let holds = |tabs: bool, spaces: bool| match (tabs, spaces) {
        (true, true) => "tabs and spaces",
        (true, false) => "a tab",
        _ => "spaces",
    };
    let begin = u32::try_from(start).ok()?;
    let end = begin + u32::try_from(own.len()).ok()?;
    let label = if holds(tabs, spaces) == holds(tabs_above, spaces_above) {
        "tabs and spaces here".to_owned()
    } else {
        format!(
            "{} here, {} in the lines above",
            holds(tabs, spaces),
            holds(tabs_above, spaces_above)
        )
    };
    Some(
        Diagnostic::error("tabs and spaces are mixed in the indentation")
            .with_primary(Span::new(file, begin, end), label)
            .with_note(
                "indent every line with spaces, 4 for each level; a code editor can turn the tabs \
                 of a file into spaces",
            ),
    )
}

/// Whether `error` says only that a block starts or ends in the wrong place, which follows from an
/// indentation already reported.
pub(crate) fn is_about_blocks(error: &ParseErrorType) -> bool {
    use ruff_python_ast::token::TokenKind::{Dedent, Indent};
    match error {
        ParseErrorType::UnexpectedIndentation
        | ParseErrorType::Lexical(ruff_python_parser::LexicalErrorType::IndentationError) => true,
        ParseErrorType::ExpectedToken { expected, .. } => matches!(expected, Dedent | Indent),
        _ => false,
    }
}

/// What stands before `place` on its line.
fn line_before(text: &str, place: usize) -> &str {
    let before = text.get(..place).unwrap_or_default();
    before
        .rfind('\n')
        .and_then(|end| before.get(end + 1..))
        .unwrap_or(before)
}

/// The tabs and spaces that `line` starts with, none for a line that holds nothing else.
fn indentation(line: &str) -> &str {
    let line = line.lines().next().unwrap_or_default();
    let rest = line.trim_start_matches([' ', '\t']);
    if rest.is_empty() {
        return "";
    }
    line.strip_suffix(rest).unwrap_or_default()
}
