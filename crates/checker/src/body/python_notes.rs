//! What to write instead of a line that Python takes and Baryon does not: the notes of errors
//! that a program coming from Python meets first (roadmap 1.7.121.9). Each is about the value
//! the line has, so that following it gives a program that builds.

use super::Body;
use super::moves::matched;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Callee, Declaration, Primitive, Type, TypeKind};

/// The longest expression a note repeats; a longer one is written `x`.
const REPEATED: usize = 24;

impl<'db> Body<'db> {
    /// The note for the value `node`, of type `ty`, used where a `bool` is needed, as Python uses
    /// a list that may be empty or a number that may be zero.
    pub(super) fn truth_note(&self, node: NodeId, ty: Type<'db>) -> String {
        match self.plain_truth(node, ty, true) {
            Some(test) => format!("write the test: `{test}`"),
            None => "compare explicitly, such as `n != 0` or `x is not None`".to_owned(),
        }
    }

    /// The note for an operand of `and`, or of `or` when `chooses`. Python's `or` gives the first
    /// operand that counts as true, so it is also how a program gives a default.
    pub(super) fn operand_note(&self, node: NodeId, ty: Type<'db>, chooses: bool) -> String {
        if matches!(ty.kind(self.db), TypeKind::Array { .. }) {
            // A mask of rows, pandas's and `NumPy`'s most common slip.
            let join = if chooses {
                "join masks with `|`, each in brackets: `(a < 1.0) | (a > 2.0)`"
            } else {
                "join masks with `&`, each in brackets: `(a > 1.0) & (a < 2.0)`"
            };
            return join.to_owned();
        }
        if self.short_source(node).is_none() {
            return "`and` and `or` take `bool`s and give a `bool`, never one of the values"
                .to_owned();
        }
        let Some(test) = self.plain_truth(node, ty, true).filter(|_| chooses) else {
            return self.truth_note(node, ty);
        };
        let value = self.short_source(node).unwrap_or("x");
        if self.may_be_none(ty) && self.tree.kind(node) != SyntaxKind::Name {
            // A test for `None` tells of a name alone, so the value of a field, `loan.back`,
            // would stay one that may be `None`.
            let choose = if self.moves(ty) {
                matched(value)
            } else {
                format!(
                    "give it a name first, `found = {value}`, and choose: `found if found is not \
                     None else other`"
                )
            };
            return format!("write the test, `{test}`, or choose a value: {choose}");
        }
        format!("write the test, `{test}`, or choose a value: `{value} if {test} else other`")
    }

    /// The note for `not value`, `value` the node `node` of type `ty`, which is not a `bool`.
    pub(super) fn negation_note(&self, node: NodeId, ty: Type<'db>) -> Option<String> {
        self.plain_truth(node, ty, false)
            .map(|test| format!("write the test: `{test}`"))
    }

    /// The test that says what Python's truth of the value `node`, of type `ty`, says, or its
    /// opposite unless `holds`; `None` for a type whose values Python counts as true.
    fn plain_truth(&self, node: NodeId, ty: Type<'db>, holds: bool) -> Option<String> {
        let test = match ty.kind(self.db) {
            TypeKind::Str
            | TypeKind::List(_)
            | TypeKind::Dict { .. }
            | TypeKind::DataFrame { .. } => {
                let value = self.short_source(node).unwrap_or("xs");
                format!("len({value}) {} 0", if holds { ">" } else { "==" })
            }
            TypeKind::Primitive(primitive) if *primitive != Primitive::Bool => {
                let zero = if matches!(primitive, Primitive::Float(_)) {
                    "0.0"
                } else {
                    "0"
                };
                let value = self.short_source(node).unwrap_or("n");
                format!("{value} {} {zero}", if holds { "!=" } else { "==" })
            }
            TypeKind::Struct(_) if self.dunder_method(ty, "__bool__").is_some() => {
                let value = self.short_source(node).unwrap_or("x");
                format!("{}bool({value})", if holds { "" } else { "not " })
            }
            TypeKind::Struct(_) if self.dunder_method(ty, "__len__").is_some() => {
                let value = self.short_source(node).unwrap_or("xs");
                format!("len({value}) {} 0", if holds { ">" } else { "==" })
            }
            _ if self.may_be_none(ty) => {
                let value = self.short_source(node).unwrap_or("x");
                format!("{value} is{} None", if holds { " not" } else { "" })
            }
            _ => return None,
        };
        Some(test)
    }

