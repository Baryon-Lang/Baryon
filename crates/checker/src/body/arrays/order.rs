//! Methods of a rank-1 `Array` that walk its elements in order: `argsort`, `unique` and
//! `nunique` (decision 0045), which compare them, and `argmax`, `argmin`, `cumsum` and
//! `cumprod` (roadmap 1.14.9), with `NumPy`'s names and results.
//!
//! The work of each is a function written in Baryon (decision 0038), which lowering calls;
//! this module gives the call its type and refuses elements the method has no meaning for.
//!
//! The last four also take a matrix and an `axis` (roadmap 1.14.32). Those calls are checked as
//! calls of the functions in `<std>/arrays_axes.byn`, with the array as their first argument.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, Role};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The method `name` of the rank-1 array `base` of `element`s, called with no arguments:
    ///
    /// - `a.argsort()`, the positions that put the elements in rising order, an
    ///   `Array[i64, 1]`; `a.unique()`, the distinct elements in the order they first appear,
    ///   an array like `base`; and `a.nunique()`, how many distinct elements there are, an
    ///   `i64` (decision 0045). The comparison is a sort.
    /// - `a.argmax()` and `a.argmin()`, the position of the largest and of the smallest
    ///   element, an `i64`.
    /// - `a.cumsum()` and `a.cumprod()`, the running sums and products, an array of the
    ///   element type, or of `i64` for `bool`s, as [`Body::summed`] gives for `sum`.
    ///
    /// Complex numbers have no order, so only the running sums and products take them, and
    /// those take numbers and `bool`s only.
    pub(super) fn walked(
        &mut self,
        node: NodeId,
        name: &str,
        base: Type<'db>,
        element: Type<'db>,
    ) -> Type<'db> {
        let running = matches!(name, "cumsum" | "cumprod");
        let primitive = match element.kind(self.db) {
            TypeKind::Primitive(primitive) => Some(*primitive),
            _ => None,
        };
        if running && primitive.is_none() {
            let message = format!("`{name}` needs numbers, found `{}`", self.show(base));
            return self.lowerer.error(node, &message, "not numbers", None);
        }
        if !running && matches!(primitive, Some(Primitive::Complex(_))) {
            let message = format!(
                "`{name}` needs elements with an order, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(node, &message, "complex numbers", None);
        }
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let array = |element| Type::new(self.db, TypeKind::Array { element, rank: 1 });
        match name {
            "unique" => base,
            "nunique" | "argmax" | "argmin" => int,
            "cumsum" | "cumprod" => array(self.summed(element)),
            _ => array(int),
        }
    }

    /// `argmax`, `argmin`, `cumsum` or `cumprod`, the method `name`, of a matrix, or of an
    /// array of rank 1 or 2 with an axis: the type of the library function for that rank and
    /// those arguments. `base` is the array's type and `element` its elements'.
    ///
    /// The library's functions take numbers with an order, so `bool`s, which a rank-1 array's
    /// methods count as 0 and 1, are asked to be converted first.
    pub(super) fn walked_along(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let rank = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank,
            _ => 0,
        };
        let numbers = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
            | TypeKind::Parameter { .. } => true,
            TypeKind::Primitive(Primitive::Complex(_)) => name.starts_with("cum"),
            _ => false,
        };
        let receiver = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        let Some(receiver) = receiver.filter(|_| numbers && matches!(rank, 1 | 2)) else {
            self.untyped(arguments);
            let message = format!(
                "`{name}` of a matrix or along an axis takes an array of numbers of rank 1 or 2, \
                 found `{}`",
                self.show(base)
            );
            let flags = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
            let hint = if flags {
                format!("convert it first: `a.astype(int).{name}(axis=0)`")
            } else {
                format!("take a matrix of it first, as in `a[0, :, :].{name}(axis=0)`")
            };
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(&hint));
        };
        let given = !arguments.positional.is_empty() || !arguments.keywords.is_empty();
        let kind = match (rank, given) {
            (1, _) => "line",
            (_, true) => "axis",
            (_, false) => "whole",
        };
        let mut positional = vec![receiver];
        positional.extend(&arguments.positional);
        let arguments = Arguments {
            positional,
            keywords: arguments.keywords.clone(),
        };
        let function = format!("{name}_{kind}");
        self.array_library_in(node, ("arrays_axes", &function), name, &arguments)
    }
}
