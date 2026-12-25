//! Methods for one receiver type (decision 0087, roadmap 1.7.33).
//!
//! A generic struct's `__init__`, method or property may write its receiver with type
//! arguments, `self: Time[f64]`. It then exists only for that type: `t.iso` on a
//! `Time[f64]` finds the definition written for `Time[f64]` and never one written for
//! `Time[Array[f64, 1]]`, and an `__init__` written that way decides the type arguments of the
//! struct it builds, so `Time("2024-01-01")` is a `Time[f64]` because the `__init__` that takes
//! a `str` says so. One name may have one such definition per receiver type, beside any number
//! of definitions for every type that differ in their parameter types (decision 0086).
//!
//! Generic code over `Time[V]` cannot use such a name, because no definition can be chosen
//! until `V` is known; the name is missing there, with a note that says why:
//!
//! ```text
//! error: `Box[V]` has no attribute `iso`
//!   = note: `iso` is defined only for `Box[f64]` and `Box[list[f64]]`
//! ```
//!
//! A receiver may write some type arguments and leave the others the class's own parameters,
//! `self: Position[f64, U]` (decision 0124): the definition then exists for every `U`. Any other
//! type parameter there is a compile error at the receiver.

use crate::body::relations;
use crate::lower::Lowerer;
use crate::outline::outline;
use database::Package;
use syntax::NodeId;
use types::{Declaration, Item, Nominal, Type, TypeDb, TypeKind};

/// The type arguments the method `method` writes on its receiver, `[f64]` for
/// `self: Time[f64]`, or `None` when it takes any receiver of its struct. One it leaves open is
/// the class's own parameter, `U` in `self: Position[f64, U]`. An `__init__`'s receiver is the
/// struct its signature returns.
pub(crate) fn receiver_arguments<'db>(
    db: &'db dyn TypeDb,
    method: Item<'db>,
) -> Option<&'db [Type<'db>]> {
    let Declaration::Function(signature) = &db.declaration(method).declaration else {
        return None;
    };
    let receiver = if is_initializer_name(db, method) {
        match signature.returns.kind(db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => signature.returns,
        }
    } else {
        signature.parameters.first()?.ty
    };
    let TypeKind::Struct(nominal) = receiver.kind(db) else {
        return None;
    };
    // The first parameter of a class function, `def of(point: Point[f64]) -> Polar[f64]`, may be
    // another struct, which is an argument and says nothing of the function's own.
    let class = outline(db, method.file(db)).get(method.name(db))?.class?;
    if (nominal.file, nominal.name) != (method.file(db), class) {
        return None;
    }
    let written = nominal
        .arguments
        .iter()
        .any(|&argument| !relations::is_open(db, argument));
    written.then_some(nominal.arguments.as_slice())
}

/// Whether the method `method`, a method of the struct `nominal`, exists for it: one that takes
/// any receiver does, and one written for one receiver type does when `nominal` is that type.
/// A struct whose type arguments are not known yet, with none written, as a call of the class
/// looks for its `__init__`, has every one.
pub(crate) fn applies<'db>(db: &'db dyn TypeDb, method: Item<'db>, nominal: &Nominal<'db>) -> bool {
    match receiver_arguments(db, method) {
        None => true,
        Some(written) => {
            nominal.arguments.is_empty()
                || (nominal.arguments.iter().zip(written))
                    .all(|(&given, &written)| given == written || relations::is_open(db, written))
        }
    }
}

/// Whether some type of the struct has both the method `first` and the method `second`: for each
/// type argument, both write the same or one leaves it open.
pub(crate) fn share_receiver(db: &dyn TypeDb, first: Item<'_>, second: Item<'_>) -> bool {
    let (Some(first), Some(second)) = (
        receiver_arguments(db, first),
        receiver_arguments(db, second),
    ) else {
        return true;
    };
    (first.iter().zip(second)).all(|(&first, &second)| {
        first == second || relations::is_open(db, first) || relations::is_open(db, second)
    })
}

/// Whether the method `method` of the struct `class` takes a receiver, and the types of the
/// parameters after it. A class function takes none: its first parameter is of another type
/// (roadmap 1.9.2121). `None` when it is not a function.
pub(crate) fn parameter_types<'db>(
    db: &'db dyn TypeDb,
    class: Item<'db>,
    method: Item<'db>,
) -> Option<(bool, Vec<Type<'db>>)> {
    let Declaration::Function(signature) = &db.declaration(method).declaration else {
        return None;
    };
    // An `__init__`'s signature has no `self` already (the `initializers` module).
    let receives = !is_initializer_name(db, method)
        && signature
            .parameters
            .first()
            .is_some_and(|first| is_receiver(db, class, first.ty));
    let skip = usize::from(receives);
    let parameters = signature.parameters.get(skip..).unwrap_or_default();
    let types = parameters.iter().map(|parameter| parameter.ty).collect();
    Some((receives, types))
}

/// Whether a method of the struct `class` whose first parameter is a `ty` is called through a
/// value, `image.crop()`: `ty` is the struct, whatever its type arguments.
fn is_receiver<'db>(db: &'db dyn TypeDb, class: Item<'db>, ty: Type<'db>) -> bool {
    matches!(
        ty.kind(db),
        TypeKind::Struct(own) if (own.file, own.name) == (class.file(db), class.name(db))
    )
}

