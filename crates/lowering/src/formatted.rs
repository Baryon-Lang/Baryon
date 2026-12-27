//! f-strings and `str(value)` (decision 0022), each one [`Format`](Rvalue::Format) rvalue whose
//! pieces are literal text and values read in place.
//!
//! An interpolation is `{value}`, with any of three things after the value, as in Python:
//!
//! - `=` writes the source of the value and the `=` first, `f"{x=}"` gives `x=1.5`, and then the
//!   value as `repr` writes it, unless a conversion or a specification follows (roadmap 1.7.76).
//! - `!r` writes the value as `repr` does, and `!s` as `print` does.
//! - `:` and a format specification. One written out is parsed when compiling. One that holds
//!   values of its own, `{x:{align}{width}}`, is built as text when the program runs, and the
//!   runtime reads it (roadmap 1.7.75). Where the values are the width and the precision,
//!   `{x:{width}.{digits}f}`, the `filled_specs` module needs no text.

use crate::builder::Builder;
use crate::escapes::{self, string};
use mir::{Local, Piece, Place, Rvalue};
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{FormatSpec, Presentation, Type, TypeKind};

/// How an interpolated value is written.
#[derive(Clone)]
enum Form {
    /// As `print` writes it, or as the specification says.
    Shown(FormatSpec),
    /// As `repr` writes it.
    Repr,
    /// With the specification at this node, which holds values.
    Made(NodeId),
}

impl<'db> Builder<'db> {
    /// Writes the text `node` stands for into `place`: that of an f-string, its literal text and
    /// each interpolated value with its specification, which the checker has checked against the
    /// value's type; or the specification a class's `__format__` is given (decision 0108), any
    /// value inside it formatted, where an interpolation stands for the `""` of one without.
    pub(crate) fn formatted(&mut self, place: Place, node: NodeId) {
        let pieces = match self.tree.kind(node) {
            SyntaxKind::Interpolation => Some(Vec::new()),
            SyntaxKind::FormatSpecification => self.pieces(node, self.in_raw_text(node)),
            _ => self.formatted_pieces(node),
        };
        if let Some(pieces) = pieces {
            self.assign(place, Rvalue::Format(pieces), node);
        }
    }

    /// The pieces of the f-string `node`. `None` after a report.
    fn formatted_pieces(&mut self, node: NodeId) -> Option<Vec<Piece>> {
        self.pieces(node, self.is_raw(node))
    }

    /// Whether the f-string `node` has the prefix `r`.
    fn is_raw(&self, node: NodeId) -> bool {
        self.text_of(node)
            .chars()
            .take_while(|&letter| letter != '"' && letter != '\'')
            .any(|letter| letter.eq_ignore_ascii_case(&'r'))
    }

    /// The pieces that write the value of `node` as `print` does: those of the f-string itself
    /// when it is one, which saves making its text first. `None` after a report.
    pub(crate) fn shown_pieces(&mut self, node: NodeId) -> Option<Vec<Piece>> {
        if self.tree.kind(node) == SyntaxKind::FormattedString {
            return self.formatted_pieces(node);
        }
        let mut pieces = Vec::new();
        let shown = Form::Shown(FormatSpec::default());
        self.value_pieces(node, &shown, false, &mut pieces)?;
        Some(pieces)
    }

    /// The pieces of `node`, an f-string or a format specification with values, whose literal
    /// text is `raw` when the f-string has the prefix `r`. `None` after a report.
    fn pieces(&mut self, node: NodeId, raw: bool) -> Option<Vec<Piece>> {
        let mut pieces = Vec::new();
        let items: Vec<NodeId> = self.tree.children(node).collect();
        for item in items {
            let refused = match self.tree.kind(item) {
                SyntaxKind::StringLiteral => match string(self.text_of(item)) {
                    Some(text) => {
                        pieces.push(Piece::Text(text));
                        continue;
                    }
                    None => "strings with `\\N{…}` escapes or a `b` prefix",
                },
                SyntaxKind::FormattedText => match escapes::formatted(self.text_of(item), raw) {
                    Some(text) => {
                        pieces.push(Piece::Text(text));
                        continue;
                    }
                    None => "f-string text with `\\N{…}` escapes",
                },
                SyntaxKind::Interpolation => {
                    self.interpolation(item, raw, &mut pieces)?;
                    continue;
                }
                _ => "this part of an f-string",
            };
            self.unsupported(item, refused);
            return None;
        }
        Some(pieces)
    }

