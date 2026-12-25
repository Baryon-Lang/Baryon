//! Dictionaries (decision 0035): displays, `d[k]` read and written, `k in d`, `len(d)`,
//! `get`, `pop`, `copy`, and loops over the keys, values or items. The `sets` module builds sets
//! on the same operations.
//!
//! Every operation is built from four IR built-ins on positions: [`Builtin::DictFind`] gives
//! the position of a key's entry or -1, [`Builtin::DictInsert`] adds a key that is not there,
//! [`Builtin::DictRemove`] takes an entry's value out, and [`Builtin::DictNext`] steps through
//! the entries in insertion order. An [`Index`](Projection::Index) step by a position names the
//! entry as a `(key, value)` pair, so `d[k]` is a place: read, written or updated in place.
//!
//! A missing key panics. The panic names the key as Python's `repr` writes it, and that text is
//! built only on the failing path, so a lookup that succeeds costs one hash and no formatting.

mod environment;
mod loops;
mod methods;
mod sets;
mod text;

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Check, Constant, Local, Operand, Piece, Place,
    Projection, Rvalue, StatementKind, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The display `{k: v, ...}` into `place`: the empty `dict`, then each entry set in order,
    /// so a key written twice keeps its first place and its last value, as in Python. `**other`
    /// sets a copy of each entry of `other`.
    pub(crate) fn dict_display(&mut self, place: &Place, node: NodeId) {
        let ty = self.ty(node);
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        let entries: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        for entry in entries {
            let (Some(key), Some(value)) = (
                self.tree.child(entry, Role::Key),
                self.tree.child(entry, Role::Value),
            ) else {
                if let Some(other) = self.tree.child(entry, Role::Value) {
                    let source = self.borrow(other);
                    self.add_entries(place, &source, ty, entry);
                }
                continue;
            };
            if self.typed.is_cell_row(node) {
                let (name, cell) = (self.cell(key), self.cell(value));
                self.set_entry(place, name, Operand::Move(Place::from(cell)), entry);
                continue;
            }
            let key = self.owned_key(ty, key);
            self.dict_set(place, key, value, entry);
        }
    }

    /// `d[k] = v`, the assignment `target = value` whose target is a subscript of a `dict`.
    /// The value is computed first, then the key, as Python does. A statement with no call, or
    /// only a property or a struct's operator on one side, computes the key first: moving `n`
    /// out after `if n is not None:` frees its box, so `d[n.name] = n` read the key from freed
    /// memory (roadmap 1.9.1152, Neon's issue #1571). The checker refuses the same read in a
    /// statement whose value goes first.
    pub(crate) fn dict_store(&mut self, target: NodeId, value: NodeId) {
        let (Some(dict), Some(key)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let Some(place) = self.changed_place(dict) else {
            return;
        };
        let ty = self.ty(dict);
        let Some((_, held)) = self.dict_types(ty, target) else {
            return;
        };
        if self.value_before_target(target, value) || self.calls_within(value) {
            let value = self.owned_value(held, value);
            self.store_entry(&place, (ty, key), value, target);
        } else if self.needs_drop(held) {
            let key = self.stored_key(ty, key);
            let value = self.owned_value(held, value);
            self.set_entry(&place, key, value, target);
        } else {
            // Nothing in the value can change or move the key's variable before it is read.
            let value = self.owned_value(held, value);
            self.store_entry(&place, (ty, key), value, target);
        }
    }

    /// Stores the owned `value` under the key `key`, computed last, in the `dict` at `dict` of type
    /// `ty`. A key something else still holds, such as a variable, is copied only when it is new
    /// to the `dict`, so `d[w] = d.get(w, 0) + 1` asks for no memory once `w` is there.
    fn store_entry(
        &mut self,
        dict: &Place,
        (ty, key): (Type<'db>, NodeId),
        value: Operand<'db>,
        node: NodeId,
    ) {
        let Some((key_type, _)) = self.dict_types(ty, node) else {
            return;
        };
        if !self.is_kept(key) || !self.needs_drop(key_type) {
            let key = self.owned_key(ty, key);
            return self.set_entry(dict, key, value, node);
        }
        let source = self.borrowed_key(key_type, key);
        self.set_found(dict, &source, value, node, |builder| {
            builder.key_copy(source.clone(), key_type, node)
        });
    }

    /// Stores the part at `source`, of type `from`, under the key of the target `d[k]`, for an
    /// unpacking assignment or a `for` loop's target: the key first, then the part moves into
    /// a new or an existing entry, as `d[k] = v` stores it (issue #933). Reading the entry as
    /// a place instead panicked on a new key.
    pub(crate) fn dict_part_store(&mut self, target: NodeId, source: Place, from: Type<'db>) {
        let (Some(dict), Some(key)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let Some(place) = self.changed_place(dict) else {
            return;
        };
        let ty = self.ty(dict);
        let Some((_, held)) = self.dict_types(ty, target) else {
            return;
        };
        let key = self.stored_key(ty, key);
        let value = self.temporary(held, target);
        let part = self.part_as(source, from, held, target);
        self.assign(Place::from(value), part, target);
        self.set_entry(&place, key, Operand::Move(Place::from(value)), target);
    }

    /// Sets the entry of the dict comprehension `node` in the `dict` at `place`: its key, then
    /// its value, stored as `d[k] = v` stores them, so a key read from a variable is copied and
    /// `{name: len(name) for name in names}` keeps `name` usable for the value.
    pub(crate) fn dict_comprehension_entry(&mut self, place: &Place, node: NodeId) {
        let (Some(key), Some(value)) = (
            self.tree.child(node, Role::Key),
            self.tree.child(node, Role::Value),
        ) else {
            return;
        };
        let key = self.stored_key(self.ty(node), key);
        self.dict_set(place, key, value, node);
    }

    /// Sets the entry of `pair`, an owned key and value of the tuple type `ty`, in the `dict` at
    /// `dict`.
    pub(crate) fn set_pair(
        &mut self,
        dict: &Place,
        (pair, ty): (Operand<'db>, Type<'db>),
        node: NodeId,
    ) {
        let TypeKind::Tuple(parts) = ty.kind(self.db) else {
            return self.unsupported(node, "a `dict` of values that are not pairs");
        };
        let held = self.temporary(ty, node);
        self.assign(Place::from(held), Rvalue::Use(pair), node);
        let mut locals = Vec::with_capacity(parts.len());
        for (field, &part) in (0u32..).zip(parts) {
            let local = self.temporary(part, node);
            let from = Place::from(held).project(Projection::Field(field));
            let value = self.take(from, part);
            self.assign(Place::from(local), Rvalue::Use(value), node);
            self.drop_later(local);
            locals.push((local, part));
        }
        let [(key, _), (value, held)] = locals[..] else {
            return self.unsupported(node, "a `dict` of values that are not pairs");
        };
        let value = self.take(Place::from(value), held);
        self.set_entry(dict, key, value, node);
    }

    /// `del d[k]`: removes `k`'s entry, after the check that panics when it is missing, and
    /// drops the key and the value. The checker allows `del` only on a `dict` entry.
    pub(crate) fn dict_delete(&mut self, statement: NodeId) {
        let Some(target) = self.tree.child(statement, Role::Target) else {
            return;
        };
        let (Some(dict), Some(key)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return;
        };
        let ty = self.ty(dict);
        let Some((_, held)) = self.dict_types(ty, target) else {
            return;
        };
        let Some(base) = self.changed_place(dict) else {
            return;
        };
        let Some(position) = self.existing_entry(&base, ty, key, target) else {
            return;
        };
        let value = self.temporary(held, target);
        self.remove(&base, position, Place::from(value), target);
        if self.needs_drop(held) {
            self.push(StatementKind::Drop(Place::from(value)), target);
        }
    }

    /// The place `d[k]` names, the value of `k`'s entry, after finding it and panicking when it
    /// is missing.
    pub(crate) fn dict_value(&mut self, node: NodeId) -> Option<Place> {
        let dict = self.tree.child(node, Role::Value)?;
        let key = self.tree.child(node, Role::Index)?;
        let base = self.borrow(dict);
        let position = self.existing_entry(&base, self.ty(dict), key, node)?;
        Some(entry(base, position, 1))
    }

    /// Whether the assignment target `target` is `d[k]` on a `dict`, which
    /// [`dict_store`](Self::dict_store) sets, adding the key when it is missing.
    pub(crate) fn is_dict_subscript(&self, target: NodeId) -> bool {
        self.tree.kind(target) == SyntaxKind::Subscript
            && self
                .tree
                .child(target, Role::Value)
                .is_some_and(|dict| matches!(self.ty(dict).kind(self.db), TypeKind::Dict { .. }))
    }

    /// Sets the value for the owned key in the local `key` to the value of `value`, in the
    /// `dict` at `dict`.
    fn dict_set(&mut self, dict: &Place, key: Local, value: NodeId, node: NodeId) {
        let ty = self.place_type(dict);
        let Some((_, held)) = self.dict_types(ty, node) else {
            return;
        };
        let value = self.owned_value(held, value);
        self.set_entry(dict, key, value, node);
    }

    /// Sets the value for the owned key in `key` to the owned `value`: when the key is there its
    /// old value is dropped and replaced, and the key passed in is dropped at the end of the
    /// statement; otherwise the key moves into a new entry, last in the order.
    fn set_entry(&mut self, dict: &Place, key: Local, value: Operand<'db>, node: NodeId) {
        let key = Place::from(key);
        self.set_found(dict, &key, value, node, |_| Operand::Move(key.clone()));
    }

    /// Sets the value for the key at `key` to the owned `value`, as [`set_entry`](Self::set_entry)
    /// does. `owned` gives the key that moves into a new entry, and runs only for one.
    fn set_found(
        &mut self,
        dict: &Place,
        key: &Place,
        value: Operand<'db>,
        node: NodeId,
        owned: impl FnOnce(&mut Self) -> Operand<'db>,
    ) {
        let position = self.lookup(dict, key, node);
        let (found, missing, join) = (self.new_block(), self.new_block(), self.new_block());
        let present = self.at_least_zero(position, node);
        self.branch(present, (found, missing), node);
        self.start(found);
        self.replace(entry(dict.clone(), position, 1), value.clone(), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(missing);
        let key = owned(self);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::DictInsert),
            arguments: vec![Argument::InOut(dict.clone()), Argument::Owned(key)],
            destination: Place::from(position),
            target: next,
            error: None,
        });
        self.assign(entry(dict.clone(), position, 1), Rvalue::Use(value), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// The local holding the position of `key`'s entry in the `dict` at `dict` of type `ty`,
    /// after a check that panics, naming the key, when it is missing.
    fn existing_entry(
        &mut self,
        dict: &Place,
        ty: Type<'db>,
        key: NodeId,
        node: NodeId,
    ) -> Option<Local> {
        let (key_type, _) = self.dict_types(ty, node)?;
        let key_place = self.borrowed_key(key_type, key);
        let position = self.lookup(dict, &key_place, node);
        let found = self.temporary(self.boolean_type(), node);
        let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
        self.assign(
            Place::from(found),
            Rvalue::Binary(
                BinaryOperator::GreaterEqual,
                Operand::Copy(Place::from(position)),
                zero,
            ),
            node,
        );
        let (ok, missing) = (self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(found)), (ok, missing), node);
        self.start(missing);
        let text = self.key_text(&key_place, key_type, node);
        self.terminate(
            TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(found)),
                check: if ty.set_item(self.db).is_some() {
                    Check::ElementPresent { element: text }
                } else {
                    Check::KeyPresent { key: text }
                },
                target: ok,
            },
            node,
        );
        self.start(ok);
        Some(position)
    }

    /// The local holding the position of `key`'s entry in the `dict` at `dict`, or -1.
    fn find(&mut self, dict: &Place, ty: Type<'db>, key: NodeId, node: NodeId) -> Option<Local> {
        let (key_type, _) = self.dict_types(ty, node)?;
        let key_place = self.borrowed_key(key_type, key);
        Some(self.lookup(dict, &key_place, node))
    }

    /// Calls [`Builtin::DictFind`] for the key at `key`, into a new `i64` local.
    fn lookup(&mut self, dict: &Place, key: &Place, node: NodeId) -> Local {
        let position = self.temporary(self.int_type(), node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::DictFind),
            arguments: vec![
                Argument::Borrow(dict.clone()),
                Argument::Borrow(key.clone()),
            ],
            destination: Place::from(position),
            target: next,
            error: None,
        });
        position
    }

    /// Writes the first position at or after `from` that holds an entry, or -1, into
    /// `position`.
    pub(crate) fn next_entry(
        &mut self,
        dict: &Place,
        position: Local,
        from: Operand<'db>,
        node: NodeId,
    ) {
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::DictNext),
            arguments: vec![Argument::Borrow(dict.clone()), Argument::Owned(from)],
            destination: Place::from(position),
            target: next,
            error: None,
        });
    }

    /// A `bool` operand saying whether the position in `position` is 0 or more: an entry was
    /// found.
    pub(crate) fn at_least_zero(&mut self, position: Local, node: NodeId) -> Operand<'db> {
        let flag = self.temporary(self.boolean_type(), node);
        let zero = Operand::Constant(Constant::integer(self.int_type(), 0));
        self.assign(
            Place::from(flag),
            Rvalue::Binary(
                BinaryOperator::GreaterEqual,
                Operand::Copy(Place::from(position)),
                zero,
            ),
            node,
        );
        Operand::Copy(Place::from(flag))
    }

    /// A place holding the key `key` as the key type, borrowed: the place it names when it has
    /// that type already, or a temporary holding it converted, as `counts[3]` on a
    /// `dict[i32, ...]` looks up an `i32` (decision 0035).
    fn borrowed_key(&mut self, key_type: Type<'db>, key: NodeId) -> Place {
        if self.ty(key) == key_type {
            return self.borrow(key);
        }
        let local = self.temporary(key_type, key);
        let operand = self.operand_as(key, key_type);
        self.assign(Place::from(local), Rvalue::Use(operand), key);
        Place::from(local)
    }

    /// A local owning the key `key`, converted to the key type of the `dict` type `ty`, to move
    /// into the table. It is dropped at the end of the statement unless it moved in.
    fn owned_key(&mut self, ty: Type<'db>, key: NodeId) -> Local {
        let key_type = self
            .dict_types(ty, key)
            .map_or_else(|| self.ty(key), |(key_type, _)| key_type);
        let local = self.temporary(key_type, key);
        let operand = self.operand_as(key, key_type);
        self.assign(Place::from(local), Rvalue::Use(operand), key);
        self.drop_later(local);
        local
    }

    /// A local owning a copy of the key `key` for `d[k] = v`, `setdefault` and a dict
    /// comprehension, which leave the key's variable usable, as in Python: a key read from a
    /// variable, a field or an element, or lent by a conditional, is copied, a `str` into a new
    /// string, and a key computed for the statement moves in as [`owned_key`](Self::owned_key)
    /// moves it. Keys are small, so the copy is cheap.
    fn stored_key(&mut self, ty: Type<'db>, key: NodeId) -> Local {
        let Some((key_type, _)) = self.dict_types(ty, key) else {
            return self.owned_key(ty, key);
        };
        if !self.is_kept(key) || !self.needs_drop(key_type) {
            return self.owned_key(ty, key);
        }
        let source = self.borrowed_key(key_type, key);
        let copy = self.key_copy(source, key_type, key);
        let local = self.temporary(key_type, key);
        self.assign(Place::from(local), Rvalue::Use(copy), key);
        self.drop_later(local);
        local
    }

    /// Whether something else still holds the value of the key `key` after it is stored: a
    /// variable, a field or an element it is read from, or the object that lends it in place.
    fn is_kept(&self, key: NodeId) -> bool {
        matches!(
            self.tree.kind(key),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
        ) || self.typed.lends_in_place(key)
    }

    /// A new copy of the key part at `source`, or of a value `get` or `setdefault` reads out, of
    /// type `ty`: a `str` is copied into a new string, a tuple part by part, a type parameter's
    /// value as each instance's type is, and a copy type bit for bit.
    fn key_copy(&mut self, source: Place, ty: Type<'db>, node: NodeId) -> Operand<'db> {
        match ty.kind(self.db) {
            TypeKind::Str => Operand::Move(self.copied(source, ty, node)),
            TypeKind::Parameter { .. } if self.needs_drop(ty) => {
                Operand::Move(self.built_copy_of(source, ty, node))
            }
            TypeKind::Tuple(items) => {
                let parts = (0u32..)
                    .zip(items.clone())
                    .map(|(field, item)| {
                        let part = source.clone().project(Projection::Field(field));
                        self.key_copy(part, item, node)
                    })
                    .collect();
                let tuple = self.temporary(ty, node);
                self.assign(Place::from(tuple), Rvalue::Aggregate(ty, parts), node);
                Operand::Move(Place::from(tuple))
            }
            _ => Operand::Copy(source),
        }
    }

    /// The value `value`, converted to `held`, as an operand that owns it. A value that owns
    /// memory is held in a temporary dropped at the end of the statement unless it moved.
    fn owned_value(&mut self, held: Type<'db>, value: NodeId) -> Operand<'db> {
        let operand = self.operand_as(value, held);
        if !self.needs_drop(held) {
            return operand;
        }
        let local = self.temporary(held, value);
        self.assign(Place::from(local), Rvalue::Use(operand), value);
        self.drop_later(local);
        Operand::Move(Place::from(local))
    }

    /// As [`Self::copied`], for an entry of any type with a copy: a list, a struct or another
    /// value that owns memory is copied whole, as `d.copy()` copies it.
    pub(crate) fn entry_copy(&mut self, source: Place, ty: Type<'db>, node: NodeId) -> Place {
        if self.is_copy(ty) || matches!(ty.kind(self.db), TypeKind::Str) {
            return self.copied(source, ty, node);
        }
        self.built_copy_of(source, ty, node)
    }

    /// A place holding a copy of the value at `source`, of type `ty`: the place itself for a
    /// copy type, which is copied when read, or a new `str` for a `str`.
    fn copied(&mut self, source: Place, ty: Type<'db>, node: NodeId) -> Place {
        if !matches!(ty.kind(self.db), TypeKind::Str) {
            return source;
        }
        let copy = self.temporary(ty, node);
        let piece = Piece::Value(source, FormatSpec::default());
        self.assign(Place::from(copy), Rvalue::Format(vec![piece]), node);
        Place::from(copy)
    }

    /// The key and value types of the `dict` type `ty`, or `None` after reporting a type that
    /// is not a `dict`.
    fn dict_types(&mut self, ty: Type<'db>, node: NodeId) -> Option<(Type<'db>, Type<'db>)> {
        let &TypeKind::Dict { key, value } = ty.kind(self.db) else {
            self.unsupported(node, "this dict");
            return None;
        };
        Some((key, value))
    }

    /// The type of the value at `place`: its local's type, through each step.
    fn place_type(&self, place: &Place) -> Type<'db> {
        let mut ty = self.local_type(place.local);
        for projection in &place.projections {
            ty = match (projection, ty.kind(self.db)) {
                (Projection::Field(field), TypeKind::Tuple(items)) => {
                    items.get(*field as usize).copied().unwrap_or(ty)
                }
                (Projection::Value, TypeKind::Optional(value)) => *value,
                _ => return ty,
            };
        }
        ty
    }
}

/// Field `field` (0 the key, 1 the value) of the entry at the position in `position` of the
/// `dict` at `dict`.
pub(super) fn entry(dict: Place, position: Local, field: u32) -> Place {
    dict.project(Projection::Index(vec![position]))
        .project(Projection::Field(field))
}