/// Why the struct `nominal` has no method `wanted` when it defines one for other receiver
/// types: a note that names them, or `None` when it defines none.
pub(crate) fn missing_note(
    db: &dyn TypeDb,
    package: Package,
    nominal: &Nominal<'_>,
    wanted: &str,
) -> Option<String> {
    let item = Item::new(db, package, nominal.file, nominal.name);
    let Declaration::Struct { methods, .. } = &db.declaration(item).declaration else {
        return None;
    };
    // Overloads for one receiver name it once (roadmap 1.9.898).
    let mut receivers: Vec<String> = Vec::new();
    for arguments in methods
        .iter()
        .filter(|&&method| crate::embed::item_name(db, method) == wanted)
        .filter_map(|&method| receiver_arguments(db, method))
    {
        let shown = Nominal {
            arguments: arguments.to_vec(),
            ..nominal.clone()
        };
        let named = format!("`{}`", Type::new(db, TypeKind::Struct(shown)).display(db));
        if !receivers.contains(&named) {
            receivers.push(named);
        }
    }
    let (last, rest) = receivers.split_last()?;
    let listed = if rest.is_empty() {
        last.clone()
    } else {
        format!("{} and {last}", rest.join(", "))
    };
    let unknown = nominal
        .arguments
        .iter()
        .any(|&argument| relations::is_open(db, argument));
    let why = if unknown {
        ", which cannot be chosen until the type arguments are known"
    } else {
        ""
    };
    Some(format!(
        "`{wanted}` is defined only for {listed}{why} (decision 0087)"
    ))
}

/// Whether the method `method` is named `__init__`.
fn is_initializer_name(db: &dyn TypeDb, method: Item<'_>) -> bool {
    let file = method.file(db);
    db.parse(file)
        .tree()
        .text(method.name(db), file.source(db).text())
        == "__init__"
}

impl<'db> Lowerer<'db> {
    /// The type of a method's first parameter, written `annotation` and meaning `ty`, when
    /// `first` says it is one: a receiver written as its own struct with type arguments,
    /// `self: Time[f64]`, writes each as a type or as the class's own parameter. When `receives` says the first parameter,
    /// named `name`, is the receiver, as one named `self` or the first of a special method or
    /// property is, it is the struct the method belongs to: any other type, `self: str`, is
    /// an error (roadmap 1.9.949 and 1.9.1036), since a call through a value passes that value
    /// whatever the annotation says, and the method read the struct's bytes as the other type.
    /// Any other type is returned unchanged.
    pub(crate) fn written_receiver(
        &mut self,
        annotation: NodeId,
        ty: Type<'db>,
        (first, receives, name): (bool, bool, &str),
    ) -> Type<'db> {
        if first
            && receives
            && let Some(own) = self.own_struct()
            && !relations::is_unknown(self.db, ty)
            && !matches!(
                ty.kind(self.db),
                TypeKind::Struct(written) if (written.file, written.name) == (own.file, own.name)
            )
        {
            let message = format!(
                "`{name}` is a `{}`, found `{}`",
                self.self_type().display(self.db),
                ty.display(self.db)
            );
            let hint = format!(
                "leave `{name}` unannotated, or write `{name}: InOut[Self]` to change it; a \
                 function of another type is declared outside the class"
            );
            return self.error(
                annotation,
                &message,
                "not the class the method belongs to",
                Some(&hint),
            );
        }
        let (TypeKind::Struct(written), Some(own)) = (ty.kind(self.db), self.own_struct()) else {
            return ty;
        };
        if !first || (written.file, written.name) != (own.file, own.name) || ty == self.self_type()
        {
            return ty;
        }
        if written
            .arguments
            .iter()
            .zip(&own.arguments)
            .any(|(&argument, &own)| argument != own && relations::is_open(self.db, argument))
        {
            return self.error(
                annotation,
                "a receiver writes a type, or the class's own type parameter in its place",
                "another type parameter in the receiver",
                Some(
                    "write `self` alone for every type, or one type, as `self: Box[f64]` \
                     (decisions 0087 and 0124)",
                ),
            );
        }
        ty
    }

    /// Whether `ty`, a method's first parameter's type, is its own struct with a type argument
    /// written, `Time[f64]` in `Time[V]`.
    pub(crate) fn is_written_receiver(&self, ty: Type<'db>) -> bool {
        match (ty.kind(self.db), self.own_struct()) {
            (TypeKind::Struct(written), Some(own)) => {
                (written.file, written.name) == (own.file, own.name)
                    && ty != self.self_type()
                    && (written.arguments.iter())
                        .any(|&argument| !relations::is_open(self.db, argument))
            }
            _ => false,
        }
    }

    /// The struct `Self` means here, inside a class.
    fn own_struct(&self) -> Option<Nominal<'db>> {
        match self.self_type().kind(self.db) {
            TypeKind::Struct(nominal) => Some(nominal.clone()),
            _ => None,
        }
    }
}
