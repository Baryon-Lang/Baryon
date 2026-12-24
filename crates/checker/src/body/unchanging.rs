//! The values that never change, as in Python: a tuple and text. Assigning one item or character,
//! `t[0] = 8` or `s[0] = "J"`, is an error that shows how to write a new one (roadmap 1.7.121.10,
//! decision 0118).
//!
//! What an item holds may still change, `t[1].append(3)` or `t[1].x = 0.0`, as Python lets a
//! list or an object inside a tuple change. Writing a whole new tuple compiles to the machine
//! code that changing one item did, so the rule costs no speed.

use super::Body;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind, Value};

/// The most items a tuple may have for the error to write the new tuple out.
const WRITTEN_OUT: usize = 4;

impl<'db> Body<'db> {
    /// Reports `target`, a place whose parts are typed and which a statement assigns, when it is
    /// part of a tuple or of text, and returns whether it is.
    pub(super) fn unchanging_assigned(&mut self, target: NodeId) -> bool {
        self.tuple_item_assigned(target) || self.text_part_assigned(target)
    }

    /// Reports `target` when it is a character or a slice of text, `s[0]` or `s[2:]`, and returns
    /// whether it is. An element of a list or an array of text is a whole text, and may change.
    fn text_part_assigned(&mut self, target: NodeId) -> bool {
        let Some(text) = self.subscripted(target) else {
            return false;
        };
        let is_text = self
            .typed
            .expression(text)
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Str));
        if is_text {
            let name = self.tree.text(text, self.text);
            let hint = format!(
                "make new text from the parts, `{name} = \"J\" + {name}[1:]`, or with \
                 `{name}.replace(old, new)`"
            );
            self.lowerer.error(
                target,
                "part of a `str` cannot be changed",
                "text never changes",
                Some(&hint),
            );
        }
        is_text
    }

    /// What the subscript `target` takes a part of, `t` in `t[0]`; `None` for any other node.
    fn subscripted(&self, target: NodeId) -> Option<NodeId> {
        (self.tree.kind(target) == SyntaxKind::Subscript)
            .then(|| self.tree.child(target, Role::Value))
            .flatten()
    }

    /// Reports `target` when it is an item of a tuple, and returns whether it is.
    fn tuple_item_assigned(&mut self, target: NodeId) -> bool {
        let Some((tuple, items)) = self.tuple_of_item(target) else {
            return false;
        };
        let rebuilt = self
            .rebuilt_tuple(target, tuple, &items)
            .unwrap_or_else(|| "`first, second = pair`, then `pair = (value, second)`".to_owned());
        let hint =
            format!("write a new tuple: {rebuilt}; or use a `Struct`, whose fields can change");
        self.lowerer.error(
            target,
            "an item of a tuple cannot be changed",
            "a tuple never changes",
            Some(&hint),
        );
        true
    }

    /// Reports `argument`, given for an `InOut` parameter, when it is an item of a tuple that a
    /// function could only change by putting another value in its place
    /// ([`only_replaced`](Self::only_replaced)). A list, a dict, an array or a struct is changed
    /// inside, as a Python function changes one it is given. Returns whether it reported it.
    pub(super) fn tuple_item_lent(&mut self, argument: NodeId) -> bool {
        let replaced = self
            .typed
            .expression(argument)
            .is_some_and(|ty| self.only_replaced(ty));
        replaced && self.tuple_item_assigned(argument)
    }

    /// Whether a value of type `ty` has nothing inside that could change: a number, with a unit
    /// or without, a `bool`, text, an enum member, `None`, a function, a tuple, or a `T | None`
    /// or union whose members are all of these. A type parameter's value counts, since it may
    /// be any of them.
    fn only_replaced(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(_)
            | TypeKind::Str
            | TypeKind::Enum(_)
            | TypeKind::None
            | TypeKind::Tuple(_)
            | TypeKind::Callable { .. }
            | TypeKind::Function { .. }
            | TypeKind::Parameter { .. } => true,
            TypeKind::Quantity { value, .. } | TypeKind::Optional(value) => {
                self.only_replaced(*value)
            }
            TypeKind::Union(members) => members.iter().all(|&member| self.only_replaced(member)),
            _ => false,
        }
    }

    /// The tuple that `target` is an item of, `t` in `t[0]`, and the types of its items; `None`
    /// when `target` is anything else.
    fn tuple_of_item(&self, target: NodeId) -> Option<(NodeId, Vec<Type<'db>>)> {
        let tuple = self.subscripted(target)?;
        match self.typed.expression(tuple)?.kind(self.db) {
            TypeKind::Tuple(items) => Some((tuple, items.clone())),
            _ => None,
        }
    }

    /// The statement that gives the variable `tuple` a new tuple with another value at
    /// `target`: `` `t = (value, t[1])` ``. `None` when `tuple` is not a variable, has many items,
    /// or holds one that would have to move out of it, such as text.
    fn rebuilt_tuple(
        &mut self,
        target: NodeId,
        tuple: NodeId,
        items: &[Type<'db>],
    ) -> Option<String> {
        let index = self.tree.child(target, Role::Index)?;
        let Value::Integer(index) = self.lowerer.evaluate_quietly(index)? else {
            return None;
        };
        let count = i64::try_from(items.len()).ok()?;
        let changed = if index < 0 { index + count } else { index };
        let copied = !items.iter().any(|&item| self.moves(item));
        if self.tree.kind(tuple) != SyntaxKind::Name || items.len() > WRITTEN_OUT || !copied {
            return None;
        }
        let name = self.tree.text(tuple, self.text);
        let mut written: Vec<String> = (0..count)
            .map(|position| {
                if position == changed {
                    "value".to_owned()
                } else {
                    format!("{name}[{position}]")
                }
            })
            .collect();
        if let [only] = written.as_mut_slice() {
            only.push(',');
        }
        Some(format!("`{name} = ({})`", written.join(", ")))
    }
}
