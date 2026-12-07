//! Parallel loops (language reference, "Parallel and vector loops", "What a `prange` body may
//! do"). The iterations of `for i in prange(n):` may run in any order on any number of
//! threads, so the checker proves that the result cannot depend on that:
//!
//! - A variable assigned before the loop is *shared*; one first assigned inside it is private
//!   to each iteration, and free to use.
//! - An element of a shared array is written only where every access to that array, read or
//!   write, indexes one fixed dimension with exactly the loop variable.
//! - A shared scalar is written only as a *reduction*: `x += e` and `x -= e`, `x *= e`,
//!   `x = min(x, e)` or `x = max(x, e)`, one kind per variable, and read nowhere else in the
//!   body.
//! - Passing a shared place as `InOut`, or appending to a shared list, counts as writing it.
//! - The body never leaves the loop early: no `return` or `break`, and every error a call or
//!   `raise` in it can fail with is caught by a `try` inside it (the `errors` module).
//! - The body holds no other `prange`.
//!
//! A `simd` loop, `for i in simd(range(n)):`, runs several iterations at once on one core, so
//! its body follows the same rules (decision 0011; the check of LLVM's own verdict comes with
//! roadmap 3.7). It may sit inside a `prange` body, where both loops' rules apply, but holds no
//! `prange` and no other `simd`.
//!
//! Arrays named in `accumulate=` follow their own rule, in the `accumulate` module.
//!
//! Each use of a shared variable is found by walking the body from the top, so a place such
//! as `atoms.forces[i]` is seen whole, and its writes are those the `exclusive` module's
//! `change` recorded while the body was checked.

use super::Body;
use database::Definition;
use diagnostics::Diagnostic;
use std::collections::BTreeSet;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Primitive, TypeKind};

/// A `prange` or `simd` loop whose body is being checked.
pub(super) struct Parallel {
    /// Which of the two it is.
    pub(super) kind: Kind,
    /// The `prange(...)` or `simd(...)` call.
    pub(super) call: NodeId,
    /// The loop variable, by its binding.
    pub(super) variable: Option<NodeId>,
    /// The loop's target, the name that binds the loop variable: the one binding of it the
    /// body's checks allow.
    target: Option<NodeId>,
    /// The variables assigned before the loop, which every iteration shares.
    shared: BTreeSet<NodeId>,
    /// The places the body changes, by node, recorded as the body is checked.
    pub(super) writes: BTreeSet<NodeId>,
    /// The arrays listed in `accumulate=` (the `accumulate` module).
    pub(super) accumulate: Vec<NodeId>,
    /// How many `try` frames were open when the loop started: only those opened inside it
    /// handle its errors (the `errors` module).
    pub(super) handled: usize,
}

/// The two kinds of loop whose iterations may run together.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// `prange`: iterations on several threads.
    Parallel,
    /// `simd`: several iterations at once on one core.
    Vector,
}

impl Kind {
    /// The loop's name in a message: "parallel loop" or "vector loop".
    pub(super) fn noun(self) -> &'static str {
        match self {
            Kind::Parallel => "parallel loop",
            Kind::Vector => "vector loop",
        }
    }

    /// The label at the loop's call in a message.
    pub(super) fn together(self) -> &'static str {
        match self {
            Kind::Parallel => "iterations run in parallel",
            Kind::Vector => "iterations run several at a time",
        }
    }
}

/// A place's steps after its variable: a field's name, or `None` for any `[...]`.
pub(super) type Path = Vec<Option<String>>;

/// One use of a shared variable in a parallel loop's body.
pub(super) struct Access {
    /// The place, such as `forces[j]`.
    pub(super) node: NodeId,
    /// Its variable.
    pub(super) binding: NodeId,
    /// Its steps.
    pub(super) path: Path,
    /// What the use does.
    pub(super) usage: Usage,
}

