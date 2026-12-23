//! Methods of a list, `values.append(x)` or `values.sort()` (language reference, "Lists"). Those
//! that change the list are named in [`Body::container_method_changes`] too, so that they need a
//! list the function may change.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Types the call of the list method `name` on `base`, a `list` of `item`s, with
    /// `arguments`: `append`, `insert`, `extend`, `pop`, `clear`, `copy`, `sort`, `reverse` and
    /// `count`. Python's `remove` and `index` are not built yet: what they do with a value that
    /// is not there is an open question (roadmap 1.7.48).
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
            "append" | "insert" | "extend" | "pop" | "clear" | "copy" | "reverse" | "count"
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
            ("pop", []) => item,
            ("pop", &[index]) => {
                self.list_position(index);
                item
            }
            ("insert", &[index, value]) => {
                self.list_position(index);
                let found = self.expression(value, Some(item));
                self.consume(value, found);
                self.expect(value, item, found, "the list holds");
                nothing
            }
            ("extend", &[values]) => {
                self.list_extend(base, item, values);
                nothing
            }
            ("copy", []) => base,
            ("sort", []) => self.list_sort(node, base, item, arguments),
            ("clear" | "reverse", []) => nothing,
            ("count", &[value]) => {
                let context = self.held_context(value, item);
                let found = self.expression(value, context);
                self.never_an_item(value, "count", found, (base, &[item]));
                Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                )
            }
            ("insert" | "extend" | "clear" | "sort" | "reverse" | "count", _) => {
                self.untyped(arguments);
                let (message, hint) = match name {
                    "insert" => (
                        "`list.insert` takes an index and a value",
                        "write `xs.insert(0, value)`",
                    ),
                    "extend" => ("`list.extend` takes one list", "write `xs.extend(ys)`"),
                    "clear" => ("`list.clear` takes no arguments", "write `xs.clear()`"),
                    "sort" => (
                        "`list.sort` takes only `reverse=`",
                        "write `xs.sort()` or `xs.sort(reverse=True)`",
                    ),
                    "reverse" => ("`list.reverse` takes no arguments", "write `xs.reverse()`"),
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
                    Some("a list has `append`, `insert`, `extend`, `pop`, `clear`, `copy`, `sort`, `reverse` and `count`, and works with `len`, indexing, slicing, `in` and loops"),
                )
            }
        }
    }

    /// Checks `index`, the position `xs.insert(index, value)` or `xs.pop(index)` names: one
    /// integer, as in `xs[index]`.
    fn list_position(&mut self, index: NodeId) {
        self.index(index);
        self.whole_indices(&[index]);
    }

    /// Checks `xs.extend(values)` on `base`, a list of `item`s: `values` is a list of the same
    /// type, whose elements are copied, as assigning to a slice copies them, so it stays the
    /// caller's.
    fn list_extend(&mut self, base: Type<'db>, item: Type<'db>, values: NodeId) {
        let found = self.expression(values, Some(base));
        if !matches!(found.kind(self.db), TypeKind::List(_))
            && !relations::is_unknown(self.db, found)
        {
            let message = format!("`extend` takes a list, found `{}`", self.show(found));
            let hint = "make a list of its items: `xs.extend([x for x in values])`";
            self.lowerer
                .error(values, &message, "not a list", Some(hint));
            return;
        }
        self.expect(values, base, found, "the list is");
        let copied = !self.moves(item) || matches!(item.kind(self.db), TypeKind::Str);
        if !copied && found == base {
            let message = format!("`extend` of a `{}` is not built yet", self.show(base));
            let hint = "it copies the elements, which must be numbers, `str`s or other copy \
                        types; `append` moves one in";
            self.lowerer
                .error(values, &message, "not built yet", Some(hint));
        }
    }

    /// Checks `xs.sort()` or `xs.sort(reverse=flag)` on `base`, a list of `item`s, which gives
    /// `None` as in Python: the elements need an order, and `reverse` is a `bool`.
    fn list_sort(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        item: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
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
            self.expression(value, None);
            let (message, label) = if written == "key" {
                (
                    "`list.sort` with `key=` is not built yet".to_owned(),
                    "not built yet",
                )
            } else {
                (
                    format!("`list.sort` has no parameter `{written}`"),
                    "unknown parameter",
                )
            };
            self.lowerer.error(name, &message, label, None);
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
                Some("complex numbers have no order; sort by their moduli, `abs(z)`"),
            );
        } else if !ordered {
            let message = format!("`list.sort` of a `{}` is not built yet", self.show(base));
            let hint = "a list of numbers, `bool`s or `str`s can be sorted";
            self.lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        Type::new(self.db, TypeKind::None)
    }
}
