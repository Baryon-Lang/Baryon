//! Methods of a rank-1 `Array` that walk its elements in order: `argsort`, `unique` and
//! `nunique` (decision 0045), which compare them, and `argmax`, `argmin`, `cumsum` and
//! `cumprod` (roadmap 1.14.9), with `NumPy`'s names and results.
//!
//! The work of each is a function written in Baryon (decision 0038), which lowering calls;
//! this module gives the call its type and refuses elements the method has no meaning for.

use crate::body::Body;
use syntax::NodeId;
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
}
