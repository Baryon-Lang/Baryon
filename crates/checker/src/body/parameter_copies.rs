//! `.copy()` through a type parameter (roadmap 1.9.60, decision 0066, cards 51 and 70): a
//! generic function may call `.copy()` on a value of type `T`, and a call that fixes `T` to a
//! type the compiler cannot copy there is an error at that call.
//!
//! `T` may be fixed to a copy type, which is copied as it is, or to any type with a `.copy()`
//! that gives one: a `str`, a list, an array, a `dict`, a frame, a struct (roadmap 1.9.428 and
//! idea I.76), a tuple, a union or a `T | None` (roadmap 1.9.2275). A value with no copy, such as
//! one that holds a file (the [`copies`](crate::copies) module), is an error here too. A function
//! of the standard library copies all that [`no_copy`] allows, and one that calls another with its
//! own type parameter leaves the question to each instance.
//!
//! The test of the callee is syntactic, as the test of a value shown through a type parameter
//! is (roadmap 1.9.67), so reading its body never needs its checked body, which a recursive
//! call would need while it is being checked: a copy is a `.copy()` with no arguments on an
//! expression that starts at a parameter and steps into it only by indexing, whose type,
//! followed through each index from the parameter's declared type, is the type parameter. A
//! value that reaches `.copy()` another way, through a local variable or another generic call,
//! is not seen here; the backend reports its type when it cannot copy it.
//!
//! ```text
//! error: `last` calls `.copy()` on `T`, and `Callable[[f64], f64]` has no copy
//! ```

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::methods::copy_signature;
use crate::copies::{NoCopy, no_copy};
use crate::forms::is_copy;
use crate::outline::outline;
use database::{Definition, library_module};
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Callee, Item, Mode, Signature, Type, TypeDb, TypeKind};

/// Whether a type has a copy that a type parameter can be fixed to.
enum Copyable<'db> {
    /// It has one.
    Built,
    /// It has no `copy` method.
    Missing,
    /// It has a `copy` method, and no copy for this reason.
    Refused(NoCopy<'db>),
}

impl<'db> Body<'db> {
    /// `value.copy()` where the type of `value`, the receiver, is the type parameter `base`: a
    /// call of the built-in `parameter.copy`, which borrows the value and returns a new one of
    /// the same type.
    pub(super) fn parameter_copy(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        receiver: Passed<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let builtin = Callee::Builtin("parameter.copy".to_owned());
        self.check_call(
            node,
            "copy",
            &copy_signature(base),
            Some(receiver),
            builtin,
            arguments,
        )
    }

