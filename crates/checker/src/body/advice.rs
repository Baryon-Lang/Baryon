//! What to write instead, for the type errors a Python programmer's first programs hit most
//! (roadmap 1.7.90): a list where an array is needed, a whole number where a float is, `+`
//! between text and a number, and arithmetic on every element of a list. Python or `NumPy`
//! converts each of these without a word; Baryon converts nothing silently, so the error's note
//! shows the conversion with the program's own names in it.

use super::Body;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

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
            (
                TypeKind::Primitive(Primitive::Float(_)),
                TypeKind::Primitive(Primitive::Integer(_)),
            ) => Some(format!("convert it: `{}({value})`", self.show(wanted))),
            _ => None,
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
    fn is_arithmetic_number(&self, ty: Type<'db>) -> bool {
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
        match array {
            Some(array) if indices.len() < rank => {
                let mut written: Vec<String> =
                    indices.iter().map(|&index| self.quoted(index)).collect();
                // NumPy's `c[1, ...]` stands for as many `:` as the array has dimensions left.
                if let Some(at) = written.iter().position(|index| index == "...") {
                    let filled = vec![":".to_owned(); rank + 1 - written.len()];
                    written.splice(at..=at, filled);
                }
                written.resize(rank, ":".to_owned());
                format!(
                    "take a row or column with a slice: `{}[{}]`",
                    self.quoted(array),
                    written.join(", ")
                )
            }
            _ => "take a row or column with a slice, such as `a[i, :]`".to_owned(),
        }
    }

    /// How to choose elements of the array `node` indexes, of type `base`, when `indices` hold an
    /// array in a way that is not built: `NumPy`'s choices along the second axis, `a[:, j]`, of
    /// one element a row, `a[i, j]`, and by positions in two dimensions, `a[p]`, each written
    /// with the choices along the first axis that are (roadmap 1.14.36). The rows chosen with a
    /// slice beside them, `a[i, :]`, need no slice.
    pub(super) fn choice_advice(
        &self,
        node: NodeId,
        base: Type<'db>,
        indices: &[NodeId],
    ) -> String {
        let rank_of = |index: &NodeId| match self.recorded(*index).map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { element, rank }) => {
                let positions = matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(Primitive::Integer(Integer::I64))
                );
                let mask = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
                (positions || mask).then_some((*rank, positions))
            }
            _ => None,
        };
        let numbers = match base.kind(self.db) {
            TypeKind::Array { element, rank } => {
                matches!(element.kind(self.db), TypeKind::Primitive(_)).then_some(*rank)
            }
            _ => None,
        };
        let whole = |index: NodeId| self.tree.text(index, self.text) == ":";
        let array = match self.tree.child(node, Role::Value) {
            Some(array) => self.quoted(array),
            None => "a".to_owned(),
        };
        match (numbers, indices) {
            (Some(_), &[rows]) if matches!(rank_of(&rows), Some((2.., true))) => {
                let rows = self.quoted(rows);
                format!(
                    "choose with the positions in one row, then give the result its shape: \
                     `{array}[{rows}.flatten()].copy().reshape(...)`"
                )
            }
            (Some(2), &[rows, columns]) if rank_of(&rows).is_some_and(|(rank, _)| rank == 1) => {
                let chosen = self.quoted(rows);
                if whole(columns) {
                    return format!("rows are chosen with one index: `{array}[{chosen}]`");
                }
                // A mask in one of a pair stands for the positions where it is true.
                let positions = |index: NodeId| match rank_of(&index)? {
                    (1, true) => Some(self.quoted(index)),
                    (1, false) => Some(format!("{}.nonzero()[0]", self.quoted(index))),
                    _ => None,
                };
                if let (Some(rows), Some(columns)) = (positions(rows), positions(columns)) {
                    return format!(
                        "read one element for each pair: \
                         `Array([{array}[r, c] for r, c in zip({rows}, {columns})])`"
                    );
                }
                let columns = self.quoted(columns);
                format!("choose the rows first: `{array}[{chosen}][:, {columns}]`")
            }
            (Some(2), &[rows, columns])
                if whole(rows) && rank_of(&columns).is_some_and(|(rank, _)| rank == 1) =>
            {
                let columns = self.quoted(columns);
                format!("columns are the rows of the transpose: `{array}.T[{columns}].T`")
            }
            _ => "an `Array` takes one array: a mask of `bool`s of its shape, `a[a > 0.0]`, or a \
                  rank-1 mask or `i64` positions choosing along its first axis, `a[order]`"
                .to_owned(),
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