/// What one use of a shared place does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Usage {
    /// Reads it.
    Read,
    /// Writes it as a reduction of this kind.
    Reduce(Reduction),
    /// Writes it any other way.
    Write,
}

/// The kinds of reduction a shared scalar may take part in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reduction {
    /// `x += e` and `x -= e`.
    Sum,
    /// `x *= e`.
    Product,
    /// `x = min(x, e)`.
    Min,
    /// `x = max(x, e)`.
    Max,
}

impl Body<'_> {
    /// Whether `iterator` is a call to `prange`.
    pub(super) fn is_prange(&self, iterator: NodeId) -> bool {
        self.calls_builtin(iterator, "prange")
    }

    /// The kind of loop `iterator` makes, when it is a call to `prange` or `simd`.
    pub(super) fn loop_kind(&self, iterator: NodeId) -> Option<Kind> {
        if self.is_prange(iterator) {
            Some(Kind::Parallel)
        } else if self.calls_builtin(iterator, "simd") {
            Some(Kind::Vector)
        } else {
            None
        }
    }

    /// Whether `node` is a call to the built-in function `name`.
    pub(super) fn calls_builtin(&self, node: NodeId, name: &str) -> bool {
        self.tree.kind(node) == SyntaxKind::Call
            && self
                .tree
                .child(node, Role::Function)
                .is_some_and(|function| {
                    matches!(
                        self.lowerer.definition(function),
                        Some(Definition::Builtin(builtin)) if *builtin == name
                    )
                })
    }

    /// Starts checking the `kind` loop `statement` over `call`, before its body: returns
    /// whether it did, or reports it nested where it may not be. A `simd` loop may sit inside a
    /// `prange` loop; every other nesting is an error.
    pub(super) fn enter_parallel(&mut self, statement: NodeId, call: NodeId, kind: Kind) -> bool {
        let outer = self
            .parallel
            .iter()
            .rev()
            .find(|outer| kind == Kind::Parallel || outer.kind == Kind::Vector);
        if let Some(outer) = outer {
            let (message, note) = match (kind, outer.kind) {
                (Kind::Parallel, Kind::Parallel) => (
                    "a parallel loop cannot run inside another",
                    "use `range` for the inner loop: nested parallel loops would oversubscribe the cores",
                ),
                (Kind::Parallel, Kind::Vector) => (
                    "a parallel loop cannot run inside a vector loop",
                    "swap them: put the `prange` loop outside and the `simd` loop inside",
                ),
                (Kind::Vector, _) => (
                    "a vector loop cannot run inside another",
                    "use `range` for one of them: only one loop is vectorized",
                ),
            };
            let diagnostic = Diagnostic::error(message)
                .with_primary(
                    self.tree.span(call),
                    format!("inside a {}", outer.kind.noun()),
                )
                .with_secondary(
                    self.tree.span(outer.call),
                    format!("the outer {}", outer.kind.noun()),
                )
                .with_note(note);
            self.lowerer.diagnostics.push(diagnostic);
            self.accumulate.clear();
            return false;
        }
        let variable = self.tree.child(statement, Role::Target).and_then(|target| {
            match self.lowerer.definition(target) {
                Some(&Definition::Local(binding)) => Some(binding),
                _ => None,
            }
        });
        let mut shared = self.state.assigned.clone();
        if let Some(variable) = variable {
            shared.remove(&variable);
        }
        self.parallel.push(Parallel {
            kind,
            call,
            variable,
            target: self.tree.child(statement, Role::Target),
            shared,
            writes: BTreeSet::new(),
            accumulate: std::mem::take(&mut self.accumulate),
            handled: self.handled.len(),
        });
        true
    }

    /// Reports `node`, a name being bound or changed, when it is the variable of an enclosing
    /// `prange` or `simd` loop, other than at the loop's own target: `i = 0`, an inner
    /// `for i in ...`, unpacking, a `match` capture or `as` would let one iteration write at
    /// another's index, which the rule for elements trusts the loop variable never to do
    /// (roadmap 1.9.104). Returns whether it did.
    pub(super) fn loop_variable_changed(&mut self, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Name {
            return false;
        }
        let Some(&Definition::Local(binding)) = self.lowerer.definition(node) else {
            return false;
        };
        let Some(parallel) = self
            .parallel
            .iter()
            .find(|parallel| parallel.variable == Some(binding) && parallel.target != Some(node))
        else {
            return false;
        };
        let name = self.tree.text(node, self.text);
        let noun = parallel.kind.noun();
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is this {noun}'s variable and cannot be assigned in its body"
        ))
        .with_primary(self.tree.span(node), "assigned here")
        .with_secondary(self.tree.span(parallel.call), parallel.kind.together())
        .with_note(format!(
            "each iteration writes only at its own `{name}`; use another name for this value"
        ));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Finishes checking the `prange` or `simd` loop `statement`, after its body.
    pub(super) fn leave_parallel(&mut self, statement: NodeId) {
        let Some(parallel) = self.parallel.pop() else {
            return;
        };
        self.early_exits(statement, &parallel, false);
        let mut accesses = Vec::new();
        for child in self.tree.children_with(statement, Role::Body) {
            self.collect(child, &parallel, &mut accesses);
        }
        let accesses = self.accumulated(&parallel, accesses);
        let elements = self.elements(&parallel, &accesses);
        self.reductions(&parallel, &accesses, &elements);
    }

    /// Reports `sys.exit`, the call `node`, when it stands in the body of a `prange` or `simd`
    /// loop: it would end the program while other iterations run and write their files, which
    /// it writes out (roadmap 1.13.17). An exit reached through a call panics instead, in the
    /// runtime.
    pub(super) fn exit_in_loop(&mut self, node: NodeId) {
        let Some(parallel) = self.parallel.last() else {
            return;
        };
        let message = format!("a {} cannot end early", parallel.kind.noun());
        let diagnostic = Diagnostic::error(message)
            .with_primary(self.tree.span(node), "ends the program from inside the loop")
            .with_secondary(self.tree.span(parallel.call), parallel.kind.together())
            .with_note(
                "every iteration runs; count failures with `failed += 1` and call `sys.exit` after the loop",
            );
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// Reports each `return` and `break` inside `node` that would leave the loop. `nested`
    /// says a loop inside the parallel one holds `node`. An error that would leave it, from
    /// `raise` or a call, is the `errors` module's to report, as it knows which `try` catches
    /// what.
    fn early_exits(&mut self, node: NodeId, parallel: &Parallel, nested: bool) {
        let children: Vec<NodeId> = self.tree.children(node).collect();
        for child in children {
            let kind = self.tree.kind(child);
            if kind.is_expression() {
                continue;
            }
            let label = match kind {
                SyntaxKind::Return => Some("returns from inside the loop"),
                SyntaxKind::Break if !nested => Some("leaves the loop"),
                _ => None,
            };
            if let Some(label) = label {
                let message = format!("a {} cannot end early", parallel.kind.noun());
                let diagnostic = Diagnostic::error(message)
                    .with_primary(self.tree.span(child), label)
                    .with_secondary(self.tree.span(parallel.call), parallel.kind.together())
                    .with_note(
                        "every iteration runs; skip the rest of one with `continue`, or use `range` for a loop that stops early",
                    );
                self.lowerer.diagnostics.push(diagnostic);
            }
            let nested = nested || matches!(kind, SyntaxKind::For | SyntaxKind::While);
            self.early_exits(child, parallel, nested);
        }
    }

    /// Records into `out` each use, inside `node`, of a variable `parallel` shares.
    fn collect(&self, node: NodeId, parallel: &Parallel, out: &mut Vec<Access>) {
        match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript => {
                let usage = if parallel.writes.contains(&node) {
                    Usage::Write
                } else {
                    Usage::Read
                };
                self.record(node, usage, parallel, out);
                self.collect_indices(node, parallel, out);
            }
            SyntaxKind::AugmentedAssign => {
                let target = self.tree.child(node, Role::Target);
                let reducible = target.is_some_and(|target| self.reducible(target));
                let usage = match self.tree.node(node).operator() {
                    Operator::Add | Operator::Subtract if reducible => {
                        Usage::Reduce(Reduction::Sum)
                    }
                    Operator::Multiply if reducible => Usage::Reduce(Reduction::Product),
                    _ => Usage::Write,
                };
                if let Some(target) = target {
                    self.record(target, usage, parallel, out);
                    self.collect_indices(target, parallel, out);
                }
                if let Some(value) = self.tree.child(node, Role::Value) {
                    self.collect(value, parallel, out);
                }
            }
            SyntaxKind::Call => {
                for child in self.tree.children(node).collect::<Vec<_>>() {
                    if self.tree.node(child).role() != Role::Function {
                        self.collect(child, parallel, out);
                    } else if self.tree.kind(child) == SyntaxKind::Attribute
                        && let Some(receiver) = self.tree.child(child, Role::Value)
                    {
                        // `values.append(x)`: the place is the receiver, `values`.
                        self.collect(receiver, parallel, out);
                    }
                }
            }
            kind => {
                if kind == SyntaxKind::Assign
                    && let Some((target, reduction, rest)) = self.min_max(node)
                    && self.reducible(target)
                {
                    // `x = min(x, e)`: the `x` inside the call is the reduction's own read.
                    self.record(target, Usage::Reduce(reduction), parallel, out);
                    self.collect_indices(target, parallel, out);
                    for argument in rest {
                        self.collect(argument, parallel, out);
                    }
                    return;
                }
                for child in self.tree.children(node).collect::<Vec<_>>() {
                    self.collect(child, parallel, out);
                }
            }
        }
    }

    /// Whether `target` may be the target of a reduction: a variable of a number type or of a
    /// type parameter (which a number bound makes a number in every instance), which
    /// lowering gives each thread a private copy of, or an element, `f[i]`, which the rules
    /// for elements and `accumulate=` check. Anything else, a `str`, a whole array or a field,
    /// would be written by every thread at once (roadmap 1.9.102).
    fn reducible(&self, target: NodeId) -> bool {
        match self.tree.kind(target) {
            SyntaxKind::Name => match self.lowerer.definition(target) {
                Some(Definition::Local(binding)) => self.locals.get(binding).is_some_and(|ty| {
                    matches!(
                        ty.kind(self.db),
                        TypeKind::Primitive(
                            Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_)
                        ) | TypeKind::Parameter { .. }
                    )
                }),
                _ => false,
            },
            SyntaxKind::Subscript => true,
            _ => false,
        }
    }

    /// The parts of `x = min(x, e)` or `x = max(x, e)`: the target, the reduction, and the
    /// arguments after the first. `None` for any other assignment.
    fn min_max(&self, assign: NodeId) -> Option<(NodeId, Reduction, Vec<NodeId>)> {
        let targets: Vec<NodeId> = self.tree.children_with(assign, Role::Target).collect();
        let ([target], Some(value)) = (targets.as_slice(), self.tree.child(assign, Role::Value))
        else {
            return None;
        };
        if self.tree.kind(value) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(value, Role::Function)?;
        let reduction = match self.lowerer.definition(function) {
            Some(Definition::Builtin("min")) => Reduction::Min,
            Some(Definition::Builtin("max")) => Reduction::Max,
            _ => return None,
        };
        let arguments = self.arguments(value);
        let (&first, rest) = arguments.positional.split_first()?;
        if self.tree.text(first, self.text) != self.tree.text(*target, self.text) {
            return None;
        }
        let mut rest = rest.to_vec();
        rest.extend(arguments.keywords.iter().map(|&(_, value)| value));
        Some((*target, reduction, rest))
    }

    /// Collects the uses inside the indices of the place `node`, and inside whatever it
    /// starts at when that is not a variable, such as the call in `f(x).y`.
    fn collect_indices(&self, node: NodeId, parallel: &Parallel, out: &mut Vec<Access>) {
        let mut current = node;
        loop {
            match self.tree.kind(current) {
                SyntaxKind::Subscript => {
                    if let Some(index) = self.tree.child(current, Role::Index) {
                        self.collect(index, parallel, out);
                    }
                }
                SyntaxKind::Attribute => {}
                SyntaxKind::Name => return,
                _ => {
                    self.collect(current, parallel, out);
                    return;
                }
            }
            match self.tree.child(current, Role::Value) {
                Some(value) => current = value,
                None => return,
            }
        }
    }

    /// Adds the place `node` to `out` when it starts at a shared variable. A write through a
    /// view or a key, which the place's path records as a use of the value whole, is a plain
    /// write, so the rules for shared values report it.
    fn record(&self, node: NodeId, usage: Usage, parallel: &Parallel, out: &mut Vec<Access>) {
        if let Some((binding, path, whole)) = self.place_path(node)
            && parallel.shared.contains(&binding)
        {
            let usage = if whole && usage != Usage::Read {
                Usage::Write
            } else {
                usage
            };
            out.push(Access {
                node,
                binding,
                path,
                usage,
            });
        }
    }

    /// The variable the place `node` starts at, and its steps.
    pub(super) fn path(&self, node: NodeId) -> Option<(NodeId, Path)> {
        self.place_path(node)
            .map(|(binding, path, _)| (binding, path))
    }

    /// The variable the place `node` starts at, its steps, and whether the place is used
    /// whole because it goes through a step the loop-variable rule cannot see through: a
    /// view, `a.T` or `a.reshape(...)`, which reorders the array's elements, or `[...]` on
    /// anything but an array or a list, such as a `dict`, where `d[k] = v` may insert and
    /// change the whole table. Such a step ends the path at the value it applies to, so the
    /// access counts as one to that value whole (roadmap 1.9.100 and 1.9.101).
    pub(super) fn place_path(&self, node: NodeId) -> Option<(NodeId, Path, bool)> {
        let mut path = Vec::new();
        let mut whole = false;
        let mut current = node;
        loop {
            if self.is_array_view(current) {
                path.clear();
                whole = true;
                let attribute = match self.tree.kind(current) {
                    SyntaxKind::Call => self.tree.child(current, Role::Function)?,
                    _ => current,
                };
                current = self.tree.child(attribute, Role::Value)?;
                continue;
            }
            match self.tree.kind(current) {
                SyntaxKind::Name => break,
                SyntaxKind::Attribute => {
                    let field = self.tree.child(current, Role::Attribute)?;
                    path.push(Some(self.tree.text(field, self.text).to_owned()));
                }
                SyntaxKind::Subscript if self.indexes_elements(current) => path.push(None),
                SyntaxKind::Subscript => {
                    path.clear();
                    whole = true;
                }
                _ => return None,
            }
            current = self.tree.child(current, Role::Value)?;
        }
        path.reverse();
        match self.lowerer.definition(current) {
            Some(&Definition::Local(binding)) => Some((binding, path, whole)),
            _ => None,
        }
    }

    /// Whether the subscript `node` names elements of an array or a list, whose places the
    /// loop-variable rule can tell apart, rather than a key of a `dict` or anything else.
    fn indexes_elements(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Value)
            .and_then(|value| self.typed.expression(value))
            .is_some_and(|ty| {
                matches!(
                    ty.kind(self.db),
                    TypeKind::Array { .. } | TypeKind::Fixed { .. } | TypeKind::List(_)
                )
            })
    }
}

/// Whether the paths `first` and `second` overlap: one is a prefix of the other, where any
/// `[...]` matches any other.
pub(super) fn overlap(first: &Path, second: &Path) -> bool {
    first.iter().zip(second).all(|(a, b)| a == b)
}
