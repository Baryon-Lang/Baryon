//! `lambda` written as a call's argument, `sorted(words, key=lambda word: len(word))`
//! (language reference, "Function types", the decision 0026 amendment of 2026-12-23).
//!
//! A lambda is one expression that the call it is given to runs. It gets its parameters' types
//! and modes from the `Callable` the call wants there, reads the variables around it, and never
//! changes, moves or keeps them. It cannot be stored: only a call's argument may be one, which
//! the syntax check enforces. So the variables it reads outlive it, and nothing changes them
//! while the call runs, since each counts as one more argument the call borrows (the
//! `exclusive` module).
//!
//! Its body is checked as a function's is, by a [`Body`] of its own that starts from what is
//! known around it, a `None` check included, and writes into the same typed body. Lowering then
//! compiles it as a function that also takes the variables it reads.

use super::exclusive::Passed;
use super::{Body, relations};
use database::Definition;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Item, Mode, Signature, Type, TypeKind};

/// What a [`Body`] knows while it checks a lambda rather than a function.
#[derive(Default)]
pub(super) struct Lambda<'db> {
    /// The variables of the function around it that it reads, by their first binding: it may
    /// not change or move them.
    captured: BTreeSet<NodeId>,
    /// The errors its expression can fail with, in the order found, which its call raises.
    errors: Vec<Type<'db>>,
}

impl<'db> Body<'db> {
    /// The type of the lambda `node` where `expected` is wanted: a function's own type, with
    /// the parameters of the `Callable` wanted and what the lambda's expression gives. The
    /// unknown type after a report.
    pub(super) fn lambda(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let wanted = expected.map(|ty| ty.kind(self.db));
        if let Some(TypeKind::Callable {
            parameters,
            modes,
            returns,
        }) = wanted
            && !parameters
                .iter()
                .any(|&ty| relations::is_unknown(self.db, ty))
        {
            return self.lambda_of(node, (parameters, modes), Some(*returns));
        }
        if !self.is_argument(node) {
            // The syntax check reports a lambda anywhere else.
            return self.lowerer.unknown();
        }
        let hint = "a lambda takes its parameters' types from the call it is given to; pass it \
                    where a `Callable[...]` of known types is wanted, or define a function with \
                    `def`";
        self.lowerer.error(
            node,
            "the types of this `lambda`'s parameters are not known here",
            "nothing here says what it takes",
            Some(hint),
        )
    }

