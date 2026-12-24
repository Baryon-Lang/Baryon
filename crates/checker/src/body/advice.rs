//! What to write instead, for the type errors a Python programmer's first programs hit most
//! (roadmap 1.7.90): a list where an array is needed, a whole number where a float is, `+`
//! between text and a number, and arithmetic on every element of a list. Python or `NumPy`
//! converts each of these without a word; Baryon converts nothing silently, so the error's note
//! shows the conversion with the program's own names in it.

use super::Body;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

/// The most characters of the program's own text a note repeats; a longer value is written
/// `value` in its place.
const LONGEST: usize = 40;

impl<'db> Body<'db> {
    /// How the value `node`, of type `found`, is written as an `expected`, or `None` when no
    /// one conversion does it.
    pub(super) fn conversion_note(
        &self,
        node: NodeId,
        expected: Type<'db>,
        found: Type<'db>,
    ) -> Option<String> {
        let wanted = match expected.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => expected,
        };
        let value = self.quoted(node);
        if let (Some((_, unit)), TypeKind::Primitive(primitive)) =
            (self.quantity_parts(wanted), found.kind(self.db))
        {
            let value = match self.tree.kind(node) {
                SyntaxKind::BinaryOperation => format!("({value})"),
                _ => value,
            };
            let unit = unit.to_string();
            return (*primitive != Primitive::Bool).then(|| {
                if unit.chars().all(char::is_alphabetic) {
                    format!("give the number its unit: `{value} * u.{unit}`")
                } else {
                    "give the number its unit, as in `3.0 * (u.km / u.s)`".to_owned()
                }
            });
        }
        match (wanted.kind(self.db), found.kind(self.db)) {
            (TypeKind::Array { element, rank: 1 }, TypeKind::List(item)) => {
                if element == item {
                    Some(format!("an array is made from a list: `Array({value})`"))
                } else if self.is_arithmetic_number(*element) && self.is_arithmetic_number(*item) {
                    Some(format!(
                        "an array is made from a list: `Array({value}).astype({})`",
                        self.show(*element)
                    ))
                } else {
                    None
                }
            }
            (TypeKind::Array { element, rank: 1 }, TypeKind::OptionalArray(item))
                if element == item =>
            {
                Some(self.filling_note(node, *item))
            }
            (TypeKind::TextArray, TypeKind::OptionalArray(item))
                if matches!(item.kind(self.db), TypeKind::Str) =>
            {
                Some(self.filling_note(node, *item))
            }
            (
                TypeKind::Primitive(Primitive::Float(_)),
                TypeKind::Primitive(Primitive::Integer(_)),
            ) => Some(format!("convert it: `{}({value})`", self.show(wanted))),
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: item,
                    rank: given,
                },
            ) if rank == given
                && matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(Primitive::Float(_))
                )
                && matches!(
                    item.kind(self.db),
                    TypeKind::Primitive(Primitive::Integer(_))
                ) =>
            {
                Some(format!(
                    "convert it: `{}.astype({})`",
                    self.quoted_value(node),
                    self.show(*element)
                ))
            }
            (TypeKind::Primitive(_), TypeKind::Array { element, rank: 1 })
                if *element == wanted =>
            {
                Some(format!(
                    "this takes one number at a time: `Array([f(x) for x in {value}])`, with the \
                     function's name for `f`"
                ))
            }
            (TypeKind::Callable { returns, .. }, _) => self.failing_function_note(*returns, found),
            _ => None,
        }
    }

    /// The note for a function `found` that can fail where one that `returns` a plain value is
    /// needed, as `brentq` needs: `None` when either is not so.
    fn failing_function_note(&self, returns: Type<'db>, found: Type<'db>) -> Option<String> {
        let (name, callable) = match found.kind(self.db) {
            TypeKind::Function { item, callable, .. } => (self.function_name(*item), *callable),
            _ => return None,
        };
        let TypeKind::Callable { returns: given, .. } = callable.kind(self.db) else {
            return None;
        };
        let TypeKind::Fallible { value, errors } = given.kind(self.db) else {
            return None;
        };
        let errors: Vec<String> = errors
            .iter()
            .map(|&error| format!("`{}`", self.show(error)))
            .collect();
        (*value == returns).then(|| {
            format!(
                "`{name}` can fail, and this call has no way to pass its error on: catch {} inside \
                 `{name}` and return a value there, such as `nan` for an `f64`",
                errors.join(" and ")
            )
        })
    }

    /// How the values of `node`, an array with missing values whose elements are `element`s,
    /// become an array without them: pandas's functions skip a missing value or carry NaN, and
    /// here the program says which.
    pub(super) fn filling_note(&self, node: NodeId, element: Type<'db>) -> String {
        let value = match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript | SyntaxKind::Call => {
                self.quoted(node)
            }
            _ => format!("({})", self.quoted(node)),
        };
        let left_out = format!("`{value}.dropna()` leaves the missing values out");
        match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Float(_)) => format!(
                "{left_out}, and `{value}.fillna(nan)`, after `from math import nan`, puts NaN in \
                 their place"
            ),
            TypeKind::Primitive(Primitive::Integer(_)) => {
                format!("{left_out}, and `{value}.fillna(0)` puts a number in their place")
            }
            _ => left_out,
        }
    }

    /// What does the work of `left operator right`, which no operator combines: text and a
    /// number, or a list of numbers and a number.
    pub(super) fn combining_note(
        &self,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<&'static str> {
        let text = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Str);
        let numbers = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::List(element) if self.is_arithmetic_number(*element));
        if operator == Operator::Add
            && (text(left) && self.is_arithmetic_number(right)
                || self.is_arithmetic_number(left) && text(right))
        {
            return Some("write the number inside an f-string: `f\"n = {n}\"`");
        }
        let arithmetic = matches!(
            operator,
            Operator::Add
                | Operator::Subtract
                | Operator::Multiply
                | Operator::Divide
                | Operator::Power
        );
        (arithmetic
            && (numbers(left) || numbers(right))
            && [left, right]
                .iter()
                .all(|&ty| numbers(ty) || self.is_arithmetic_number(ty)))
        .then_some(
            "arithmetic on every element is an array's: make one from the list, `Array(values)`",
        )
    }

    /// Whether `ty` is a number, which `bool` is not.
    pub(super) fn is_arithmetic_number(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Primitive(primitive) if *primitive != Primitive::Bool)
    }

    /// The program's text for `node` where a note can repeat it, and `value` when it is long or
    /// covers several lines.
    pub(super) fn quoted(&self, node: NodeId) -> String {
        let text = self.tree.text(node, self.text);
        if text.len() > LONGEST || text.contains('\n') {
            return "value".to_owned();
        }
        text.to_owned()
    }

    /// The program's text for `node` as the value before a `.` or a `[`, in parentheses where the
    /// text alone would read as another calculation: `(a + b)` of `(a + b)[0]`.
    pub(super) fn quoted_value(&self, node: NodeId) -> String {
        let text = self.quoted(node);
        let binds = matches!(
            self.tree.kind(node),
            SyntaxKind::BinaryOperation
                | SyntaxKind::UnaryOperation
                | SyntaxKind::BooleanOperation
                | SyntaxKind::Compare
                | SyntaxKind::Conditional
                | SyntaxKind::NamedExpression
                | SyntaxKind::Await
        );
        if binds && text != "value" {
            return format!("({text})");
        }
        text
    }

    /// How to index an array of `rank` dimensions that `node` indexes with too few or too many
    /// of `indices`, `new_axes` of them `None`: `a[0]` on a grid is its first row, `a[0, :]`.
    pub(super) fn missing_slices(
        &self,
        node: NodeId,
        rank: usize,
        indices: &[NodeId],
        new_axes: usize,
    ) -> String {
        if new_axes > 0 {
            return "`None` adds a dimension and takes none: write `:` for each of the array's, \
                    such as `x[None, :]`"
                .to_owned();
        }
        let array = self.tree.child(node, Role::Value);
        let mut written: Vec<String> = indices.iter().map(|&index| self.quoted(index)).collect();
        // Two `...` say nothing about where the missing dimensions go; NumPy refuses them too.
        let dots = written.iter().filter(|index| *index == "...").count();
        match array {
            Some(array) if indices.len() < rank && dots < 2 => {
                // NumPy's `c[1, ...]` stands for as many `:` as the array has dimensions left.
                if let Some(at) = written.iter().position(|index| index == "...") {
                    let filled = vec![":".to_owned(); rank + 1 - written.len()];
                    written.splice(at..=at, filled);
                }
                written.resize(rank, ":".to_owned());
                format!(
                    "take a row or column with a slice: `{}[{}]`",
                    self.quoted_value(array),
                    written.join(", ")
                )
            }
            _ => "take a row or column with a slice, such as `a[i, :]`".to_owned(),
        }
    }

    /// Adds how a column is added to the error for the assignment target `target`,
    /// `df["snr"]`, when the frame has no such column: pandas adds one, and here a frame's type
    /// lists its columns, so `assign` makes a frame of another type. `reported` is how many
    /// errors there were before the target was checked.
    pub(super) fn advise_new_column(&mut self, target: NodeId, reported: usize) {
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
        let name = self.quoted(index);
        let name = name.trim_matches(['"', '\'']);
        let plain = !name.is_empty()
            && name
                .chars()
                .all(|letter| letter.is_alphanumeric() || letter == '_');
        if !is_frame
            || !plain
            || self.tree.kind(index) != SyntaxKind::StringLiteral
            || self.lowerer.diagnostics.len() != reported + 1
        {
            return;
        }
        let advice = format!(
            "a new column makes a new frame: `with_{name} = {}.assign({name}=...)`",
            self.quoted(frame)
        );
        if let Some(error) = self.lowerer.diagnostics.pop() {
            self.lowerer.diagnostics.push(error.with_note(advice));
        }
    }
}
