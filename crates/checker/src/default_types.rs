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
use crate::outline::{Class, outline};
use database::File;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::Type;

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
        let defaults: Vec<Type<'db>> = class
            .default_types
            .iter()
            .map(|&node| lowerer.lower(node))
            .collect();
        let concrete = defaults.iter().all(|&ty| self.concrete(ty));
        (lowerer.diagnostics.is_empty() && concrete).then_some(defaults)
    }

    /// Reports what is wrong with the class `statement`'s `@default_types`, described by
    /// `class`: a count other than one per type parameter, and a type that does not lower. A
    /// class with no type parameters is the syntax check's to report, and a default naming one
    /// is an undefined name, as the decorator stands outside the class's scope.
    pub(crate) fn check_default_types(&mut self, statement: NodeId, class: &Class) {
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
                statement,
                &message,
                "one type per type parameter",
                Some(hint),
            );
            return;
        }
        for &node in &class.default_types {
            self.lower(node);
        }
    }

    /// Whether `ty` names no type parameter and holds no unknown type anywhere in it.
    fn concrete(&self, ty: Type<'db>) -> bool {
        !relations::is_open(self.db, ty)
    }
}
