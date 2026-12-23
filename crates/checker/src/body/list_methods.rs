//! Methods of a list, `values.append(x)` or `values.sort()` (language reference, "Lists"). Those
//! that change the list are named in [`Body::container_method_changes`] too, so that they need a
//! list the function may change.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Types the call of the list method `name` on `base`, a `list` of `item`s, with
    /// `arguments`: `append`, `extend`, `pop`, `copy`, `sort`, `reverse` and `count`. `pop`
    /// with an index is not built yet (roadmap 1.9.427).
    pub(super) fn list_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        item: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let nothing = Type::new(self.db, TypeKind::None);
        if matches!(
            name,
            "append" | "extend" | "pop" | "copy" | "reverse" | "count"
        ) && let Some(refused) = self.no_keywords(&format!("list.{name}"), arguments)
        {
            return refused;
        }
        match (name, arguments.positional.as_slice()) {
            ("append", [value]) => {
                let found = self.expression(*value, Some(item));
                self.consume(*value, found);
                self.expect(*value, item, found, "the list holds");
                nothing
            }
            ("extend", &[other]) => self.list_extend(node, other, base),
            ("pop", []) => item,
            ("pop", [_]) => {
                self.untyped(arguments);
                self.lowerer.error(
                    node,
                    "`pop` with an index is not built yet",
                    "not built yet",
                    Some("`xs.pop()` takes the last element (roadmap 1.9.427)"),
                );
                item
            }
            ("copy", []) => {
                self.refuse_no_copy(node, base);
                base
            }
            ("sort", []) => self.list_sort(node, base, item, arguments),
            ("reverse", []) => nothing,
            ("count", &[value]) => {
                let context = self.held_context(value, item);
                let found = self.expression(value, context);
                self.never_an_item(value, "count", found, (base, &[item]));
                Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                )
            }
            ("sort" | "reverse" | "count" | "extend", _) => {
                self.untyped(arguments);
                let (message, hint) = match name {
                    "sort" => (
                        "`list.sort` takes only `key=` and `reverse=`",
                        "write `xs.sort()`, `xs.sort(key=f)` or `xs.sort(reverse=True)`",
                    ),
                    "reverse" => ("`list.reverse` takes no arguments", "write `xs.reverse()`"),
                    "extend" => ("`list.extend` takes one list", "write `xs.extend(ys)`"),
                    _ => ("`list.count` takes one value", "write `xs.count(value)`"),
                };
                self.lowerer
                    .error(node, message, "wrong number of arguments", Some(hint))
            }
            _ => {
                self.untyped(arguments);
                let message = format!("`{}` has no method `{name}`", self.show(base));
                self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some("a list has `append`, `extend`, `pop`, `copy`, `sort`, `reverse` and `count`, and works with `len`, indexing, slicing, `in` and loops"),
                )
            }
        }
    }

    /// Checks `xs.sort()`, `xs.sort(reverse=flag)` or `xs.sort(key=f)` on `base`, a list of
    /// `item`s, which gives `None` as in Python: `reverse` is a `bool`, `key` a function of one
    /// element (the `sort_keys` module), and without one the elements need an order.
    fn list_sort(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        item: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let nothing = Type::new(self.db, TypeKind::None);
        let mut key = None;
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text).to_owned();
            if written == "reverse" {
                let found = self.expression(value, Some(boolean));
                if found != boolean && !relations::is_unknown(self.db, found) {
                    let message =
                        format!("`reverse=` takes a `bool`, found `{}`", self.show(found));
                    let hint = self.parameter_hint(found, "bool");
                    self.lowerer
                        .error(value, &message, "not a `bool`", hint.as_deref());
                }
                continue;
            }
            let found = self.expression(value, None);
            if written == "key" {
                key = Some((value, found));
                continue;
            }
            let message = format!("`list.sort` has no parameter `{written}`");
            self.lowerer
                .error(name, &message, "unknown parameter", None);
        }
        if let Some(key) = key {
            return self.sorted_by("list.sort", key, item, nothing);
        }
        let ordered = match item.kind(self.db) {
            TypeKind::Primitive(_) | TypeKind::Str => true,
            _ => relations::is_open(self.db, item),
        };
        if self.complex(item).is_some() {
            self.lowerer.error(
                node,
                "`list.sort` is not defined on complex numbers",
                "complex numbers",
                Some("complex numbers have no order; sort by their moduli, `key=abs`"),
            );
        } else if !ordered {
            let message = format!("`list.sort` of a `{}` is not built yet", self.show(base));
            let hint =
                "a list of numbers, `bool`s or `str`s can be sorted; give `key=` for any other";
            self.lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        nothing
    }
}
