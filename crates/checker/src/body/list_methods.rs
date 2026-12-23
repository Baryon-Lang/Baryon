//! Methods of a list, `values.append(x)` or `values.sort()` (language reference, "Lists"). Those
//! that change the list are named in [`Body::container_method_changes`] too, so that they need a
//! list the function may change.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Types the call of the list method `name` on `base`, a `list` of `item`s, with
    /// `arguments`: `append`, `insert`, `extend`, `pop`, `remove`, `clear`, `copy`, `sort`,
    /// `reverse`, `index` and `count`.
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
            "append"
                | "insert"
                | "extend"
                | "pop"
                | "remove"
                | "clear"
                | "copy"
                | "reverse"
                | "index"
                | "count"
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
            ("copy", []) => {
                self.refuse_no_copy(node, base);
                base
            }
            ("sort", []) => self.list_sort(node, base, item, arguments),
            ("clear" | "reverse", []) => nothing,
            ("remove", &[value]) => {
                self.looked_for(value, name, base, item);
                nothing
            }
            ("count", &[value]) | ("index", &[value] | &[value, _] | &[value, _, _]) => {
                self.looked_for(value, name, base, item);
                for &bound in &arguments.positional[1..] {
                    self.list_position(bound);
                }
                Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                )
            }
            (
                "insert" | "extend" | "remove" | "clear" | "sort" | "reverse" | "index" | "count",
                _,
            ) => {
                self.untyped(arguments);
                let (message, hint) = match name {
                    "insert" => (
                        "`list.insert` takes an index and a value",
                        "write `xs.insert(0, value)`",
                    ),
                    "extend" => ("`list.extend` takes one list", "write `xs.extend(ys)`"),
                    "remove" => ("`list.remove` takes one value", "write `xs.remove(value)`"),
                    "index" => (
                        "`list.index` takes a value, and where to start and stop",
                        "write `xs.index(value)` or `xs.index(value, start, stop)`",
                    ),
                    "clear" => ("`list.clear` takes no arguments", "write `xs.clear()`"),
                    "sort" => (
                        "`list.sort` takes only `key=` and `reverse=`",
                        "write `xs.sort()`, `xs.sort(key=f)` or `xs.sort(reverse=True)`",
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
                    Some("a list has `append`, `insert`, `extend`, `pop`, `remove`, `clear`, `copy`, `sort`, `reverse`, `index` and `count`, and works with `len`, indexing, slicing, `in` and loops"),
                )
            }
        }
    }

    /// Reports `target`, a slice `xs[i:j]` of a list of type `held` that a list is assigned to,
    /// when its elements are not copied by themselves, as numbers and texts are: the slice takes
    /// copies, and moving the elements into it is not built.
    pub(super) fn slice_takes_copies(&mut self, target: NodeId, held: Type<'db>) {
        let &TypeKind::List(element) = held.kind(self.db) else {
            return;
        };
        let copied = matches!(
            element.kind(self.db),
            TypeKind::Str | TypeKind::Parameter { .. }
        );
        if copied || !self.moves(element) {
            return;
        }
        let message = format!(
            "a slice of `{}` cannot be assigned to: it takes copies, and `{}` moves",
            self.show(held),
            self.show(element)
        );
        let hint = "assign the elements one by one, `xs[i] = value`, or change the list with \
                    `insert` and `pop`";
        self.lowerer
            .error(target, &message, "not built yet", Some(hint));
    }

    /// Checks `value`, which the method `name` looks for in `base`, a list of `item`s, as
    /// `value in xs` does: a value no element can equal is an error.
    fn looked_for(&mut self, value: NodeId, name: &str, base: Type<'db>, item: Type<'db>) {
        let context = self.held_context(value, item);
        let found = self.expression(value, context);
        self.never_an_item(value, name, found, (base, &[item]));
    }

    /// Checks `index`, the position given to `insert`, `pop` or `index`: one integer, as in
    /// `xs[index]`.
    fn list_position(&mut self, index: NodeId) {
        self.index(index);
        self.whole_indices(&[index]);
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
            if written == "key" {
                key = Some((value, self.sort_key(value)));
                continue;
            }
            self.expression(value, None);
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
