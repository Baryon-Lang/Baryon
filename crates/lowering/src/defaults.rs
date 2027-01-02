//! Defaults that are not a literal or a `Final` constant, such as `Array.zeros(3)` or a call:
//! each is evaluated at every call that leaves its argument out (decision 0027, roadmap 1.9.13).
//!
//! Each such default is lowered as a function of its own, with no parameters, that returns the
//! default's value. It is named by the parameter's name, so its item stands next to
//! the callee's, in the callee's module: the default's names resolve there, never in the
//! caller's module. A call that leaves the argument out calls it after the arguments that were
//! passed, in the order the parameters are declared, and passes the result as the argument. It
//! raises what the callee declares, so an error the default raises reaches the caller as one
//! the call raised.

use crate::builder::Builder;
use crate::constants::DefaultArgument;
use diagnostics::Diagnostic;
use mir::{Argument, Body, Callee, LocalKind, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Mode, Type, TypeDb, TypeKind};

/// The body of the function that computes the default of the parameter whose name `item` is:
/// it evaluates the default expression in the callee's module and returns it.
///
/// # Errors
///
/// What lowering cannot handle yet in the expression, and no errors when `item` names no
/// defaulted parameter of a function, which the checker already reports.
pub(crate) fn lower<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let tree = db.parse(item.file(db)).tree();
    let (function, class, parameter, position) = owner(tree, item.name(db)).ok_or_else(Vec::new)?;
    let name = tree.child(function, Role::Name).ok_or_else(Vec::new)?;
    let callee = Item::new(db, item.package(db), item.file(db), name);
    let Declaration::Function(signature) = &db.declaration(callee).declaration else {
        return Err(Vec::new());
    };
    let typed = db.body(callee);
    if crate::has_errors(&db.declaration(callee).diagnostics)
        || crate::has_errors(&typed.diagnostics)
    {
        return Err(Vec::new());
    }
    // `__init__`'s signature leaves out `self`, which `position` counts.
    let text = item.file(db).source(db).text();
    let skipped = usize::from(crate::initializers::is_initializer(
        db,
        tree,
        text,
        (function, class),
        signature,
    ));
    let (Some(declared), Some(default)) = (
        position
            .checked_sub(skipped)
            .and_then(|position| signature.parameters.get(position)),
        tree.child(parameter, Role::Default),
    ) else {
        return Err(Vec::new());
    };
    let mut builder = Builder::for_default(db, callee, declared.ty, typed, function, class);
    builder.default_body(default);
    let body = builder.finish()?;
    debug_assert_eq!(body.validate(db), [], "lowering built an invalid default");
    Ok(body)
}

/// The named parameters of the function `function` declares, in order: the `Parameter` nodes
/// that have a name, which leaves out the `*` and `/` markers.
pub(crate) fn parameters(tree: &SyntaxTree, function: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    tree.child(function, Role::Parameters)
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
        .filter(|&parameter| tree.child(parameter, Role::Name).is_some())
}

/// The function that declares the parameter whose `Name` node is `name`, among the top-level
/// statements of `tree` and the bodies of its classes: its `FunctionDefinition`, its class for a
/// method, the `Parameter` node, and its position among the named parameters.
fn owner(tree: &SyntaxTree, name: NodeId) -> Option<(NodeId, Option<NodeId>, NodeId, usize)> {
    let position = |function: NodeId| {
        (tree.kind(function) == SyntaxKind::FunctionDefinition)
            .then(|| {
                parameters(tree, function)
                    .enumerate()
                    .find(|&(_, parameter)| tree.child(parameter, Role::Name) == Some(name))
                    .map(|(position, parameter)| (parameter, position))
            })
            .flatten()
    };
    tree.children_with(tree.root(), Role::Body)
        .find_map(|statement| {
            if let Some((parameter, found)) = position(statement) {
                return Some((statement, None, parameter, found));
            }
            (tree.kind(statement) == SyntaxKind::ClassDefinition).then(|| {
                tree.children_with(statement, Role::Body)
                    .find_map(|method| {
                        let (parameter, found) = position(method)?;
                        Some((method, Some(statement), parameter, found))
                    })
            })?
        })
}