    /// Adds to `pieces` the text of the interpolation `item`. `None` after a report.
    fn interpolation(&mut self, item: NodeId, raw: bool, pieces: &mut Vec<Piece>) -> Option<()> {
        let flags = self.tree.node(item).flags();
        if flags.contains(Flags::CONVERT_ASCII) {
            self.unsupported(item, "`!a` in an f-string");
            return None;
        }
        let value = self.tree.child(item, Role::Value)?;
        let debug = flags.contains(Flags::DEBUG);
        if debug {
            pieces.push(Piece::Text(self.debug_text(item, value)));
        }
        // The checker recorded the call of the class's own `__format__` (decision 0108).
        if self.typed.call(item).is_some() {
            let text = self.temporary(Type::new(self.db, TypeKind::Str), item);
            self.call(Place::from(text), item);
            self.drop_later(text);
            pieces.push(Piece::Value(Place::from(text), FormatSpec::default()));
            return Some(());
        }
        let format = self.tree.child(item, Role::Format);
        let plain = flags.contains(Flags::CONVERT_STR);
        let repr = flags.contains(Flags::CONVERT_REPR) || debug && !plain && format.is_none();
        let written = if repr {
            Form::Repr
        } else {
            Form::Shown(FormatSpec::default())
        };
        let Some(format) = format else {
            return self.value_pieces(value, &written, raw, pieces);
        };
        if !repr
            && !plain
            && let Some(piece) = self.unit_formatted(value, format)
        {
            pieces.push(piece);
            return Some(());
        }
        let form = self.specification(format)?;
        if !repr && !plain {
            return self.value_pieces(value, &form, raw, pieces);
        }
        // A conversion makes text first, and the specification formats the text.
        let mut converted = Vec::new();
        self.value_pieces(value, &written, raw, &mut converted)?;
        let text = Place::from(self.new_text(converted, item));
        let str_type = Type::new(self.db, TypeKind::Str);
        let piece = self.piece(text, str_type, &form, raw)?;
        pieces.push(piece);
        Some(())
    }

    /// Whether the innermost f-string around `node` has the prefix `r`.
    fn in_raw_text(&self, node: NodeId) -> bool {
        let inside = self.tree.node(node);
        let mut raw = false;
        let mut next = Some(self.function);
        while let Some(around) = next {
            if self.tree.kind(around) == SyntaxKind::FormattedString {
                raw = self.is_raw(around);
            }
            next = self.tree.children(around).find(|&child| {
                let child = self.tree.node(child);
                child.start() <= inside.start() && inside.end() <= child.end()
            });
        }
        raw
    }

    /// The text `{value=}` writes before the value of the interpolation `item`: the source from
    /// the brace up to the `=` and the space around it, as Python copies it.
    fn debug_text(&self, item: NodeId, value: NodeId) -> String {
        let inside = self.text_of(item).get(1..).unwrap_or_default();
        let before = self.tree.node(value).end() - self.tree.node(item).start() - 1;
        let before = usize::try_from(before).unwrap_or_default();
        let (expression, rest) = inside.split_at_checked(before).unwrap_or((inside, ""));
        // Between the value and its `=` stand only the brackets that close around the value.
        let equals = rest.find('=').map_or(0, |at| at + 1);
        let after = rest[equals..].len() - rest[equals..].trim_start().len();
        format!("{expression}{}", &rest[..equals + after])
    }

    /// How the specification `format` writes a value: parsed when it is written out, and made as
    /// the program runs when it holds values. `None` when it does not parse, which the checker
    /// reported.
    fn specification(&self, format: NodeId) -> Option<Form> {
        let Some(text) = self.written_specification(format) else {
            return Some(Form::Made(format));
        };
        FormatSpec::parse(&text).ok().map(Form::Shown)
    }

    /// The text of the specification `format`, or `None` when it holds values.
    pub(crate) fn written_specification(&self, format: NodeId) -> Option<String> {
        let mut text = String::new();
        for part in self.tree.children(format) {
            if self.tree.kind(part) != SyntaxKind::FormattedText {
                return None;
            }
            text.push_str(self.text_of(part));
        }
        Some(text)
    }