    /// The type of the lambda `node` when it is called with values of the types `parameters`,
    /// passed by `modes`, and must give `returns`; `None`, or a type not known whole, takes what
    /// the expression gives.
    pub(super) fn lambda_of(
        &mut self,
        node: NodeId,
        (parameters, modes): (&[Type<'db>], &[Mode]),
        returns: Option<Type<'db>>,
    ) -> Type<'db> {
        let Some(names) = self.lambda_parameters(node, parameters) else {
            return self.lowerer.unknown();
        };
        let Some(captured) = self.lambda_captures(node) else {
            return self.lowerer.unknown();
        };
        let Some(expression) = self.tree.child(node, Role::Body) else {
            return self.lowerer.unknown();
        };
        let returns = returns.filter(|&ty| !relations::is_unknown(self.db, ty));
        let (value, allowed) = match returns.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Fallible { value, errors }) => (Some(*value), errors.as_slice()),
            _ => (returns, [].as_slice()),
        };
        let mut inner = self.inside_lambda(&captured, value);
        for (&name, (&ty, &mode)) in names.iter().zip(parameters.iter().zip(modes)) {
            inner.locals.insert(name, ty);
            inner.modes.insert(name, mode);
            inner.state.assigned.insert(name);
        }
        let mut found = inner.expression(expression, value);
        let reported = inner.lowerer.diagnostics.len();
        if let Some(value) = value {
            inner.expect(expression, value, found, "the `lambda` must give");
        }
        if inner.lowerer.diagnostics.len() > reported {
            found = self.lowerer.unknown();
        } else {
            inner.consume(expression, found);
            if let (Some(value), false) = (value, relations::is_unknown(self.db, found)) {
                found = value;
            }
        }
        inner.separate(expression);
        let errors = self.after_lambda(inner);
        if relations::is_unknown(self.db, found) {
            return found;
        }
        // A `Callable` that may raise more than this lambda does lists its own errors.
        let errors = if errors.iter().all(|error| allowed.contains(error)) {
            allowed.to_vec()
        } else {
            errors
        };
        let returns = if errors.is_empty() {
            found
        } else {
            Type::new(
                self.db,
                TypeKind::Fallible {
                    value: found,
                    errors,
                },
            )
        };
        let captured: Vec<Type<'db>> = captured.iter().map(|read| read.ty).collect();
        let callable = TypeKind::Callable {
            parameters: parameters.to_vec(),
            modes: modes.to_vec(),
            returns,
        };
        Type::new(
            self.db,
            TypeKind::Function {
                item: Item::new(self.db, self.lowerer.package, self.lowerer.file, node),
                type_arguments: self
                    .lowerer
                    .parameters_in_scope()
                    .into_iter()
                    .chain(
                        captured
                            .iter()
                            .copied()
                            .filter(|ty| matches!(ty.kind(self.db), TypeKind::Callable { .. })),
                    )
                    .collect(),
                callable: Type::new(self.db, callable),
                captures: captured,
            },
        )
    }

    /// The `Name` node of each parameter of the lambda `node`, which is called with
    /// `parameters`, or `None` after a report: another number of them, a default, or a function
    /// among the values it is called with.
    fn lambda_parameters(&mut self, node: NodeId, parameters: &[Type<'db>]) -> Option<Vec<NodeId>> {
        let written: Vec<NodeId> = self
            .tree
            .child(node, Role::Parameters)
            .into_iter()
            .flat_map(|parameters| self.tree.children(parameters))
            .collect();
        let mut names = Vec::with_capacity(written.len());
        for &parameter in &written {
            let plain = self.tree.kind(parameter) == SyntaxKind::Parameter
                && self.tree.child(parameter, Role::Default).is_none();
            let Some(name) = self.tree.child(parameter, Role::Name).filter(|_| plain) else {
                self.lowerer.error(
                    parameter,
                    "a `lambda` takes plain parameters, without a default, `*` or `/`",
                    "not a plain parameter",
                    Some(
                        "a lambda reads the variables around it, so `lambda x: x * k` needs no \
                         `k=k`; for anything else define a function with `def`",
                    ),
                );
                return None;
            };
            names.push(name);
        }
        if names.len() != parameters.len() {
            let count =
                |count: usize| format!("{count} value{}", if count == 1 { "" } else { "s" });
            let message = format!(
                "this `lambda` takes {}, but is called with {}",
                count(names.len()),
                count(parameters.len())
            );
            let given: Vec<String> = parameters.iter().map(|&ty| self.show(ty)).collect();
            let hint = format!("it is called with `({})`", given.join(", "));
            self.lowerer
                .error(node, &message, "another number of values", Some(&hint));
            return None;
        }
        if parameters
            .iter()
            .any(|&ty| relations::holds_function(self.db, ty))
        {
            self.not_in_a_lambda(node, "is called with a function");
            return None;
        }
        Some(names)
    }

    /// The variables around the lambda `node` that it reads, as the borrowed arguments its call
    /// takes for them, in the order of [`database::Resolution::captured`]; or `None` after a
    /// report of one it cannot read, or of a place no lambda may stand in yet.
    fn lambda_captures(&mut self, node: NodeId) -> Option<Vec<Passed<'db>>> {
        if !self.in_function_body(node) {
            self.not_in_a_lambda(node, "is part of a default");
            return None;
        }
        if !self.parallel.is_empty() {
            self.not_in_a_lambda(node, "is inside a `prange` or `simd` loop");
            return None;
        }
        for (binding, read) in self.lowerer.captured(node) {
            if self.is_built_receiver(binding) {
                self.not_in_a_lambda(read, "reads the struct `__init__` is building");
                return None;
            }
        }
        let captured = self.read_by_lambda(node);
        for read in &captured {
            let function = matches!(
                read.ty.kind(self.db),
                TypeKind::Callable { .. } | TypeKind::Function { .. }
            );
            if !function && relations::holds_function(self.db, read.ty) {
                let name = self.tree.text(read.node, self.text);
                let what = format!("reads `{name}`, whose items are functions,");
                self.not_in_a_lambda(read.node, &what);
                return None;
            }
        }
        Some(captured)
    }

    /// The variables the argument `argument` of a call reads through a lambda, which the call
    /// borrows for as long as it runs; none for any other argument.
    pub(super) fn read_by_lambda(&self, argument: NodeId) -> Vec<Passed<'db>> {
        if self.tree.kind(argument) != SyntaxKind::Lambda {
            return Vec::new();
        }
        self.lowerer
            .captured(argument)
            .into_iter()
            .filter_map(|(binding, node)| {
                Some(Passed {
                    node,
                    mode: Mode::Borrow,
                    ty: *self.locals.get(&binding)?,
                })
            })
            .collect()
    }

    /// Reports each variable the lambda `key` reads that overlaps the list `xs.sort(key=...)`
    /// at `node`, of type `base`, changes: the elements move while the call runs.
    pub(super) fn sorted_apart(&mut self, node: NodeId, base: Type<'db>, key: NodeId) {
        let list = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        let read = self.read_by_lambda(key);
        if let (Some(node), false) = (list, read.is_empty()) {
            let list = Passed {
                node,
                mode: Mode::InOut,
                ty: base,
            };
            let passed: Vec<Passed<'db>> = std::iter::once(list).chain(read).collect();
            self.overlapping(&passed);
        }
    }

    /// How many values the lambda `node` takes; `None` for any other expression.
    pub(super) fn lambda_values(&self, node: NodeId) -> Option<usize> {
        (self.tree.kind(node) == SyntaxKind::Lambda).then(|| {
            self.tree
                .child(node, Role::Parameters)
                .map_or(0, |parameters| self.tree.children(parameters).count())
        })
    }

    /// The type a lambda has while an overload is chosen, before the parameter it goes to is
    /// known: some function.
    pub(super) fn unread_lambda(&mut self) -> Type<'db> {
        let returns = self.lowerer.unknown();
        Type::new(
            self.db,
            TypeKind::Callable {
                parameters: Vec::new(),
                modes: Vec::new(),
                returns,
            },
        )
    }

    /// Whether a parameter of type `parameter` takes a lambda of `values` values: a `Callable`
    /// of as many, or one whose `*Ts` may stand for the rest.
    pub(super) fn takes_lambda(&self, parameter: Type<'db>, values: usize) -> bool {
        let TypeKind::Callable { parameters, .. } = parameter.kind(self.db) else {
            return false;
        };
        let open = parameters
            .iter()
            .filter(|ty| matches!(ty.kind(self.db), TypeKind::Unpacked(_)))
            .count();
        parameters.len() == values || open > 0 && parameters.len() - open <= values
    }

    /// Whether `node`, in the function being checked, is an argument of a call. The tree has no
    /// links to parents, so this walks the function, for a message only.
    fn is_argument(&self, node: NodeId) -> bool {
        let mut pending = vec![self.function];
        while let Some(parent) = pending.pop() {
            if self.tree.children(parent).any(|child| child == node) {
                return matches!(
                    self.tree.kind(parent),
                    SyntaxKind::Arguments | SyntaxKind::Keyword
                );
            }
            pending.extend(self.tree.children(parent));
        }
        false
    }

    /// Whether `node` stands in the statements of the function being checked, rather than in
    /// the default of a parameter or of a field.
    fn in_function_body(&self, node: NodeId) -> bool {
        let inside = self.tree.span(node);
        self.tree.kind(self.function) == SyntaxKind::FunctionDefinition
            && self
                .tree
                .children_with(self.function, Role::Body)
                .any(|statement| {
                    let around = self.tree.span(statement);
                    around.start() <= inside.start() && inside.end() <= around.end()
                })
    }

    /// Reports that a lambda which `what`, at `node`, is not built.
    fn not_in_a_lambda(&mut self, node: NodeId, what: &str) {
        let message = format!("a `lambda` that {what} is not built yet");
        self.lowerer.error(
            node,
            &message,
            "not built yet",
            Some("define a function with `def` at the top level of the module instead"),
        );
    }

    /// The check of a lambda's expression, which must give `returns`: it starts from what is
    /// known here, takes over the typed body until [`after_lambda`](Self::after_lambda), and
    /// only reads the variables `captured`.
    fn inside_lambda(&mut self, captured: &[Passed<'db>], returns: Option<Type<'db>>) -> Self {
        let signature = Signature {
            type_parameters: self.signature.type_parameters.clone(),
            parameters: Vec::new(),
            returns: returns.unwrap_or_else(|| self.lowerer.unknown()),
            borrows: false,
        };
        let place = (self.lowerer.package, self.lowerer.file);
        let class = self.lowerer.class();
        let mut inner = Self::start(self.db, place, class, self.function, &signature);
        inner.typed = std::mem::take(&mut self.typed);
        inner.lowerer.diagnostics = std::mem::take(&mut self.lowerer.diagnostics);
        inner.locals = std::mem::take(&mut self.locals);
        inner.state = self.state.clone();
        inner.bound.clone_from(&self.bound);
        inner.modes.clone_from(&self.modes);
        inner.captures.clone_from(&self.captures);
        inner.mixed_errors.clone_from(&self.mixed_errors);
        inner.loop_ends.clone_from(&self.loop_ends);
        inner.with_ends.clone_from(&self.with_ends);
        inner.unsafe_blocks = self.unsafe_blocks;
        let mut lambda = Lambda::default();
        for read in captured {
            if let Some(&Definition::Local(binding)) = self.lowerer.definition(read.node) {
                inner.modes.insert(binding, Mode::Borrow);
                lambda.captured.insert(binding);
            }
        }
        inner.lambda = Some(lambda);
        inner
    }

    /// Takes back what [`inside_lambda`](Self::inside_lambda) lent to `inner`, with what it
    /// found, and returns the errors the lambda can fail with.
    fn after_lambda(&mut self, inner: Self) -> Vec<Type<'db>> {
        self.typed = inner.typed;
        self.lowerer.diagnostics = inner.lowerer.diagnostics;
        self.locals = inner.locals;
        self.conditionals.extend(inner.conditionals);
        self.kept.extend(inner.kept);
        self.not_lendable.extend(inner.not_lendable);
        inner.lambda.map(|lambda| lambda.errors).unwrap_or_default()
    }

    /// Records `errors`, which a call inside a lambda can fail with, as the lambda's own, and
    /// returns whether a lambda is being checked: the call it is given to raises them.
    pub(super) fn raised_by_lambda(&mut self, errors: &[Type<'db>]) -> bool {
        let Some(lambda) = &mut self.lambda else {
            return false;
        };
        for &error in errors {
            if !lambda.errors.contains(&error) && !relations::is_unknown(self.db, error) {
                lambda.errors.push(error);
            }
        }
        true
    }

    /// Whether a lambda's expression is being checked, whose own parameters no program can
    /// give another mode.
    pub(super) fn in_lambda(&self) -> bool {
        self.lambda.is_some()
    }

    /// Reports `node`, part of the variable `binding`, as `done` inside a lambda, `changed` or
    /// `moved`, when the variable belongs to the function around the lambda; returns whether it
    /// does.
    pub(super) fn captured_by_lambda(
        &mut self,
        (node, binding): (NodeId, NodeId),
        done: &str,
    ) -> bool {
        let captured = self
            .lambda
            .as_ref()
            .is_some_and(|lambda| lambda.captured.contains(&binding));
        if captured {
            let name = self.tree.text(binding, self.text);
            let message = format!(
                "a `lambda` only reads the variables around it, so `{name}` cannot be {done}"
            );
            let hint = if done == "moved" {
                self.copy_advice(node, "give a copy instead")
            } else {
                "do it in the function around the `lambda`, before or after the call".to_owned()
            };
            self.lowerer
                .error(node, &message, &format!("{done} here"), Some(&hint));
        }
        captured
    }
}
