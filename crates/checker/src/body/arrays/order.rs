//! Methods of a rank-1 `Array` that walk its elements in order: `argsort`, `unique` and
//! `nunique` (decision 0045), which compare them, and `cumsum` and `cumprod` (roadmap 1.14.9),
//! with `NumPy`'s names and results. `argmax` and `argmin` take an `Array` of any rank, whole or
//! along one axis (roadmap 4.2.18.21).
//!
//! The work of each is a function written in Baryon (decision 0038), which lowering calls, or a
//! loop nest for `argmax` past rank 1; this module gives the call its type and refuses elements
//! the method has no meaning for.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The method `name` of the rank-1 array `base` of `element`s, called with no arguments:
    ///
    /// - `a.argsort()`, the positions that put the elements in rising order, an
    ///   `Array[i64, 1]`; `a.unique()`, the distinct elements in the order they first appear,
    ///   an array like `base`; and `a.nunique()`, how many distinct elements there are, an
    ///   `i64` (decision 0045). The comparison is a sort.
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
            "nunique" => int,
            "cumsum" | "cumprod" => array(self.summed(element)),
            _ => array(int),
        }
    }

    /// `a.argmax()` or `a.argmin()`, the method `name`, of the `Array` `base` of `element`s: the
    /// position of the largest or the smallest element, an `i64`, counted row by row when the
    /// rank is 2 or more, as `NumPy` counts it. With one axis, `a.argmax(axis=0)`, the position
    /// along that axis for each of the others, an `Array[i64]` without it.
    pub(super) fn extreme_position(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let ordered = !matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Complex(_))
        );
        if !ordered {
            self.untyped(arguments);
            let message = format!(
                "`{name}` needs elements with an order, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(node, &message, "complex numbers", None);
        }
        let axis = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => return int,
            (&[axis], []) => Some(axis),
            (&[], &[(keyword, axis)]) if self.tree.text(keyword, self.text) == "axis" => Some(axis),
            _ => None,
        };
        let axis = axis.filter(|&axis| self.tree.kind(axis) != SyntaxKind::Tuple);
        self.axis_reduction(node, (base, int), name, axis, arguments)
    }
}