    /// Whether `.copy()` of a value of type `ty` copies it as a whole, whatever it holds: a tuple
    /// or a `T | None` that owns memory, and a union (roadmap 1.9.2275). A union whose members define
    /// a `copy` that gives something else is called as any other method they share.
    pub(super) fn copies_whole(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(_) | TypeKind::Optional(_) => self.moves(ty) && !self.holds_pack(ty),
            TypeKind::Union(_) => !matches!(
                no_copy(self.db, self.lowerer.package, ty),
                Some(NoCopy::Misshapen(_))
            ),
            _ => false,
        }
    }

    /// The type of the call `node` of `value.callee()`, where that is settled before `callee` is
    /// looked up in the type `base` of `value`: a copy of the whole value, and the error for any
    /// other method of a `T | None`.
    pub(super) fn copied_or_none(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if callee == "copy" && self.copies_whole(base) {
            let receiver = Passed {
                node: value,
                mode: Mode::Borrow,
                ty: base,
            };
            return Some(self.copy_of_parts(node, base, receiver, arguments));
        }
        self.maybe_none(value, base).then(|| {
            self.untyped(arguments);
            self.lowerer.unknown()
        })
    }

    /// The type of the call `node`, `value.copy()` with `value` of type `base` as its `receiver`,
    /// where no class says what a copy is: each part of the value is copied, which the built-in
    /// `struct.copy` does for every type.
    pub(super) fn copy_of_parts(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        receiver: Passed<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.refuse_no_copy(node, base);
        let builtin = Callee::Builtin("struct.copy".to_owned());
        let signature = copy_signature(base);
        self.check_call(node, "copy", &signature, Some(receiver), builtin, arguments)
    }

    /// Reports `node`, a call of `.copy()` on a value of type `ty`, when the value has no copy.
    pub(super) fn refuse_no_copy(&mut self, node: NodeId, ty: Type<'db>) {
        if let Some(why) = no_copy(self.db, self.lowerer.package, ty) {
            let message = format!("`{}` has no copy", self.show(ty));
            let reason = why.note(self.db);
            self.lowerer
                .error(node, &message, "copied here", Some(&reason));
        }
    }

    /// Reports the call at `node` of `target`, named `callee`, when one of `type_arguments`,
    /// the types the call gives the type parameters of `signature`, is a type that `target`
    /// cannot show or copy through its type parameter (roadmap 1.9.67 and 1.9.60).
    pub(super) fn through_parameters(
        &mut self,
        node: NodeId,
        callee: &str,
        target: &Callee<'db>,
        signature: &Signature<'db>,
        type_arguments: &[Type<'db>],
    ) {
        self.shown_through_parameters(node, callee, target, signature, type_arguments);
        self.copied_through_parameters(node, callee, target, signature, type_arguments);
    }

    /// Whether `ty` is or holds a value that has no copy.
    fn no_copy_at_all(&self, ty: Type<'db>) -> bool {
        no_copy(self.db, self.lowerer.package, ty).is_some()
    }

    /// Reports the call at `node` of `target`, named `callee`, when one of `type_arguments`,
    /// the types the call gives the type parameters of `signature`, is a type the compiler
    /// cannot copy through a type parameter and `target` calls `.copy()` on a value of that
    /// type parameter.
    fn copied_through_parameters(
        &mut self,
        node: NodeId,
        callee: &str,
        target: &Callee<'db>,
        signature: &Signature<'db>,
        type_arguments: &[Type<'db>],
    ) {
        let (Callee::Function(item) | Callee::Method(item)) = *target else {
            return;
        };
        let library = library_module(item.file(self.db).source(self.db).name()).is_some();
        for (&parameter, &argument) in signature.type_parameters.iter().zip(type_arguments) {
            let copyable = if library && !self.no_copy_at_all(argument) {
                Copyable::Built
            } else {
                copyable(self.db, self.lowerer.package, argument)
            };
            if matches!(copyable, Copyable::Built) || !copies(self.db, item, signature, parameter) {
                continue;
            }
            let (parameter, shown) = (self.show(parameter), self.show(argument));
            let (message, label, hint) = match copyable {
                Copyable::Refused(NoCopy::Misshapen(of)) if of == argument => (
                    format!(
                        "`{callee}` calls `.copy()` on `{parameter}`, and `{shown}.copy` has \
                         another shape"
                    ),
                    "a copy of another shape",
                    format!(
                        "a copy through a type parameter borrows `self` and returns the struct, \
                         with no error: `def copy(self) -> {shown}`"
                    ),
                ),
                Copyable::Built | Copyable::Missing | Copyable::Refused(_) => (
                    format!(
                        "`{callee}` calls `.copy()` on `{parameter}`, and `{shown}` has no copy"
                    ),
                    "a type with no copy",
                    match copyable {
                        Copyable::Refused(why) => why.note(self.db),
                        Copyable::Built | Copyable::Missing => {
                            "a type parameter can be copied when it is a copy type or has a \
                             `copy` method, as a `str`, a list, an array, a `dict`, a tuple and \
                             a struct have"
                                .to_owned()
                        }
                    },
                ),
            };
            self.lowerer.error(node, &message, label, Some(&hint));
        }
    }
}

/// Whether `ty`, a type a call fixes a type parameter to in `package`, has a copy. A type
/// parameter of the caller, or an unknown type, counts as having one: its own instances, or an
/// error already reported, settle it.
fn copyable<'db>(db: &'db dyn TypeDb, package: database::Package, ty: Type<'db>) -> Copyable<'db> {
    match ty.kind(db) {
        _ if is_copy(db, ty) => Copyable::Built,
        TypeKind::Str
        | TypeKind::List(_)
        | TypeKind::Array { .. }
        | TypeKind::Dict { .. }
        | TypeKind::DataFrame { .. }
        | TypeKind::TextArray
        | TypeKind::OptionalArray(_)
        | TypeKind::Tuple(_)
        | TypeKind::Optional(_)
        | TypeKind::Union(_)
        | TypeKind::Struct(_) => {
            no_copy(db, package, ty).map_or(Copyable::Built, Copyable::Refused)
        }
        _ => Copyable::Missing,
    }
}

/// Whether the body of the function `item`, whose signature is `signature`, calls `.copy()` on
/// a value of the type parameter `parameter`, found as the module documentation says.
fn copies<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    signature: &Signature<'db>,
    parameter: Type<'db>,
) -> bool {
    let (package, file) = (item.package(db), item.file(db));
    let Some(entry) = outline(db, file).get(item.name(db)) else {
        return false;
    };
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    let resolution = db.resolve(package, file);
    // The type of `expression`: a parameter's declared type, followed through each index.
    let type_of = |expression: NodeId| {
        let mut indices = Vec::new();
        let mut root = expression;
        while tree.kind(root) == SyntaxKind::Subscript {
            indices.push(tree.child(root, Role::Index)?);
            root = tree.child(root, Role::Value)?;
        }
        if tree.kind(root) != SyntaxKind::Name
            || !matches!(resolution.definition(root), Some(Definition::Local(_)))
        {
            return None;
        }
        let name = tree.text(root, text);
        let mut ty = signature
            .parameters
            .iter()
            .find(|declared| declared.name == name)?
            .ty;
        for &index in indices.iter().rev() {
            let count = if tree.kind(index) == SyntaxKind::Tuple
                && !tree.node(index).flags().contains(Flags::PARENTHESIZED)
            {
                tree.children_with(index, Role::Item).count()
            } else {
                1
            };
            let sliced = tree.kind(index) == SyntaxKind::Slice
                || tree
                    .children_with(index, Role::Item)
                    .any(|item| tree.kind(item) == SyntaxKind::Slice);
            if sliced {
                return None;
            }
            ty = match ty.kind(db) {
                TypeKind::List(element) if count == 1 => *element,
                TypeKind::Array { element, rank } if count == *rank as usize => *element,
                TypeKind::Dict { value, .. } if count == 1 => *value,
                _ => return None,
            };
        }
        Some(ty)
    };
    let mut stack = vec![entry.statement];
    while let Some(node) = stack.pop() {
        if tree.kind(node) == SyntaxKind::Call
            && let Some(function) = tree.child(node, Role::Function)
            && tree.kind(function) == SyntaxKind::Attribute
            && tree
                .child(function, Role::Attribute)
                .is_some_and(|attribute| tree.text(attribute, text) == "copy")
            && tree
                .child(node, Role::Arguments)
                .is_none_or(|list| tree.children(list).next().is_none())
            && let Some(value) = tree.child(function, Role::Value)
            && type_of(value) == Some(parameter)
        {
            return true;
        }
        stack.extend(tree.children(node));
    }
    false
}