    /// `str(value)` into `place`: a new `str` with the text `print` and `f"{value}"` write
    /// (roadmap 1.7.68).
    ///
    /// Cost: one new string; `value` is only read.
    pub(crate) fn text_of_value(&mut self, place: Place, value: NodeId, node: NodeId) {
        if let Some(pieces) = self.shown_pieces(value) {
            self.assign(place, Rvalue::Format(pieces), node);
        }
    }

    /// `repr(value)` into `place`: a new `str` with the text `f"{value!r}"` writes (roadmap
    /// 1.7.121.4).
    ///
    /// Cost: one new string; `value` is only read.
    pub(crate) fn quoted_text_of_value(&mut self, place: Place, value: NodeId, node: NodeId) {
        let mut pieces = Vec::new();
        if self
            .value_pieces(value, &Form::Repr, false, &mut pieces)
            .is_some()
        {
            self.assign(place, Rvalue::Format(pieces), node);
        }
    }

    /// `hex(value)`, `bin(value)` or `oct(value)`, as `name` says, into `place`: the integer as
    /// `f"{value:#x}"` writes it (roadmap 1.7.154).
    pub(crate) fn digits_of_value(
        &mut self,
        place: Place,
        name: &str,
        value: NodeId,
        node: NodeId,
    ) {
        let presentation = match name {
            "hex" => Presentation::Hex,
            "bin" => Presentation::Binary,
            _ => Presentation::Octal,
        };
        let spec = FormatSpec {
            alternate: true,
            presentation,
            ..FormatSpec::default()
        };
        let mut pieces = Vec::new();
        if self
            .value_pieces(value, &Form::Shown(spec), false, &mut pieces)
            .is_some()
        {
            self.assign(place, Rvalue::Format(pieces), node);
        }
    }

    /// Adds to `pieces` the text of `value` in `form`. A unit is its name, a quantity is followed
    /// by its unit (decision 0078), and a `Path` is its text, as in Python. `None` after a
    /// report.
    fn value_pieces(
        &mut self,
        value: NodeId,
        form: &Form,
        raw: bool,
        pieces: &mut Vec<Piece>,
    ) -> Option<()> {
        let unit = self.unit_text(value);
        if let Some((name, true)) = unit {
            if matches!(form, Form::Made(_)) {
                self.unsupported(value, "a format specification with a value on a unit");
                return None;
            }
            self.unit_calls(value);
            pieces.push(Piece::Text(name));
            return Some(());
        }
        let ty = self.ty(value);
        let place = self.borrow(value);
        let shown = self.shown_place(value, place.clone(), ty, matches!(form, Form::Repr));
        match form {
            // `print` writes a path inside a list as Python does too.
            Form::Repr if self.is_path(ty) => pieces.extend([
                Piece::Text("PosixPath(".to_owned()),
                Piece::Repr(shown),
                Piece::Text(")".to_owned()),
            ]),
            // The text the library makes of a frame or of an array with missing values is not
            // a `str` of the program's, to be quoted.
            Form::Repr if shown != place => {
                pieces.push(Piece::Value(shown, FormatSpec::default()));
            }
            _ => {
                let piece = self.piece(shown, ty, form, raw)?;
                pieces.push(piece);
            }
        }
        pieces.extend(unit.map(|(suffix, _)| Piece::Text(suffix)));
        Some(())
    }

    /// The piece that writes the value of type `ty` at `place` in `form`, building the text of a
    /// specification that holds values, after the value as Python does. `None` after a report.
    fn piece(&mut self, place: Place, ty: Type<'db>, form: &Form, raw: bool) -> Option<Piece> {
        Some(match form {
            Form::Shown(spec) => Piece::Value(place, spec.clone()),
            Form::Repr => Piece::Repr(place),
            Form::Made(format) => {
                if let Some(spec) = self.filled_spec(*format, ty) {
                    return Some(Piece::Formatted(place, Place::from(spec)));
                }
                let written = self.pieces(*format, raw)?;
                let spec = self.new_text(written, *format);
                Piece::Formatted(place, Place::from(spec))
            }
        })
    }

    /// A new `str` built of `pieces`, dropped when the statement ends.
    pub(crate) fn new_text(&mut self, pieces: Vec<Piece>, node: NodeId) -> Local {
        let text = self.temporary(Type::new(self.db, TypeKind::Str), node);
        self.assign(Place::from(text), Rvalue::Format(pieces), node);
        self.drop_later(text);
        text
    }
}
