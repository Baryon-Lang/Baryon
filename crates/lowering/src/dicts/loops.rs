//! `for` loops over a `dict`, `d.keys()`, `d.values()` or `d.items()`, in insertion order.

use crate::builder::Builder;
use crate::loops::Pass;
use database::library_module;
use mir::{BinaryOperator, Constant, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `iterator` is a `dict`, or `d.keys()`, `d.values()` or `d.items()`, which a
    /// `for` loop goes over with [`dict_loop`](Self::dict_loop).
    pub(crate) fn is_dict_loop(&self, iterator: NodeId) -> bool {
        self.dict_view(iterator).is_some()
    }

    /// `for target in d`, or over `d.keys()`, `d.values()` or `d.items()`: steps through the
    /// entries in insertion order with [`Builtin::DictNext`](mir::Builtin::DictNext), binding
    /// `target` to the key, the value or the `(key, value)` entry each pass, and runs `pass`.
    /// The `dict` is borrowed for the whole loop, so the body cannot change it (the checker's
    /// loop rule), and the positions stay valid.
    ///
    /// A key or value of a copy type is copied into the variable; one that is not copied, such
    /// as a `str` or a `list`, is borrowed in place, as a list loop's element is (the
    /// `collections` module), so the loop never copies or drops what the table holds.
    pub(crate) fn dict_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        let bind = &mut |builder: &mut Self, place, element| {
            builder.bind_element(target, place, element);
        };
        self.dict_entries(statement, iterator, bind, pass);
    }

    /// A loop for `statement` over the `dict` or view `iterator`: each pass runs `bind` with the
    /// place of the key, the value or the entry, and its type, then `pass`.
    pub(crate) fn dict_entries(
        &mut self,
        statement: NodeId,
        iterator: NodeId,
        bind: &mut dyn FnMut(&mut Self, Place, Type<'db>),
        pass: Pass<'_, 'db>,
    ) {
        let Some((dict, part)) = self.dict_view(iterator) else {
            return;
        };
        let Some(ty) = self.dict_within(self.ty(dict)) else {
            return;
        };
        let Some((key, value)) = self.dict_types(ty, iterator) else {
            return;
        };
        let element = match part {
            View::Keys => key,
            View::Values => value,
            View::Items => Type::new(self.db, TypeKind::Tuple(vec![key, value])),
        };
        let base = self.dict_place(dict);
        let int = self.int_type();
        let position = self.temporary(int, iterator);
        self.next_entry(
            &base,
            position,
            Operand::Constant(Constant::integer(int, 0)),
            iterator,
        );
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(header);
        let (body, next, end) = (self.new_block(), self.new_block(), self.new_block());
        let more = self.at_least_zero(position, iterator);
        self.branch(more, (body, end), iterator);
        self.start(body);
        let pair = base.clone().project(Projection::Index(vec![position]));
        let place = match part {
            View::Keys => pair.project(Projection::Field(0)),
            View::Values => pair.project(Projection::Field(1)),
            View::Items => pair,
        };
        let aliases = self.aliases.clone();
        bind(self, place, element);
        pass(self, next, end);
        self.aliases = aliases;
        self.start(next);
        let after = Rvalue::Binary(
            BinaryOperator::Add,
            Operand::Copy(Place::from(position)),
            Operand::Constant(Constant::integer(int, 1)),
        );
        let from = self.temporary(int, iterator);
        self.assign(Place::from(from), after, iterator);
        self.next_entry(&base, position, Operand::Copy(Place::from(from)), iterator);
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(end);
    }

    /// The `dict` inside a value of type `ty`: the first field of the library's `defaultdict` and
    /// `Counter`, or `ty` itself for a `dict`. `None` for any other type.
    pub(crate) fn dict_within(&self, ty: Type<'db>) -> Option<Type<'db>> {
        let nominal = match ty.kind(self.db) {
            TypeKind::Dict { .. } => return Some(ty),
            TypeKind::Struct(nominal) => nominal,
            _ => return None,
        };
        let source = nominal.file.source(self.db);
        if library_module(source.name()) != Some("collections") {
            return None;
        }
        let tree = self.db.parse(nominal.file).tree();
        let class = tree.text(nominal.name, source.text());
        let (key, value) = match nominal.arguments[..] {
            [key, value] if class == "defaultdict" => (key, value),
            [key] if class == "Counter" => (key, self.int_type()),
            _ => return None,
        };
        Some(Type::new(self.db, TypeKind::Dict { key, value }))
    }

    /// The place of the `dict` inside the value `node`, borrowed, as
    /// [`dict_within`](Self::dict_within) finds it.
    pub(crate) fn dict_place(&mut self, node: NodeId) -> Place {
        let holder = self.borrow(node);
        match self.ty(node).kind(self.db) {
            TypeKind::Struct(_) => holder.project(Projection::Field(0)),
            _ => holder,
        }
    }

    /// The `dict` that `node`, a call of `keys`, `values` or `items`, looks into; `None` for any
    /// other expression.
    pub(crate) fn viewed_dict(&self, node: NodeId) -> Option<NodeId> {
        let (dict, _) = self.dict_view(node)?;
        (dict != node).then_some(dict)
    }

    /// The `dict` and the part a `for` loop over `iterator` reads: a `dict` itself gives its
    /// keys; `d.keys()`, `d.values()` and `d.items()` their part.
    fn dict_view(&self, iterator: NodeId) -> Option<(NodeId, View)> {
        let is_dict = |node: NodeId| matches!(self.ty(node).kind(self.db), TypeKind::Dict { .. });
        if is_dict(iterator) {
            return Some((iterator, View::Keys));
        }
        if self.tree.kind(iterator) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(iterator, Role::Function)?;
        let dict = self.tree.child(function, Role::Value)?;
        let attribute = self.tree.child(function, Role::Attribute)?;
        if self.tree.kind(function) != SyntaxKind::Attribute
            || self.dict_within(self.ty(dict)).is_none()
        {
            return None;
        }
        let view = match self.text_of(attribute) {
            "keys" => View::Keys,
            "values" => View::Values,
            "items" => View::Items,
            _ => return None,
        };
        Some((dict, view))
    }
}

/// Which part of each entry a loop over a `dict` reads.
#[derive(Clone, Copy)]
enum View {
    /// The keys: `for k in d` and `for k in d.keys()`.
    Keys,
    /// The values: `for v in d.values()`.
    Values,
    /// Both, as a pair: `for k, v in d.items()`.
    Items,
}
