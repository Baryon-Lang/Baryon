//! Which items of a tuple or a list `==`, `in`, `count`, `index` and `remove` can compare
//! (issue #2525). A struct is compared by the `__eq__` its class defines for two of its own
//! values; one without it has nothing that says when two are equal. Dicts and arrays are not
//! compared as items yet. The check says so here, before the build.

use super::Body;
use syntax::{NodeId, Operator};
use types::{Mode, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the first type inside the items `left` and `right` whose values `operator` cannot
    /// compare, for the operator or the method `asked` names, and returns whether there was one.
    pub(super) fn never_compared(
        &mut self,
        node: NodeId,
        (asked, operator): (&str, Operator),
        (left, right): (Type<'db>, Type<'db>),
    ) -> bool {
        let ordering = matches!(
            operator,
            Operator::Less | Operator::LessEqual | Operator::Greater | Operator::GreaterEqual
        );
        let Some(ty) = self.uncompared_item(left, right, ordering) else {
            return false;
        };
        let shown = self.show(ty);
        let message = format!("`{asked}` cannot compare `{shown}` values");
        let is_struct = matches!(ty.kind(self.db), TypeKind::Struct(_));
        let (label, hint) = if ordering && is_struct {
            let hint = "structs inside a tuple or a list have no order yet; `sort` with a `key=`, \
                        or compare one field";
            ("no order", hint.to_owned())
        } else if is_struct {
            let hint = format!(
                "`{shown}` needs `def __eq__(self, other: {shown}) -> bool`, which says when two are \
                 equal"
            );
            ("no `__eq__` that fits", hint)
        } else {
            let hint = "values of this type are not compared yet; loop over them and compare the \
                        values you need";
            ("not built yet", hint.to_owned())
        };
        self.lowerer.error(node, &message, label, Some(&hint));
        true
    }

    /// The first type inside `left` and `right`, two items that meet in a comparison, that has no
    /// comparison as an item: a struct without an `__eq__` of its own type, or any struct for an
    /// `ordering`, a dict, an array or a union. `None` when there is none, beside a `None`, and
    /// for a type that is open or unknown.
    fn uncompared_item(
        &self,
        left: Type<'db>,
        right: Type<'db>,
        ordering: bool,
    ) -> Option<Type<'db>> {
        let present = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Optional(value) => *value,
            _ => ty,
        };
        let (left, right) = (present(left), present(right));
        match (left.kind(self.db), right.kind(self.db)) {
            (TypeKind::None | TypeKind::Unknown, _) | (_, TypeKind::None | TypeKind::Unknown) => {
                None
            }
            (TypeKind::Tuple(a), TypeKind::Tuple(b)) => a
                .iter()
                .zip(b)
                .find_map(|(&left, &right)| self.uncompared_item(left, right, ordering)),
            (&TypeKind::List(a), &TypeKind::List(b)) => self.uncompared_item(a, b, ordering),
            _ => [left, right]
                .into_iter()
                .find(|&ty| match ty.kind(self.db) {
                    TypeKind::Struct(_) => {
                        !self.is_path(ty) && (ordering || left != right || !self.has_equality(ty))
                    }
                    TypeKind::Dict { .. }
                    | TypeKind::Array { .. }
                    | TypeKind::TextArray
                    | TypeKind::OptionalArray(_)
                    | TypeKind::DataFrame { .. }
                    | TypeKind::Fixed { .. }
                    | TypeKind::Union(_) => true,
                    _ => false,
                }),
        }
    }

    /// Whether the class of the struct `ty` defines the `__eq__` that compares two of its values
    /// as items: both borrowed, giving a `bool`, and raising nothing.
    fn has_equality(&self, ty: Type<'db>) -> bool {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        self.operator_methods(ty, "__eq__")
            .iter()
            .any(|(_, signature)| {
                let [receiver, other] = signature.parameters.as_slice() else {
                    return false;
                };
                signature.type_parameters.is_empty()
                    && receiver.mode == Mode::Borrow
                    && other.mode == Mode::Borrow
                    && other.ty == ty
                    && signature.returns == boolean
            })
    }
}