    /// Whether `ty` is that of a value or `None`.
    fn may_be_none(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Optional(_) => true,
            TypeKind::Union(members) => members
                .iter()
                .any(|member| matches!(member.kind(self.db), TypeKind::None)),
            _ => false,
        }
    }

    /// The source of `node`, when it is short and names or reads a value.
    fn short_source(&self, node: NodeId) -> Option<&str> {
        let reads = matches!(
            self.tree.kind(node),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript | SyntaxKind::Call
        );
        let text = self.tree.text(node, self.text);
        (reads && text.len() <= REPEATED && !text.contains('\n')).then_some(text)
    }

    /// The note for a list display whose items are of the types `first` and `found`.
    pub(super) fn mixed_items_note(&self, first: Type<'db>, found: Type<'db>) -> Option<String> {
        let number = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(primitive) if *primitive != Primitive::Bool);
        if number(first) && number(found) {
            return Some(
                "write each number as the same type: `1.0` for `1`, and `f64(n)` for an integer \
                 `n`"
                .to_owned(),
            );
        }
        let unitless =
            |unit, plain| matches!(self.quantity_parts(unit), Some((n, _)) if n == plain);
        if unitless(first, found) || unitless(found, first) {
            return Some(
                "a quantity's number alone is its `.value`, and `.to_value(...)` gives it in a \
                 unit you name"
                    .to_owned(),
            );
        }
        let written = |ty: Type<'db>| {
            matches!(
                ty.kind(self.db),
                TypeKind::Primitive(_) | TypeKind::Str | TypeKind::Tuple(_)
            )
        };
        (written(first) && written(found)).then(|| {
            "a list holds values of one type; a tuple, `(1, \"a\")`, or a `Struct` holds different \
             ones"
                .to_owned()
        })
    }

    /// The note for a call of `callee`, which is `target`, with too many arguments, when it is
    /// Python's `type` or builds an error type that has no fields: Python's `Exception` takes any
    /// arguments, and a class here holds what it declares.
    pub(super) fn fieldless_note(
        &self,
        callee: &str,
        target: &Callee<'db>,
    ) -> Option<&'static str> {
        let &Callee::Constructor(class) = target else {
            return None;
        };
        if callee == "type" {
            return Some(
                "a variable's type is known when compiling, and never changes; `match` tells the \
                 members of a union apart",
            );
        }
        match &self.db.declaration(class).declaration {
            Declaration::Struct { fields, error, .. } if *error && fields.is_empty() => {
                Some("give the class a field for what it carries: write `message: str` in its body")
            }
            _ => None,
        }
    }

    /// Adds how a field is declared to the error for the assignment target `target`, `x.count`,
    /// when the struct has no such field: Python adds an attribute this way. `reported` is how
    /// many errors there were before the target was checked.
    pub(super) fn advise_new_field(&mut self, target: NodeId, reported: usize) {
        let is_struct = self.tree.kind(target) == SyntaxKind::Attribute
            && self
                .tree
                .child(target, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Struct(_)));
        if !is_struct || self.lowerer.diagnostics.len() != reported + 1 {
            return;
        }
        if let Some(error) = self.lowerer.diagnostics.pop() {
            self.lowerer.diagnostics.push(error.with_note(
                "a struct has the fields its class declares, and an assignment adds none: declare \
                 it in the class with its type, such as `count: i64 = 0`",
            ));
        }
    }

    /// The note for `item`, a number or text among the operands `items` of `and` or `or` after a
    /// comparison, as in `color == "red" or "blue"`: the question before it written whole. After
    /// `!=`, `or` becomes `and`, since every color is not red or not blue. `None` for `==` under
    /// `and`, which no value could pass, and after `in` and `is`, which do not ask for a number or a
    /// text: `x in 5`.
    pub(super) fn repeated_question(
        &self,
        items: &[NodeId],
        item: NodeId,
        and: bool,
    ) -> Option<String> {
        if !matches!(
            self.tree.kind(item),
            SyntaxKind::StringLiteral | SyntaxKind::Integer | SyntaxKind::Float
        ) {
            return None;
        }
        let question = items
            .iter()
            .copied()
            .take_while(|&other| other != item)
            .filter(|&other| self.tree.kind(other) == SyntaxKind::Compare)
            .last()?;
        let comparator = self.tree.children(question).last()?;
        let compared = self.tree.children(comparator).last()?;
        let asks = self.tree.node(comparator).operator();
        if matches!(
            asks,
            Operator::In | Operator::NotIn | Operator::Is | Operator::IsNot
        ) || and && asks == Operator::Equal
        {
            return None;
        }
        let written = self.tree.text(question, self.text);
        let start = self.tree.node(question).start();
        let before = usize::try_from(self.tree.node(compared).start() - start).ok()?;
        let again = format!(
            "{}{}",
            written.get(..before)?,
            self.tree.text(item, self.text)
        );
        Some(if asks == Operator::NotEqual && !and {
            format!("write the whole question again, after `and`: `{written} and {again}`")
        } else {
            format!("write the whole question again: `{again}`")
        })
    }

    /// The note for the subscript `node` of a value of type `base` that holds no items.
    pub(super) fn no_items_hint(&self, node: NodeId, base: Type<'db>) -> Option<String> {
        self.class_hint(base, "__getitem__")
            .map(str::to_owned)
            .or_else(|| self.later_note(self.tree.child(node, Role::Value)?, base))
    }

    /// The note for a variable `node` that only ever holds `None`, its type `found`, used as the
    /// value it was to hold later.
    fn later_note(&self, node: NodeId, found: Type<'db>) -> Option<String> {
        let variable = self.tree.kind(node) == SyntaxKind::Name;
        (variable && matches!(found.kind(self.db), TypeKind::None)).then(|| {
            format!(
                "a variable filled in later is declared with what it will hold, such as \
                 `{}: list[f64] | None = None`",
                self.tree.text(node, self.text)
            )
        })
    }
}

/// The note for `name(*values)`, a call of the built-in `name` with the items of a list or a
/// tuple as its arguments; `None` for a built-in with no way of its own.
pub(super) fn starred_built_in(name: &str) -> Option<&'static str> {
    Some(match name {
        "print" => {
            "print the list itself, `print(xs)`, or its items on one line, \
             `print(\" \".join(str(x) for x in xs))`"
        }
        "zip" => {
            "to turn rows into columns, write \
             `[[row[i] for row in rows] for i in range(len(rows[0]))]`"
        }
        "min" | "max" => "give it the list or tuple itself, with no star: `max(xs)`",
        "range" | "prange" => "pass each value: `range(ends[0], ends[1])`",
        "divmod" | "pow" => "pass each value: `pow(pair[0], pair[1])`",
        _ => return None,
    })
}
