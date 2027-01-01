//! What to write instead, for the type errors a Python programmer's first programs hit most
//! (roadmap 1.7.90): a list where an array is needed, a whole number where a float is, `+`
//! between text and a number, and arithmetic on every element of a list. Python or `NumPy`
//! converts each of these without a word; Baryon converts nothing silently, so the error's note
//! shows the conversion with the program's own names in it.

use super::Body;
use super::calls::Arguments;
use super::overload_notes::Candidate;
use super::relations;
use crate::traits::Trait;
use database::File;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Complex, Float, Integer, Primitive, Type, TypeKind};

/// The most characters of the program's own text a note repeats; a longer value is written
/// `value` in its place.
const LONGEST: usize = 40;

impl<'db> Body<'db> {
    /// The note for one color given as `c`, `ax.scatter(x, y, c="crimson")`, where the overloads
    /// among `candidates` take an array of values by that name and one color as `color`; `None`
    /// for any other call.
    pub(super) fn one_color_note(
        &self,
        candidates: &[Candidate<'db>],
        arguments: &Arguments,
    ) -> Option<String> {
        let types = |name: &'static str| {
            candidates
                .iter()
                .flat_map(|candidate| &candidate.parameters)
                .filter(move |parameter| parameter.name == name)
                .map(|parameter| match parameter.ty.kind(self.db) {
                    TypeKind::Optional(inner) => inner.kind(self.db),
                    kind => kind,
                })
        };
        let is_values = |kind: &TypeKind<'db>| matches!(kind, TypeKind::Array { rank: 1, .. });
        let &(_, value) = arguments
            .keywords
            .iter()
            .find(|&&(name, _)| self.tree.text(name, self.text) == "c")?;
        let is_text = matches!(self.typed.expression(value)?.kind(self.db), TypeKind::Str);
        let values = types("c").count() > 0 && types("c").all(is_values);
        let one_color = types("color").any(|kind| matches!(kind, TypeKind::Str));
        (is_text && values && one_color).then(|| {
            format!(
                "`c` takes an array of values; for one color, write `color={}`",
                self.quoted(value)
            )
        })
    }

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
        if let Some(note) = self.json_note(found, &value, Some(wanted)) {
            return Some(note);
        }
        if let Some((number, unit)) = self.quantity_parts(found)
            && self.quantity_parts(wanted).is_none()
            && number == wanted
        {
            let value = match self.tree.kind(node) {
                SyntaxKind::BinaryOperation => format!("({value})"),
                _ => value,
            };
            return Some(format!(
                "`{value}.value` is the number alone, in `{unit}`; `.to_value(...)` gives it in a \
                 unit you name"
            ));
        }
        match (wanted.kind(self.db), found.kind(self.db)) {
            (TypeKind::Array { element, rank: 1 }, TypeKind::List(item)) => {
                self.list_note(&value, *element, *item)
            }
            (TypeKind::Tuple(items), TypeKind::List(item))
                if self.tree.kind(node) == SyntaxKind::List
                    && items.len() == self.tree.children(node).count()
                    && items.iter().all(|wanted| wanted == item) =>
            {
                let inside = value.trim_start_matches('[').trim_end_matches(']');
                Some(format!("write a tuple: `({inside})`"))
            }
            (TypeKind::Array { element, rank: 1 }, TypeKind::OptionalArray(item))
                if element == item =>
            {
                Some(self.filling_note(node, *item))
            }
            (TypeKind::List(item), TypeKind::Str) if *item == found => Some(format!(
                "`list({value})` is the list of its characters, and `[{value}]` a list of one text"
            )),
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
                TypeKind::Primitive(Primitive::Complex(Complex::C128)),
                TypeKind::Primitive(Primitive::Float(_) | Primitive::Integer(_)),
            ) => Some(format!("convert it: `complex({value})`")),
            // `n: int = 3.0`: Python keeps the float under an `int` annotation without a word.
            (
                TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                TypeKind::Primitive(Primitive::Float(_)),
            ) => Some(format!(
                "say how it becomes whole: `int({value})` drops the fraction, `round({value})` rounds"
            )),
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: item,
                    rank: given,
                },
            ) if rank == given
                && self.is_arithmetic_number(*item)
                && matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(Primitive::Float(_))
                ) =>
            {
                self.float_array_note((node, value), *element, *item)
            }
            // `xs.extend((2, 3))`: Python takes anything it can loop over.
            (TypeKind::List(item), TypeKind::Tuple(items))
                if items
                    .iter()
                    .all(|given| relations::compatible(self.db, *item, *given)) =>
            {
                Some(self.listed_note(node, &value))
            }
            _ => self.library_conversion_note(&value, wanted, found),
        }
    }

    /// How the array `node`, written `value`, of numbers of the type `item` becomes one of the
    /// float type `element`; `None` for a call that is better told the type to make.
    fn float_array_note(
        &self,
        (node, value): (NodeId, String),
        element: Type<'db>,
        item: Type<'db>,
    ) -> Option<String> {
        if self.complex(item).is_some() {
            return Some(format!(
                "it takes real numbers only: `{value}.real` is the real part of each, without the \
                 imaginary one"
            ));
        }
        let value = match self.tree.kind(node) {
            // All but `Array([1, 2])`, which has nowhere to say its type.
            SyntaxKind::Call if !value.starts_with("Array([") => return None,
            SyntaxKind::Call | SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript => {
                value
            }
            _ => format!("({value})"),
        };
        Some(format!(
            "convert it: `{value}.astype({})`",
            self.show(element)
        ))
    }

    /// How the tuple `node`, written `value`, is written as a list.
    fn listed_note(&self, node: NodeId, value: &str) -> String {
        let inside = value
            .strip_prefix('(')
            .and_then(|value| value.strip_suffix(')'));
        match inside {
            Some(inside) if self.tree.kind(node) == SyntaxKind::Tuple => {
                format!("write a list: `[{}]`", inside.trim_end_matches(','))
            }
            _ => format!("write its items in a list: `[{value}[0], ...]`"),
        }
    }

    /// How an argument of whole numbers among `arguments`, of the types `found`, becomes floats
    /// for a type parameter bound by `Float`; `None` for another bound.
    pub(super) fn float_note(
        &self,
        bound: Trait,
        arguments: &[(NodeId, usize)],
        found: &[Option<Type<'db>>],
    ) -> Option<String> {
        if bound != Trait::Float {
            return None;
        }
        let f64 = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        arguments.iter().zip(found).find_map(|(&(node, _), ty)| {
            let ty = (*ty)?;
            let wanted = match ty.kind(self.db) {
                TypeKind::Array { rank, .. } => {
                    let rank = *rank;
                    Type::new(self.db, TypeKind::Array { element: f64, rank })
                }
                _ => f64,
            };
            self.conversion_note(node, wanted, ty)
        })
    }

    /// How the list written `value`, whose items are `item`s, becomes an array of `element`s.
    fn list_note(&self, value: &str, element: Type<'db>, item: Type<'db>) -> Option<String> {
        let any = matches!(element.kind(self.db), TypeKind::Parameter { .. });
        let numbers = self.is_arithmetic_number(item);
        if element == item || any && numbers {
            Some(format!("an array is made from a list: `Array({value})`"))
        } else if self.is_arithmetic_number(element) && numbers {
            Some(format!(
                "an array is made from a list: `Array({value}).astype({})`",
                self.show(element)
            ))
        } else {
            None
        }
    }

    /// The value `node` written as an `expected`, a number or a tuple of them, when a number that
    /// belongs there stands alone in a list, a tuple or an array: `1.0` for `[1.0]`, `(1.0,)` and
    /// `Array([1.0])`, and `(0.0, 5.0)` for `([0.0], [5.0])`. `SciPy` takes such a value for one
    /// number, as the guess `p0=[1.0]` of a model with one parameter. `None` for anything else.
    pub(super) fn plain_numbers(&self, node: NodeId, expected: Type<'db>) -> Option<String> {
        let wanted = match expected.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => expected,
        };
        let items: Vec<NodeId> = self.tree.children(node).collect();
        match (wanted.kind(self.db), self.tree.kind(node)) {
            (TypeKind::Tuple(types), SyntaxKind::Tuple) if types.len() == items.len() => {
                let alone = |(&item, &ty)| self.plain_numbers(item, ty);
                let pairs = || items.iter().zip(types);
                pairs().find_map(alone)?;
                let numbers: Vec<String> = pairs()
                    .map(|pair| alone(pair).or_else(|| self.number_text(*pair.0, *pair.1)))
                    .collect::<Option<_>>()?;
                Some(format!("({})", numbers.join(", ")))
            }
            (TypeKind::Primitive(Primitive::Float(_)), SyntaxKind::List | SyntaxKind::Tuple) => {
                let [item] = items[..] else { return None };
                self.number_text(item, wanted)
            }
            (TypeKind::Primitive(Primitive::Float(_)), SyntaxKind::Call) => {
                let [list] = self.arguments(node).positional[..] else {
                    return None;
                };
                let array = matches!(
                    self.typed.expression(node)?.kind(self.db),
                    TypeKind::Array { rank: 1, .. }
                );
                (array && self.tree.kind(list) == SyntaxKind::List)
                    .then(|| self.plain_numbers(list, wanted))?
            }
            _ => None,
        }
    }

    /// The text of the expression `node` when it is a number a `wanted` parameter takes as it
    /// stands: a value of that type, or a number written out, `2` for an `f64` included.
    fn number_text(&self, node: NodeId, wanted: Type<'db>) -> Option<String> {
        let text = self.quoted(node);
        let fits = self.typed.expression(node) == Some(wanted) || text.parse::<f64>().is_ok();
        fits.then_some(text)
    }

    /// What to do about an array of type `found` given to a function of the program's own, in
    /// `file`, that takes one number, `expected`: `NumPy`'s functions take either, and a function
    /// here takes the type its parameter is declared with.
    pub(super) fn one_number_note(
        &self,
        file: Option<File>,
        expected: Type<'db>,
        found: Type<'db>,
    ) -> Option<String> {
        let library = |file: File| database::library_module(file.source(self.db).name()).is_some();
        let number = matches!(
            expected.kind(self.db),
            TypeKind::Primitive(Primitive::Float(_) | Primitive::Integer(_))
        );
        let TypeKind::Array { element, .. } = found.kind(self.db) else {
            return None;
        };
        (number && self.is_arithmetic_number(*element) && file.is_some_and(|file| !library(file)))
            .then(|| {
                format!(
                    "the parameter takes one number: declare it `{}` to compute on the whole \
                     array, or call the function once for each element",
                    self.show(found)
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
            return Some(
                "write the number inside an f-string, `f\"n = {n}\"`, or turn text that holds a \
                 number into one: `int(text)`",
            );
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

    /// How to index an array of `rank` dimensions that `node` indexes with too many of `indices`,
    /// `new_axes` of them `None`, or with too few beside a `...`, or a `DeviceArray` indexed
    /// with too few, whose rows are views only when written `d[0:2, :]` (roadmap 1.14.39).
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
        let sliced = indices.iter().any(|&index| self.takes_range(index));
        let mut written: Vec<String> = indices.iter().map(|&index| self.quoted(index)).collect();
        // Two `...` say nothing about where the missing dimensions go; NumPy refuses them too.
        let dots = written.iter().filter(|index| *index == "...").count();
        match array {
            Some(_) if indices.len() < rank && dots == 0 && !sliced => format!(
                "a loop on a GPU reads and writes one element at a time: write all {rank} indices"
            ),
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
