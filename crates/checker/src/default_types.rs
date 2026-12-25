//! Default type arguments of a generic class, `@default_types(f64)` (decision 0091, card 182).
//!
//! A generic class may name, in a class decorator, the type argument each of its type
//! parameters takes where nothing else says: `@default_types(f64)` on `class SkyCoord[V]` makes
//! a bare `SkyCoord` in an annotation mean `SkyCoord[f64]`, and a function called through the
//! class, `SkyCoord.from_name("M31")`, run as `SkyCoord[f64].from_name("M31")` when its
//! arguments do not fix `V`. What a value is built from still decides first:
//! `SkyCoord(ra=ras * u.deg, ...)` with arrays is `SkyCoord[Array[f64, 1]]`.
//!
//! Python 3.13 writes a default as `class SkyCoord[V = f64]` (PEP 696); the decorator says the
//! same in Python 3.12's syntax, which every source file keeps to. A default is a concrete
//! type: the decorator stands outside the class, where its type parameters are not names.
//!
//! The decorator's arguments are read from the class's syntax into the outline
//! ([`Class::default_types`]), and lowered here, in the class's own file, wherever a default is
//! used. The class's declaration reports what is wrong with them once
//! ([`Lowerer::check_default_types`]); where they are wrong, no default applies.

use crate::body::relations;
use crate::lower::Lowerer;
use crate::outline::{Base, Class, Entry, Kind, outline};
use database::File;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Nominal, Type, TypeKind};

/// The name of the decorator.
pub(crate) const DECORATOR: &str = "default_types";

/// The argument nodes of `@default_types(...)` on the class `statement`, in order, or none.
pub(crate) fn written(tree: &SyntaxTree, text: &str, statement: NodeId) -> Vec<NodeId> {
    tree.children_with(statement, Role::Decorator)
        .filter_map(|decorator| tree.child(decorator, Role::Value))
        .filter(|&value| tree.kind(value) == SyntaxKind::Call)
        .find(|&call| {
            tree.child(call, Role::Function).is_some_and(|function| {
                tree.kind(function) == SyntaxKind::Name && tree.text(function, text) == DECORATOR
            })
        })
        .and_then(|call| tree.child(call, Role::Arguments))
        .map(|arguments| tree.children(arguments).collect())
        .unwrap_or_default()
}

impl<'db> Lowerer<'db> {
    /// The type a bare class name means at `node`, the class `name` of `file` at its default
    /// type arguments, or `None` when it has none to give. A class whose own defaults are being
    /// lowered is an error: its default would need itself, for ever (roadmap 1.9.493, issue
    /// #1798).
    pub(crate) fn defaulted(
        &mut self,
        node: NodeId,
        written: &str,
        (file, name): (File, NodeId),
        class: &Class,
    ) -> Option<Type<'db>> {
        if class.default_types.is_empty() {
            return None;
        }
        if self.defaulting.contains(&(file, name)) {
            let message = format!("the default type of `{written}` needs that default itself");
            let hint = format!("write the type arguments here, for example `{written}[f64]`");
            return Some(self.error(node, &message, "no default yet", Some(&hint)));
        }
        let defaults = self.default_arguments(file, name, class)?;
        Some(self.built(file, name, class.base, defaults))
    }

    /// The class `name` of `file`, with the base `base`, given `arguments`.
    pub(crate) fn built(
        &self,
        file: File,
        name: NodeId,
        base: Base,
        arguments: Vec<Type<'db>>,
    ) -> Type<'db> {
        let nominal = Nominal {
            file,
            name,
            arguments,
        };
        let kind = if base == Base::Enum {
            TypeKind::Enum(nominal)
        } else {
            TypeKind::Struct(nominal)
        };
        Type::new(self.db, kind)
    }

    /// The default type arguments of the class `name` of `file`, described by `class`, lowered
    /// in that file: `None` when it has none, or when they are wrong, which its declaration
    /// reports.
    pub(crate) fn default_arguments(
        &self,
        file: File,
        name: NodeId,
        class: &Class,
    ) -> Option<Vec<Type<'db>>> {
        if class.default_types.is_empty()
            || class.default_types.len() != class.type_parameters.len()
        {
            return None;
        }
        let statement = outline(self.db, file).get(name)?.statement;
        let mut lowerer = Lowerer::new(self.db, self.package, file, None, statement);
        lowerer.defaulting.clone_from(&self.defaulting);
        lowerer.defaulting.push((file, name));
        let defaults = lowerer.class_arguments(
            file,
            statement,
            &class.type_parameters,
            &class.default_types,
        );
        let concrete = defaults.iter().all(|&ty| self.concrete(ty));
        (lowerer.diagnostics.is_empty() && concrete).then_some(defaults)
    }

    /// Whether the class `name` of `file` has a `@default_types`, right or wrong.
    pub(crate) fn has_defaults(&self, file: File, name: NodeId) -> bool {
        let kind = outline(self.db, file).get(name).map(|entry| &entry.kind);
        matches!(kind, Some(Kind::Class(class)) if !class.default_types.is_empty())
    }

    /// `found`, the type arguments of the class `name` of `file` that a call's arguments fixed,
    /// with each one left open, unknown, taken from the class's defaults; or `None` when the
    /// class has none. What the arguments fixed stays (roadmap 1.9.494, issue #1799).
    pub(crate) fn filled_arguments(
        &self,
        (file, name): (File, NodeId),
        found: &[Type<'db>],
    ) -> Option<Vec<Type<'db>>> {
        let Kind::Class(class) = &outline(self.db, file).get(name)?.kind else {
            return None;
        };
        let defaults = self.default_arguments(file, name, class)?;
        let choose = |(&found, default)| {
            if relations::is_unknown(self.db, found) {
                default
            } else {
                found
            }
        };
        Some(found.iter().zip(defaults).map(choose).collect())
    }

    /// Reports what is wrong with the class `entry`'s `@default_types`, described by `class`: a
    /// count other than one per type parameter, a type that does not lower, and one that does
    /// not satisfy its parameter's bound, which only the `written_bounds` module's later pass
    /// looks for (roadmap 1.9.2014, issue #1905). A class with no type parameters is the syntax
    /// check's to report, and a default naming one is an undefined name, as the decorator stands
    /// outside the class's scope.
    pub(crate) fn check_default_types(&mut self, entry: &Entry, class: &Class) {
        if class.default_types.is_empty() {
            return;
        }
        let expected = class.type_parameters.len();
        let found = class.default_types.len();
        if expected != found {
            let plural = if expected == 1 { "" } else { "s" };
            let message = format!(
                "`@{DECORATOR}` gives {found}, but the class takes {expected} type argument{plural}"
            );
            let hint = "name one type for each type parameter, in order, as \
                        `@default_types(f64)` on `class SkyCoord[V]`";
            self.error(
                entry.statement,
                &message,
                "one type per type parameter",
                Some(hint),
            );
            return;
        }
        self.defaulting.push((self.file, entry.name));
        let defaults = self.class_arguments(
            self.file,
            entry.statement,
            &class.type_parameters,
            &class.default_types,
        );
        self.defaulting.clear();
        let written = self.tree.text(entry.name, self.text).to_owned();
        for ((&node, parameter), default) in class
            .default_types
            .iter()
            .zip(class.type_parameters.chunks(1))
            .zip(defaults.chunks(1))
        {
            self.written_bounds(node, &written, self.file, parameter, default);
        }
    }

    /// Whether `ty` names no type parameter and holds no unknown type anywhere in it.
    fn concrete(&self, ty: Type<'db>) -> bool {
        !relations::is_open(self.db, ty)
    }
}