impl<'db> Builder<'db> {
    /// Evaluates `default` into the return value and returns, dropping the temporaries it
    /// made. The variables of its comprehensions, `[i * 10 for i in range(3)]`, get locals here:
    /// [`for_default`](Self::for_default) leaves out those of the function around it.
    pub(crate) fn default_body(&mut self, default: NodeId) {
        let span = self.tree.span(default);
        for (key, &ty) in &self.typed.locals {
            let binding = self.tree.span(key.0);
            if binding.start() >= span.start() && binding.end() <= span.end() {
                let name = self.text_of(key.0).to_owned();
                let ty = crate::frames::erase(self.db, ty);
                let local = self
                    .body
                    .push_local(ty, LocalKind::Variable { name }, binding);
                self.variables.insert(key.0, local);
            }
        }
        self.enter();
        self.return_value(default);
        self.leave(default);
        // A lambda's `Owned` parameters, and what a comprehension names, end here.
        self.drop_all(default);
        self.terminate(TerminatorKind::Return, default);
    }

    /// The argument the call `node` passes for parameter `position` of `item`, of type `ty` and
    /// mode `mode`, which the call leaves out: the default's constant, or the value its own
    /// function computes, in a temporary dropped when the statement ends. `None` after
    /// reporting what lowering cannot build yet.
    pub(crate) fn default_argument(
        &mut self,
        (item, type_arguments): (Item<'db>, &[Type<'db>]),
        position: usize,
        (mode, ty): (Mode, Type<'db>),
        node: NodeId,
    ) -> Option<Argument<'db>> {
        if mode == Mode::InOut {
            // The callee's changes to a default would go nowhere the caller can see.
            self.unsupported(node, "leaving out an `InOut` argument");
            return None;
        }
        if self.is_variadic_tuple(item, position) {
            // `args: tuple[*Ts] = ()` (the decision 0026 amendment): leaving `args` out makes
            // `Ts` empty, so the argument is the empty tuple.
            let temporary = self.temporary(ty, node);
            self.assign(
                Place::from(temporary),
                Rvalue::Aggregate(ty, Vec::new()),
                node,
            );
            return Some(if mode == Mode::Owned {
                Argument::Owned(self.take(Place::from(temporary), ty))
            } else {
                Argument::Borrow(Place::from(temporary))
            });
        }
        let (value, generic) = match self.default_value(item, (position, ty))? {
            DefaultArgument::Constant(constant) => {
                // The constant has its literal's type, which can be narrower than the
                // parameter's: `None` or `5` for an `int | None`.
                let from = constant.ty;
                if mode == Mode::Owned && from == ty {
                    return Some(Argument::Owned(Operand::Constant(constant)));
                }
                let temporary = self.temporary(ty, node);
                let value = self.coerce(Operand::Constant(constant), from, ty);
                self.assign(Place::from(temporary), value, node);
                return Some(if mode == Mode::Owned {
                    Argument::Owned(self.take(Place::from(temporary), ty))
                } else {
                    Argument::Borrow(Place::from(temporary))
                });
            }
            DefaultArgument::Computed(function, generic) => (function, generic),
        };
        // A default's function raises what its callee declares, in the same order, so an
        // error it raises is handled as one the call raised.
        let errors: &[Type<'db>] = match &self.db.declaration(item).declaration {
            Declaration::Function(signature) => match signature.returns.kind(self.db) {
                TypeKind::Fallible { errors, .. } => errors,
                _ => &[],
            },
            _ => &[],
        };
        let temporary = self.temporary(ty, node);
        let edge = self.error_edge(errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Function {
                    item: value,
                    type_arguments: if generic {
                        type_arguments.to_vec()
                    } else {
                        Vec::new()
                    },
                },
                arguments: Vec::new(),
                destination: Place::from(temporary),
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, errors, node);
        }
        self.start(next);
        self.drop_later(temporary);
        Some(if mode == Mode::Owned {
            Argument::Owned(Operand::Move(Place::from(temporary)))
        } else {
            Argument::Borrow(Place::from(temporary))
        })
    }

    /// Whether parameter `position` of `item` is `tuple[*Ts]`, the one generic parameter that
    /// may have a default, `()` (the decision 0026 amendment).
    fn is_variadic_tuple(&self, item: Item<'db>, position: usize) -> bool {
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return false;
        };
        signature
            .parameters
            .get(position)
            .is_some_and(|parameter| crate::spread::is_pack_tuple(self.db, parameter.ty))
    }
}
