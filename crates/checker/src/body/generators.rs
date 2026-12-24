//! Generator expressions given to `sum`, `any` or `all`, and those built-ins' `bool`s (roadmap
//! 1.7.69 and 1.7.70): `sum(x * x for x in xs)`, `any(x < 0 for x in xs)`, `all(flags)`.
//!
//! These three read their values one by one and keep none, so a generator given to one is a loop
//! and never a value: nothing can name it, store it or read it twice. It is typed as the list
//! comprehension with the same clauses would be, so its loops borrow, narrow and convert as a
//! comprehension's do, and its values reach the built-in as a list's elements would. Lowering
//! builds no list. A generator anywhere else is an error.

use super::calls::Arguments;
use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Checks the start of a `sum`, the built-in `name`, with `arguments` whose first is a
    /// generator expression.
    ///
    /// Python computes the first loop's sequence before `sum`'s start and runs the loop after
    /// it. A build computes the start first, so a start that calls a function, which could show
    /// the difference or move what the generator reads, is an error.
    pub(super) fn generator_start(&mut self, name: &str, arguments: &Arguments) {
        let Some(&first) = arguments.positional.first() else {
            return;
        };
        if self.tree.kind(first) != SyntaxKind::Generator || name != "sum" {
            return;
        }
        let start = arguments.positional.get(1).copied();
        let start = start.or_else(|| arguments.keywords.first().map(|&(_, value)| value));
        if let Some(start) = start.filter(|&start| self.calls_within(start)) {
            self.lowerer.error(
                start,
                "the start of a `sum` over a generator cannot call a function",
                "a call",
                Some("compute the start on the line before, and give `sum` its name"),
            );
        }
    }

    /// Whether `node` is or holds a call.
    fn calls_within(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Call
            || (self.tree.children(node)).any(|child| self.calls_within(child))
    }

    /// The error for a generator expression given first to `function`, resolved to `resolved`, a
    /// program's own `sum`, `any`, `all` or `next`; `None` for any other call. The syntax check,
    /// which knows no definitions, lets one through by the name, and reports every other.
    pub(super) fn generator_outside_builtin(
        &mut self,
        function: NodeId,
        resolved: Option<&Definition>,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let &first = arguments.positional.first()?;
        let named = matches!(
            self.tree.text(function, self.text),
            "sum" | "any" | "all" | "next"
        );
        let builtin = matches!(resolved, None | Some(Definition::Builtin(_)));
        if !named || builtin || self.tree.kind(first) != SyntaxKind::Generator {
            return None;
        }
        self.untyped(arguments);
        Some(self.lowerer.error(
            first,
            "generator expressions are not supported",
            "",
            Some("only the built-in `sum`, `any`, `all` and `next` take one: write a list, in `[` and `]`"),
        ))
    }

    /// The type of the generator expression `node`: the list of its values, which is never built.
    /// One `next` takes gives its value away, so a value that another owns cannot leave it, as it
    /// cannot leave a list comprehension: `next((s.name for s in stars), "none")` would give one
    /// text two owners, and `s.name.copy()` is the way to write it (roadmap 1.9.2209).
    pub(super) fn generator(&mut self, node: NodeId) -> Type<'db> {
        let clauses: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let value = self.comprehension_clauses(&clauses, &mut |body| match body
            .tree
            .child(node, Role::Value)
        {
            Some(value) => {
                let ty = body.expression(value, None);
                if body.taken_generators.contains(&node) {
                    body.consume(value, ty);
                }
                ty
            }
            None => body.lowerer.unknown(),
        });
        Type::new(self.db, TypeKind::List(value))
    }

    /// The type of the call `node` of `name`, `any` or `all`, with `arguments` of `types`,
    /// positional then keyword: a `bool`, whether one of the values is `True` or every one is.
    ///
    /// The values are those of a list, a rank-1 array or a generator, and must be `bool`s. Python
    /// also takes other values and reads a nonzero number or text that is not empty as true; here
    /// that is written as the comparison it means, as an `if` asks too.
    pub(super) fn truth_of(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        types: &[Type<'db>],
    ) -> Type<'db> {
        if let Some(refused) = self.no_keywords(name, arguments) {
            return refused;
        }
        let (&[values], &[ty]) = (arguments.positional.as_slice(), types) else {
            let message = format!("`{name}` takes one sequence, found {} values", types.len());
            let hint = format!("write `{name}([first, second])`, or `first or second`");
            let hint = if name == "all" {
                hint.replace(" or second", " and second")
            } else {
                hint
            };
            return self
                .lowerer
                .error(node, &message, "wrong number of arguments", Some(&hint));
        };
        let element = match ty.kind(self.db) {
            TypeKind::List(element) | TypeKind::Array { element, rank: 1 } => Some(*element),
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => Some(*element),
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => {
                let message = format!("`{name}` of an array of rank 2 or more");
                let hint = format!("test every element with `a.{name}()`");
                return self
                    .lowerer
                    .error(values, &message, "not rank 1", Some(&hint));
            }
            _ => None,
        };
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let found = element.unwrap_or(ty);
        if element == Some(boolean) || relations::is_unknown(self.db, found) {
            return boolean;
        }
        let generator = self.tree.kind(values) == SyntaxKind::Generator;
        let message = match element {
            Some(element) if generator => {
                format!("`{name}` needs `bool`s, found `{}`", self.show(element))
            }
            Some(_) => format!("`{name}` needs `bool`s, found `{}`", self.show(ty)),
            None => format!(
                "`{name}` takes a list or an array of `bool`s, or a generator, found `{}`",
                self.show(ty)
            ),
        };
        let hint = match element.map(|element| element.kind(self.db)) {
            Some(TypeKind::Str) => format!("say what counts: `{name}(len(s) > 0 for s in xs)`"),
            Some(TypeKind::Optional(_)) => {
                format!("say what counts: `{name}(x is not None for x in xs)`")
            }
            _ => format!("say what counts: `{name}(x != 0 for x in xs)`"),
        };
        let hint = element.map(|_| hint.as_str());
        self.lowerer.error(values, &message, "not `bool`s", hint)
    }
}
