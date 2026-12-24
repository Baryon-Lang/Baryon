//! How the overload chooser shows an overload in an error: its header, from `def` to the `:`
//! that ends it, on one line, as the note of a call that fits no overload lists them.

use super::Body;
use database::File;
use syntax::{NodeId, Role};

impl Body<'_> {
    /// The header of the definition whose name is `overload`, in `file`, on one line and
    /// without its colon: `def jv(v: f64, z: complex128) -> complex128`.
    pub(super) fn header(&self, file: File, overload: NodeId) -> String {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        let statement = tree
            .children_with(tree.root(), Role::Body)
            .find(|&statement| tree.child(statement, Role::Name) == Some(overload));
        let Some(statement) = statement else {
            return tree.text(overload, text).to_owned();
        };
        // A decorator, `@elementwise`, says nothing about the arguments.
        let start = tree
            .children_with(statement, Role::Decorator)
            .last()
            .map_or(tree.span(statement).start(), |decorator| {
                tree.span(decorator).end()
            });
        one_line(text[start as usize..].trim_start())
    }
}

/// The header of the definition that `source` starts with, up to the `:` that ends it, on one
/// line: a signature written over several lines, as `newton`'s are, has its line breaks and
/// indentation collapsed to single spaces and its trailing comma dropped.
pub(super) fn one_line(source: &str) -> String {
    let mut depth = 0_u32;
    let mut quote = None;
    let mut end = source.len();
    for (index, character) in source.char_indices() {
        if let Some(open) = quote {
            if character == open {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => quote = Some(character),
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => {
                end = index;
                break;
            }
            _ => {}
        }
    }
    source[..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(", )", ")")
}

#[cfg(test)]
mod tests {
    use super::one_line;

    #[test]
    fn a_header_on_one_line_stays_as_written() {
        assert_eq!(
            one_line("def jv(v: f64, z: complex128) -> complex128:\n    return z\n"),
            "def jv(v: f64, z: complex128) -> complex128"
        );
    }

    #[test]
    fn a_header_over_several_lines_is_joined() {
        let source = "def newton[*Ts](\n    func: Callable[[f64, *Ts], f64],\n    x0: f64,\n    \
                      label: str = \"a: b\",\n) -> f64:\n    return x0\n";
        assert_eq!(
            one_line(source),
            "def newton[*Ts](func: Callable[[f64, *Ts], f64], x0: f64, label: str = \"a: b\") -> f64"
        );
    }
}
