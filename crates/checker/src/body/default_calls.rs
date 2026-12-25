//! The type arguments a call through a generic class takes from the class's `@default_types`
//! before its arguments are checked (decision 0091, roadmap 1.9.2015, issue #1906).
//!
//! A class type parameter that no given argument's declared type names cannot be fixed by the
//! arguments, whatever they are, so it takes its default at once:
//!
//! ```text
//! @default_types(f64)
//! class One[B](Struct):
//!     n: i64
//!     bs: list[B]
//!
//!     def __init__(self, n: i64): ...
//!
//! One(One(1).n)     # `n: i64` does not name `B`, so this is `One[f64](One[f64](1).n)`
//! ```
//!
//! The arguments are then checked once. Checking them first, to learn that `B` stayed open, and
//! again at the default checked a call nested in an argument twice at each level: twenty levels
//! took seconds. An argument written `[]` or `None`, which fits a `list[B]` or a `B | None`
//! whatever `B` is, counts as naming nothing (roadmap 1.9.2051, issue #1960). A parameter that
//! another argument does name is found from the arguments first; only when they still leave it
//! open is the call checked again (the `initializer_calls` and `class_functions` modules).

use super::Body;
use super::calls::Arguments;
use super::relations;
use database::File;
use syntax::{NodeId, SyntaxKind};
use types::{Parameter, Signature, Type, TypeDb, TypeKind};

/// The class's type arguments that a call's defaults settle, in the order of the class's type
/// parameters, each `None` where the call's arguments may fix it.
pub(super) struct Settled<'db>(Vec<Option<Type<'db>>>);

impl<'db> Settled<'db> {
    /// None of the class's `count` type arguments settled.
    pub(super) fn open(count: usize) -> Self {
        Self(vec![None; count])
    }

    /// The type arguments a receiver writes, `f64` of `self: Position[f64, U]`, with those it
    /// leaves `open` for the call's arguments to fix (decision 0124).
    pub(super) fn written(arguments: &[Type<'db>], open: impl Fn(&Type<'db>) -> bool) -> Self {
        let settled = arguments.iter().map(|ty| (!open(ty)).then_some(*ty));
        Self(settled.collect())
    }

    /// Every type argument, when the class has some and the defaults settle them all.
    pub(super) fn complete(&self) -> Option<Vec<Type<'db>>> {
        if self.0.is_empty() {
            return None;
        }
        self.0.iter().copied().collect()
    }

    /// `signature`, a method's of the class that declares `parameters` in `file`, whose types
    /// are `class`, with the settled type arguments in place and generic in the class's others,
    /// then its own.
    pub(super) fn signature(
        &self,
        db: &'db dyn TypeDb,
        (file, parameters): (File, &[NodeId]),
        class: &[Type<'db>],
        signature: &Signature<'db>,
    ) -> Signature<'db> {
        let open = class
            .iter()
            .zip(&self.0)
            .filter_map(|(&parameter, settled)| settled.is_none().then_some(parameter));
        let type_parameters = open
            .chain(signature.type_parameters.iter().copied())
            .collect();
        let arguments: Vec<Type<'db>> = class
            .iter()
            .zip(&self.0)
            .map(|(&parameter, settled)| settled.unwrap_or(parameter))
            .collect();
        Signature {
            type_parameters,
            ..relations::substitute_signature(db, signature, file, parameters, &arguments)
        }
    }

    /// Takes the class's type arguments out of `found`, those of a call of
    /// [`signature`](Self::signature), and leaves the method's own: one per type parameter of
    /// the class, the settled ones included.
    pub(super) fn take(&self, found: &mut Vec<Type<'db>>) -> Vec<Type<'db>> {
        let open = self.0.iter().filter(|settled| settled.is_none()).count();
        let own = found.split_off(open.min(found.len()));
        let mut fixed = std::mem::replace(found, own).into_iter();
        self.0
            .iter()
            .filter_map(|settled| settled.or_else(|| fixed.next()))
            .collect()
    }
}

impl<'db> Body<'db> {
    /// The type parameters `parameters`, declared in `file`, as types.
    pub(super) fn type_parameters(&self, file: File, parameters: &[NodeId]) -> Vec<Type<'db>> {
        parameters
            .iter()
            .map(|&name| Type::new(self.db, TypeKind::Parameter { file, name }))
            .collect()
    }

    /// The type arguments of the class `name` of `file`, whose type parameters are `class`,
    /// that a call of its method `signature` with `arguments` takes from the class's defaults:
    /// those of the parameters that no given argument's declared type names, an argument that
    /// [says nothing](Self::says_nothing) left out. A left-out `args: tuple[*Ts]` names `Ts`,
    /// as it makes it empty.
    pub(super) fn settled_arguments(
        &self,
        (file, name): (File, NodeId),
        class: &[Type<'db>],
        signature: &Signature<'db>,
        arguments: &Arguments,
    ) -> Settled<'db> {
        let unknown = vec![self.lowerer.unknown(); class.len()];
        let Some(defaults) = self.lowerer.filled_arguments((file, name), &unknown) else {
            return Settled::open(class.len());
        };
        // The argument a parameter is given, when it can fix a type parameter its type names.
        let given = |index: usize, parameter: &Parameter<'db>| {
            let keyword = || {
                let named = |keyword| self.tree.text(keyword, self.text) == parameter.name;
                let mut keywords = arguments.keywords.iter();
                keywords.find(|&&(keyword, _)| named(keyword))
            };
            arguments
                .positional
                .get(index)
                .or_else(|| keyword().map(|(_, value)| value))
                .is_some_and(|&value| !self.says_nothing(value, parameter.ty))
        };
        let fixing: Vec<Type<'db>> = signature
            .parameters
            .iter()
            .enumerate()
            .filter(|(index, parameter)| given(*index, parameter) || self.is_pack(parameter.ty))
            .map(|(_, parameter)| parameter.ty)
            .collect();
        let settle = |(&parameter, default)| {
            let named = fixing
                .iter()
                .any(|&ty| relations::mentions(self.db, ty, parameter));
            (!named).then_some(default)
        };
        Settled(class.iter().zip(defaults).map(settle).collect())
    }

    /// Whether the argument `value` of a parameter of type `ty` fits every type its type
    /// parameters can take, and so fixes none of them: `[]` where a list is wanted, and `None`
    /// for `T | None`.
    fn says_nothing(&self, value: NodeId, ty: Type<'db>) -> bool {
        match self.tree.kind(value) {
            SyntaxKind::List => {
                matches!(ty.kind(self.db), TypeKind::List(_))
                    && self.tree.children(value).next().is_none()
            }
            SyntaxKind::None => matches!(ty.kind(self.db), TypeKind::Optional(_)),
            _ => false,
        }
    }
}
