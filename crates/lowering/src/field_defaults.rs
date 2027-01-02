//! Struct field defaults (decision 0097, roadmap 1.7.40): a constructor that leaves out a
//! field with a default, `Options(image="m31.fits")` for `radius: f64 = 3.0`, passes the
//! default instead.
//!
//! As for a parameter's default (decision 0027), a literal or a `Final` constant is written
//! by the constructor call itself, at the field's type. Any other default is a function of its
//! own, named by the field's `Name` node, with no parameters, that returns the default's value;
//! the call calls it after the arguments that were passed, in the order the fields are
//! declared, so each struct built gets a value of its own. The checker refuses a default that
//! can raise, since a constructor raises nothing, so the call has no error path.

use crate::builder::Builder;
use crate::constants::names_type_parameter;
use diagnostics::Diagnostic;
use mir::{Argument, Body, Callee, Operand, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Type, TypeDb, TypeKind};

/// The class and the `AnnotatedAssign` of the field whose `Name` node is `name`, when the
/// field has a default, among the classes at the top level of `tree`.
pub(crate) fn owner(tree: &SyntaxTree, name: NodeId) -> Option<(NodeId, NodeId)> {
    tree.children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::ClassDefinition)
        .find_map(|class| {
            tree.children_with(class, Role::Body)
                .filter(|&statement| tree.kind(statement) == SyntaxKind::AnnotatedAssign)
                .filter(|&statement| tree.child(statement, Role::Value).is_some())
                .find(|&statement| tree.child(statement, Role::Target) == Some(name))
                .map(|statement| (class, statement))
        })
}

/// The body of the function that computes the default of the field whose `Name` node `item`
/// names: it evaluates the default in the struct's module and returns it. `None` when `item`
/// is not a field with a default.
///
/// # Errors
///
/// What lowering cannot handle yet in the expression, and no errors when the field's
/// declaration or default has errors, which the checker already reports.
pub(crate) fn lower<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
) -> Option<Result<Body<'db>, Vec<Diagnostic>>> {
    let tree = db.parse(item.file(db)).tree();
    let (class, statement) = owner(tree, item.name(db))?;
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return Some(Err(Vec::new()));
    };
    let typed = db.body(item);
    let value = tree.child(statement, Role::Value)?;
    if !db.declaration(item).diagnostics.is_empty() || !typed.diagnostics.is_empty() {
        return Some(Err(Vec::new()));
    }
    let mut builder =
        Builder::for_default(db, item, signature.returns, typed, statement, Some(class));
    builder.default_body(value);
    Some(builder.finish().inspect(|body| {
        debug_assert_eq!(
            body.validate(db),
            [],
            "lowering built an invalid field default"
        );
    }))
}

impl<'db> Builder<'db> {
    /// The call `node` of the struct `item`'s constructor, its result written into `place`:
    /// `given` holds the argument passed for each field, in field order, or `None` for a
    /// field left out, which takes its default (decision 0097).
    pub(crate) fn constructor_call(
        &mut self,
        place: Place,
        item: Item<'db>,
        given: &[Option<NodeId>],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let fields = self.field_types(item, ty);
        // Each field's value is computed in source order, as Python computes keyword
        // arguments, and converted to its field's type only once all are computed, so
        // a later value that fails leaves an earlier one unmoved (roadmap 1.9.403).
        let mut order: Vec<(usize, NodeId)> = given
            .iter()
            .enumerate()
            .filter_map(|(position, argument)| Some((position, (*argument)?)))
            .collect();
        order.sort_by_key(|&(_, argument)| self.tree.span(argument).start());
        let mut computed: Vec<Argument<'db>> = vec![Argument::Borrow(place.clone()); given.len()];
        let mut owned = Vec::new();
        for (position, argument) in order {
            // A field of a generic type takes its value's own type, except where the
            // value is wrapped, as a `T` stored in a `T | None` field is: the wrapped
            // value must have the field's layout once `T` is fixed (roadmap 1.9.865).
            let given = self.ty(argument);
            let to = match fields.get(position) {
                Some(&field) if !self.is_generic(field) || self.converts(given, field) => field,
                _ => given,
            };
            computed[position] = self.owned_argument(position, argument, to, &mut owned);
        }
        self.convert_owned(&mut computed, &owned);
        // A field left out takes its default, computed after the arguments that were
        // passed, in the order the fields are declared (decisions 0027 and 0097).
        for (position, argument) in given.iter().enumerate() {
            if argument.is_some() {
                continue;
            }
            let Some(&field) = fields.get(position) else {
                return;
            };
            let Some(operand) = self.field_default(item, (position, field), node) else {
                return;
            };
            computed[position] = Argument::Owned(operand);
        }
        let operands = computed
            .into_iter()
            .filter_map(|argument| match argument {
                Argument::Owned(operand) => Some(operand),
                _ => None,
            })
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, operands), node);
    }

    /// The value a constructor of the struct `class`, of type `ty` at this call, passes for its
    /// field at `position`, which the call `node` leaves out: the default's constant, or the
    /// value its own function computes, in a temporary that moves into the struct. `None`
    /// after reporting what lowering cannot build yet: a computed default that depends on a
    /// type parameter of the struct, other than a number at one, `T(2)`, as for a generic
    /// function's parameter.
    pub(crate) fn field_default(
        &mut self,
        class: Item<'db>,
        (position, ty): (usize, Type<'db>),
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let (db, file) = (self.db, class.file(self.db));
        let tree = db.parse(file).tree();
        let definition = tree
            .children_with(tree.root(), Role::Body)
            .find(|&statement| tree.child(statement, Role::Name) == Some(class.name(db)))?;
        let statement = tree
            .children_with(definition, Role::Body)
            .filter(|&statement| tree.kind(statement) == SyntaxKind::AnnotatedAssign)
            .nth(position)?;
        let (target, value) = (
            tree.child(statement, Role::Target)?,
            tree.child(statement, Role::Value)?,
        );
        let item = Item::new(db, class.package(db), file, target);
        let Declaration::Function(signature) = &db.declaration(item).declaration else {
            return None;
        };
        let declared = signature.returns;
        let mut callee = Builder::new(
            db,
            item,
            signature,
            db.body(item),
            statement,
            Some(definition),
        );
        let constant = if callee.unit_step(value).is_some() {
            None
        } else if self.is_generic(declared) {
            callee.generic_constant(value, declared, ty)
        } else if callee.is_literal(value) {
            Some(callee.literal(value))
        } else {
            callee.named_constant(value)
        };
        if let (Some(constant), Ok(_)) = (constant, callee.finish()) {
            // The constant has its literal's type, which can be narrower than the field's:
            // `None` or `5` for an `int | None`.
            let from = constant.ty;
            if from == ty {
                return Some(Operand::Constant(constant));
            }
            let temporary = self.temporary(ty, node);
            let converted = self.coerce(Operand::Constant(constant), from, ty);
            self.assign(Place::from(temporary), converted, node);
            return Some(self.take(Place::from(temporary), ty));
        }
        let text = file.source(db).text();
        let generic = self.is_generic(declared)
            || names_type_parameter(tree, text, [None, Some(definition)], value);
        let type_arguments = match self.ty(node).kind(db) {
            TypeKind::Struct(built) if generic => built.arguments.clone(),
            _ => Vec::new(),
        };
        let temporary = self.temporary(ty, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Function {
                    item,
                    type_arguments,
                },
                arguments: Vec::new(),
                destination: Place::from(temporary),
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
        self.drop_later(temporary);
        Some(Operand::Move(Place::from(temporary)))
    }
}
