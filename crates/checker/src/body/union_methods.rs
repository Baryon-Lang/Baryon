//! Methods called on a union (decision 0032): `boundary.flux()` compiles when every member of
//! the union defines `flux` with the same parameters, modes, defaults and return type, and it
//! runs the method of the member the union holds.
//!
//! The call is recorded as calling the first member's method; lowering switches on the member
//! the union holds and calls each member's own method of that name. A union has no methods of
//! its own, so a member without the method, or one whose method differs, is an error that names
//! that member:
//!
//! ```text
//! error: `flux` differs between `Dirichlet` and `Neumann`
//! ```
//!
//! `Array.zeros` and `Array.ones` of a union are errors here too: a union has no zero or one,
//! so the array must be built from members the program names.

use super::calls::Arguments;
use super::exclusive::Passed;
use super::{Body, relations};
use crate::embed::{self, Lookup, Own};
use database::File;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, Item, Mode, Signature, Type, TypeDb, TypeKind};

impl<'db> Body<'db> {
    /// The call `node`, `value.name(arguments)` with `function` the `value.name` part, where
    /// `value` has the union type `base`.
    pub(super) fn union_method(
        &mut self,
        node: NodeId,
        function: NodeId,
        value: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let (TypeKind::Union(members), Some(attribute)) = (
            base.kind(self.db),
            self.tree.child(function, Role::Attribute),
        ) else {
            return self.untyped(arguments);
        };
        let name = self.tree.text(attribute, self.text);
        let receiver = Passed {
            node: value,
            mode: Mode::Borrow,
            ty: base,
        };
        let mut found: Vec<(Type<'db>, Item<'db>, Signature<'db>)> = Vec::new();
        for &member in members {
            let Some((item, signature)) = self.own_method(member, name) else {
                self.untyped(arguments);
                let message = format!(
                    "`{}`, a member of `{}`, has no method `{name}`",
                    self.show(member),
                    self.show(base)
                );
                return self.lowerer.error(
                    function,
                    &message,
                    "not defined on every member",
                    Some("a method called on a union must be defined by every member (decision 0032); match on the union to call it on some members"),
                );
            };
            // A property is read, never called, on a union as on each member (roadmap
            // 1.9.896): called, it ran as a method.
            if crate::properties::is_property(self.db, item) {
                return self.property_called(node, name, arguments);
            }
            if let Some(error) = self.owned_from_field(function, member, name, &signature) {
                self.untyped(arguments);
                return error;
            }
            // Each member's method takes the member as its first parameter (roadmap 1.9.1036).
            if let TypeKind::Struct(nominal) = member.kind(self.db)
                && let Some(error) =
                    self.wrong_value_receiver(function, name, &signature, (member, nominal))
            {
                self.untyped(arguments);
                return error;
            }
            if let Some((first, first_item, shared)) = found.first()
                && (!same_shape(shared, &signature)
                    || defaults(self.db, *first_item) != defaults(self.db, item))
            {
                self.untyped(arguments);
                let message = format!(
                    "`{name}` differs between `{}` and `{}`",
                    self.show(*first),
                    self.show(member)
                );
                return self.lowerer.error(
                    function,
                    &message,
                    "not the same method on every member",
                    Some("a method called on a union must have the same parameters, modes, defaults and return type in every member (decision 0032)"),
                );
            }
            found.push((member, item, signature));
        }
        let Some((_, item, mut signature)) = found.into_iter().next() else {
            return self.untyped(arguments);
        };
        let receiver = match signature.parameters.first_mut() {
            Some(parameter) => {
                parameter.ty = base;
                Some(Passed {
                    mode: parameter.mode,
                    ..receiver
                })
            }
            None => None,
        };
        self.check_call(
            node,
            name,
            &signature,
            receiver,
            Callee::Method(item),
            arguments,
        )
    }

    /// Reports the method `name`, found in an embedded field of `member`, that takes its struct as
    /// `Owned`, as a call on the struct itself does: it would move the field out of it.
    fn owned_from_field(
        &mut self,
        function: NodeId,
        member: Type<'db>,
        name: &str,
        signature: &Signature<'db>,
    ) -> Option<Type<'db>> {
        let TypeKind::Struct(nominal) = member.kind(self.db) else {
            return None;
        };
        let Lookup::Found { path, .. } =
            embed::lookup(self.db, self.lowerer.package, nominal, name)
        else {
            return None;
        };
        if path.is_empty() || signature.parameters.first()?.mode != Mode::Owned {
            return None;
        }
        let message = format!(
            "`{name}` takes the embedded struct of `{}` as `Owned`",
            self.show(member)
        );
        Some(self.lowerer.unbuilt(
            function,
            &message,
            "would move a field out of the struct",
            Some("match on the union, and call it on the embedded field by name there"),
        ))
    }

