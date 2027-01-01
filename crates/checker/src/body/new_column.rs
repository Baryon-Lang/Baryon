//! What to write for `df["total"] = df["price"] * 2.0`, which adds a column in pandas: the error's
//! note is the line with `assign` that does it here (roadmap 3.13.93, decision 0045).

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

/// The longest calculation, in bytes, that a note shows as the value of a new column. It is
/// longer than what other notes repeat because the note is the line to write.
const LONGEST_COLUMN: usize = 72;

/// The words of Python that no variable and no argument can be named.
const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

impl Body<'_> {
    /// Adds the line to write to the error for `target = value` when `target`, `df["snr"]`, is a
    /// column that the frame does not have: pandas adds one, and here a frame's type lists its
    /// columns, so `assign` makes a frame of another type (decision 0045). `reported` is how many
    /// errors there were before the target was checked.
    pub(super) fn advise_new_column(&mut self, target: NodeId, value: NodeId, reported: usize) {
        let (Some(frame), Some(index)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let is_frame = self
            .typed
            .expression(frame)
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }));
        let text = self.quoted(index);
        let column = text.trim_matches(['"', '\'']);
        if !is_frame
            || self.tree.kind(index) != SyntaxKind::StringLiteral
            || self.lowerer.diagnostics.len() != reported + 1
        {
            return;
        }
        let Some(name) = keyword_name(column) else {
            return;
        };
        let owner = self.quoted(frame);
        // Only a variable can move: a frame that is a field or an item is copied.
        let (moved, source) = if self.tree.kind(frame) == SyntaxKind::Name {
            (
                format!(", and `{owner}` moves into it"),
                format!("{owner}.assign"),
            )
        } else {
            (String::new(), format!("{owner}.copy().assign"))
        };
        let mut advice = format!(
            "a new column makes a new frame{moved}: write `with_{name} = {source}({name}={})` and \
             go on with `with_{name}`",
            self.new_column_value(value)
        );
        if name != column {
            advice.push_str("; `assign` takes a column's name as Python writes a variable's");
        }
        if let Some(error) = self.lowerer.diagnostics.pop() {
            self.lowerer.diagnostics.push(error.with_note(advice));
        }
    }

    /// The program's text for `value` as the new column of a call of `assign`: on one line, and
    /// `...` when it is longer than a note shows. A column given as it stands is copied, since
    /// it cannot move out of its frame.
    fn new_column_value(&self, value: NodeId) -> String {
        let text = self.tree.text(value, self.text);
        if text.len() > LONGEST_COLUMN || text.contains(['\n', '#']) {
            return "...".to_owned();
        }
        let is_column = self.tree.kind(value) == SyntaxKind::Subscript
            && self
                .tree
                .child(value, Role::Index)
                .is_some_and(|index| self.tree.kind(index) == SyntaxKind::StringLiteral);
        if is_column {
            return format!("{text}.copy()");
        }
        text.to_owned()
    }
}

/// The name that `assign` can give the column `column`: itself when it reads as a variable's
/// name, `unit_price` for `"unit price"` or `"unit-price"`, and `class_` for `"class"`. `None`
/// when no name is near it, as for `"%"`, `"2024"` and a text with an escape.
fn keyword_name(column: &str) -> Option<String> {
    let name = column.replace([' ', '-', '.', '/'], "_");
    let reads = name
        .chars()
        .all(|letter| letter.is_alphanumeric() || letter == '_');
    let starts = name
        .chars()
        .next()
        .is_some_and(|letter| !letter.is_numeric());
    if !reads || !starts {
        return None;
    }
    if KEYWORDS.contains(&name.as_str()) {
        return Some(format!("{name}_"));
    }
    Some(name)
}