    /// The method `name` that `member` defines itself or through an embedded field, with its
    /// signature, or `None` when it defines none: `None`, an enum, or a struct without it.
    fn own_method(&self, member: Type<'db>, name: &str) -> Option<(Item<'db>, Signature<'db>)> {
        let TypeKind::Struct(nominal) = member.kind(self.db) else {
            return None;
        };
        let Lookup::Found {
            owner,
            member:
                Own::Method {
                    item,
                    parameters,
                    arguments,
                },
            ..
        } = embed::lookup(self.db, self.lowerer.package, nominal, name)
        else {
            return None;
        };
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        // The member's own type arguments, `Zeta[i64]`'s `i64` for its `T`, as a direct call
        // reads them (roadmap 1.9.853, Neon's issue #1306).
        let signature = relations::substitute_signature(
            self.db,
            signature,
            owner.file,
            &parameters,
            &arguments,
        );
        Some((item, signature))
    }

    /// Reports `Array.zeros` or `Array.ones` (`name`, the call `node`) whose element type is
    /// the union `element`, and returns the error type; returns `None` for any other element.
    /// `rank` is the shape's rank, when it is known, for the array type the hint writes out.
    ///
    /// A union has no zero or one of its own, and picking a member to stand for it would choose
    /// a value the program never wrote (chief designer, 2026-11-13, row 1.9.33). The error points
    /// to the two ways that state the members: a list of them with the array type written out, or
    /// `Array.fill` with one. Lifting the error later breaks no program.
    pub(super) fn union_has_no_zero(
        &mut self,
        node: NodeId,
        name: &str,
        element: Type<'db>,
        rank: Option<u32>,
    ) -> Option<Type<'db>> {
        if !matches!(element.kind(self.db), TypeKind::Union(_)) {
            return None;
        }
        let union = self.show(element);
        let message = format!("`Array.{name}` cannot make an array of the union `{union}`");
        let label = if name == "ones" {
            "a union has no one"
        } else {
            "a union has no zero"
        };
        let rank = rank.unwrap_or(1);
        let hint = format!(
            "write the members in a list, as in `values: Array[{union}, {rank}] = Array([...])`, \
             or repeat one member with `Array.fill(shape, member)`"
        );
        Some(self.lowerer.error(node, &message, label, Some(&hint)))
    }
}

/// Whether two members' methods agree in everything but the receiver's type: no type
/// parameters, and the same parameters (name, type, mode and whether defaulted), receiver mode
/// and return type, `Raises` included.
fn same_shape(first: &Signature<'_>, second: &Signature<'_>) -> bool {
    let receiver_mode = |signature: &Signature<'_>| signature.parameters.first().map(|p| p.mode);
    first.type_parameters.is_empty()
        && second.type_parameters.is_empty()
        && first.returns == second.returns
        && receiver_mode(first) == receiver_mode(second)
        && first.parameters.get(1..) == second.parameters.get(1..)
}

/// A default as a union call compares it: its text with spaces dropped, and the file it is
/// written in, unless it is a literal, which means the same in every file. A name can mean
/// something else in another module, so `scale` in two files counts as two defaults.
type DefaultText = (Option<File>, String);

/// The defaults of the parameters after the receiver of the method `item`, one per named
/// parameter, `None` for a parameter without one. Every member of a union must give the same
/// defaults: the call computes a left-out argument once, before it knows the member, so two
/// members with different defaults would both get the first one's (roadmap 1.9.891, Neon's
/// issue #1349).
fn defaults(db: &dyn TypeDb, item: Item<'_>) -> Vec<Option<DefaultText>> {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    let name = item.name(db);
    let is_method = |node: NodeId| {
        tree.kind(node) == SyntaxKind::FunctionDefinition
            && tree.child(node, Role::Name) == Some(name)
    };
    let function = tree
        .children_with(tree.root(), Role::Body)
        .find_map(|statement| {
            if is_method(statement) {
                return Some(statement);
            }
            tree.children_with(statement, Role::Body)
                .find(|&method| is_method(method))
        });
    function
        .and_then(|function| tree.child(function, Role::Parameters))
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
        .filter(|&parameter| tree.child(parameter, Role::Name).is_some())
        .skip(1)
        .map(|parameter| {
            let default = tree.child(parameter, Role::Default)?;
            let literal = matches!(
                tree.kind(default),
                SyntaxKind::Integer
                    | SyntaxKind::Float
                    | SyntaxKind::StringLiteral
                    | SyntaxKind::True
                    | SyntaxKind::False
                    | SyntaxKind::None
            );
            let written: String = tree.text(default, text).split_whitespace().collect();
            Some(((!literal).then_some(file), written))
        })
        .collect()
}
