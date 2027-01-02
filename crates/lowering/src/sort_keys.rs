//! `sorted(xs, key=f)` and `xs.sort(key=f)` (language reference, "Lists", roadmap 1.7.56).
//!
//! The key function is called once for each element, in order, and what it gives is kept in a
//! list, or in one list for each item when it gives a tuple. A short list, or one that is nearly
//! in order, is then sorted by comparing keys where they are (the `sort_in_order` module). For
//! any other the library's `sort_keys` file puts the elements' positions in the order of those
//! lists (decision 0038). Then `sorted`
//! copies the elements in that order into a new list, and `xs.sort` swaps them where they are,
//! which works for elements of any type, since none is copied. A key function that fails
//! leaves the list as it was, because nothing moves before every key is known.

use crate::builder::Builder;
use crate::frames::erase;
use crate::item_comparisons::Compared;
use crate::sort_in_order::Sorting;
use mir::{
    Argument, Builtin, Callee, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::NodeId;
use types::{Float, Integer, Primitive, Type, TypeDb, TypeKind};

/// The keys of a list's elements: a place in the key function's result, and the list that
/// holds what each call gave there.
struct Keys<'db> {
    /// The item of a tuple, as projections of the result; none for a result that is one value.
    path: Vec<Projection>,
    /// The type of the keys.
    ty: Type<'db>,
    /// The list of the keys, in the order of the elements.
    list: Place,
}

impl<'db> Keys<'db> {
    /// The list of the keys, to compare its elements.
    fn compared(&self, db: &'db dyn TypeDb) -> Compared<'db> {
        Compared {
            place: self.list.clone(),
            ty: Type::new(db, TypeKind::List(self.ty)),
        }
    }
}

impl<'db> Builder<'db> {
    /// `sorted(list, key=key)`, the call `node`, into `place`: a new list of a copy of each
    /// element, in the order of what `key` gives for it. The elements are those a slice copies,
    /// copy types and `str`s; a list of others is sorted in place, `xs.sort(key=key)`.
    ///
    /// Cost: one call of `key` for each element, O(n log n) comparisons and one copy of the list.
    pub(crate) fn sorted_by_key(
        &mut self,
        place: &Place,
        list: NodeId,
        key: Option<NodeId>,
        node: NodeId,
    ) {
        let ty = self.ty(list);
        if !self.copyable_elements(ty, "sorted", node) {
            return;
        }
        let source = self.borrow(list);
        let Some(order) = self.key_order((&source, ty), key, node) else {
            return;
        };
        self.assign(place.clone(), Rvalue::Aggregate(ty, Vec::new()), node);
        self.each_position(order, node, &mut |builder, _, from| {
            let from = source.clone().project(Projection::Index(vec![from]));
            builder.append_copy(place, from, ty, node);
        });
    }

    /// `xs.sort(key=key)`, the call `node`, on the list at `list` of type `ty`, its `None` result
    /// written into `place`: the elements swapped into the order of what `key` gives for each.
    ///
    /// Cost: one call of `key` for each element, O(n log n) comparisons and at most one swap for
    /// each element.
    pub(crate) fn sort_by_key(
        &mut self,
        place: &Place,
        (list, ty): (&Place, Type<'db>),
        key: Option<NodeId>,
        node: NodeId,
    ) {
        let Some(element) = self.list_element(ty, node) else {
            return;
        };
        let Some(order) = self.key_order((list, ty), key, node) else {
            return;
        };
        let positions = self.positions_type();
        let arguments = vec![Place::from(order)];
        let Some(swaps) = self.frame_call("sort_swaps", Vec::new(), arguments, positions, node)
        else {
            return;
        };
        self.drop_later(swaps);
        self.each_position(swaps, node, &mut |builder, at, other| {
            // The elements move by their bits, so each is still in the list once, and nothing
            // between the two writes can panic, which would drop one twice.
            let item = |index| list.clone().project(Projection::Index(vec![index]));
            let first = builder.held(element, Operand::Copy(item(at)), node);
            builder.assign(item(at), Rvalue::Use(Operand::Copy(item(other))), node);
            let first = Rvalue::Use(Operand::Copy(Place::from(first)));
            builder.assign(item(other), first, node);
        });
        let nothing = Constant {
            ty: Type::new(self.db, TypeKind::None),
            value: ConstantValue::None,
        };
        self.assign(place.clone(), Rvalue::Use(Operand::Constant(nothing)), node);
    }

    /// The `reverse=` flag of the call `node` of `sorted` or `list.sort`: `False` when left out.
    pub(crate) fn reversed_flag(&mut self, node: NodeId) -> Operand<'db> {
        let boolean = self.boolean_type();
        match self.keyword_of(node, "reverse") {
            Some(reverse) => self.operand_as(reverse, boolean),
            None => Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(false),
            }),
        }
    }

    /// The positions of the elements of the list at `list`, of type `ty`, in the order of what
    /// `key` gives for each, falling with `reverse=True` at the call `node`: an array of `i64`s,
    /// dropped when the statement ends. Equal keys keep their order either way. `None` after a
    /// report.
    fn key_order(
        &mut self,
        (list, ty): (&Place, Type<'db>),
        key: Option<NodeId>,
        node: NodeId,
    ) -> Option<Local> {
        let element = self.list_element(ty, node)?;
        let key_type = match key {
            Some(key) => self.key_type(key)?,
            None => element,
        };
        if !self.has_key_sort(key_type) {
            self.unsupported(node, "sorting by a value of this type");
            return None;
        }
        let boolean = self.boolean_type();
        let flag = self.reversed_flag(node);
        let reverse = self.held(boolean, flag, node);
        let length = self.length(list, ty, 0, node);
        let count = self.held(self.int_type(), length, node);
        let elements = Compared {
            place: list.clone(),
            ty,
        };
        let columns = match key {
            Some(_) => self.key_columns((&elements, element), (key, key_type), count, node),
            None => Vec::new(),
        };
        let keys = match key {
            Some(_) => columns
                .iter()
                .map(|keys| (keys.compared(self.db), keys.ty))
                .collect(),
            None => vec![(elements.clone(), element)],
        };
        let (positions, arguments) = (self.positions_type(), vec![Place::from(count)]);
        let order = self.frame_call("sort_start", Vec::new(), arguments, positions, node)?;
        self.drop_later(order);
        let sorting = Sorting {
            keys,
            count,
            reverse,
            order,
            node,
        };
        let done = self.new_block();
        self.sort_in_order(&sorting, done)?;
        self.enter();
        let columns = match key {
            Some(_) => columns,
            None => self.key_columns((&elements, element), (key, key_type), count, node),
        };
        // The last item first: each sort keeps the order of the one before among equal keys.
        for keys in columns.iter().rev() {
            let (function, type_arguments) = self.key_sort(keys.ty)?;
            let arguments = vec![keys.list.clone(), Place::from(order), Place::from(reverse)];
            let sorted = self.frame_call(function, type_arguments, arguments, positions, node)?;
            self.replace(Place::from(order), Operand::Move(Place::from(sorted)), node);
        }
        self.leave(node);
        self.terminate(TerminatorKind::Goto(done), node);
        self.start(done);
        Some(order)
    }

    /// The keys of the `count` elements of `list`, of type `element`: what `key` gives for each,
    /// of type `key_type`, or the elements themselves without one. A tuple gives a list of keys
    /// for each of its items. A list of single values without a `key` is its own list of keys.
    fn key_columns(
        &mut self,
        (list, element): (&Compared<'db>, Type<'db>),
        (key, key_type): (Option<NodeId>, Type<'db>),
        count: Local,
        node: NodeId,
    ) -> Vec<Keys<'db>> {
        if key.is_none() && !matches!(element.kind(self.db), TypeKind::Tuple(_)) {
            return vec![Keys {
                path: Vec::new(),
                ty: element,
                list: list.place.clone(),
            }];
        }
        let mut columns = Vec::new();
        self.key_lists((key_type, &mut Vec::new()), &mut columns, node);
        let callee = key.map(|key| self.called_function(key));
        let counted = Operand::Copy(Place::from(count));
        self.loop_nest(&[counted], &mut Vec::new(), node, &mut |builder, at| {
            let element = list.place.clone().project(Projection::Index(at.to_vec()));
            let Some(callee) = &callee else {
                return builder.append_keys(&columns, &element, false, node);
            };
            let given = Place::from(builder.temporary(key_type, node));
            builder.key_call(callee.clone(), element, given.clone(), node);
            builder.append_keys(&columns, &given, true, node);
        });
        columns
    }

    /// Adds one element's keys, the parts of the value at `from`, to the lists of `columns`:
    /// moved out of it when it is `owned`, else copied.
    fn append_keys(&mut self, columns: &[Keys<'db>], from: &Place, owned: bool, node: NodeId) {
        for keys in columns {
            let mut item = from.clone();
            item.projections.extend(keys.path.iter().cloned());
            let item = if owned {
                self.take(item, keys.ty)
            } else {
                self.element_copy(item, keys.ty, node)
            };
            let nothing = Type::new(self.db, TypeKind::None);
            let done = Place::from(self.temporary(nothing, node));
            let arguments = vec![Argument::InOut(keys.list.clone()), Argument::Owned(item)];
            self.builtin_call(Builtin::Append, arguments, done, node);
        }
    }

    /// What the key function `key` gives, without the errors it can fail with. `None` after
    /// reporting a value that is not a function.
    pub(crate) fn key_type(&mut self, key: NodeId) -> Option<Type<'db>> {
        let callable = match self.ty(key).kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => self.ty(key),
        };
        let TypeKind::Callable { returns, .. } = callable.kind(self.db) else {
            self.unsupported(key, "this `key=`");
            return None;
        };
        let given = match returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => *returns,
        };
        // The quantities of one sort share one unit, so their numbers order them.
        Some(erase(self.db, given))
    }

    /// Adds to `columns` an empty list for the keys of type `ty` at `path` in what the key
    /// function gives, or one for each item of a tuple, however deep.
    fn key_lists(
        &mut self,
        (ty, path): (Type<'db>, &mut Vec<Projection>),
        columns: &mut Vec<Keys<'db>>,
        node: NodeId,
    ) {
        if let TypeKind::Tuple(items) = ty.kind(self.db) {
            for (position, &item) in (0_u32..).zip(items) {
                path.push(Projection::Field(position));
                self.key_lists((item, path), columns, node);
                path.pop();
            }
            return;
        }
        let of = Type::new(self.db, TypeKind::List(ty));
        let list = self.temporary(of, node);
        self.assign(Place::from(list), Rvalue::Aggregate(of, Vec::new()), node);
        self.drop_later(list);
        columns.push(Keys {
            path: path.clone(),
            ty,
            list: Place::from(list),
        });
    }

    /// Calls the key function `callee` with the borrowed `element`, its result written into
    /// `given`. An error it fails with goes where one of the call `node` goes.
    pub(crate) fn key_call(
        &mut self,
        callee: Operand<'db>,
        element: Place,
        given: Place,
        node: NodeId,
    ) {
        let errors = self.typed.errors(node).to_vec();
        let edge = self.error_edge(&errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Value(callee),
                arguments: vec![Argument::Borrow(element)],
                destination: given,
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, &errors, node);
        }
        self.start(next);
    }

    /// Whether the values of type `ty`, or each item of a tuple of that type, have an order a sort
    /// is built for.
    fn has_key_sort(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(items) => items.iter().all(|&item| self.has_key_sort(item)),
            _ => self.key_sort(ty).is_some(),
        }
    }

    /// The function of the library's `sort_keys` file that sorts by keys of type `ty`, and its
    /// type arguments; `None` for a type that has no order.
    fn key_sort(&self, ty: Type<'db>) -> Option<(&'static str, Vec<Type<'db>>)> {
        match ty.kind(self.db) {
            TypeKind::Str => Some(("order_texts", Vec::new())),
            TypeKind::Primitive(primitive) => match primitive {
                Primitive::Bool => Some(("order_flags", Vec::new())),
                Primitive::Integer(Integer::I64) => Some(("order_integers", Vec::new())),
                Primitive::Float(Float::F64) => Some(("order_floats", Vec::new())),
                Primitive::Complex(_) => None,
                _ => Some(("order_numbers", vec![ty])),
            },
            _ => None,
        }
    }

    /// Runs `each` with every index of the array `positions`, from the first, and a local that
    /// holds the position there.
    fn each_position(
        &mut self,
        positions: Local,
        node: NodeId,
        each: &mut dyn FnMut(&mut Self, Local, Local),
    ) {
        let (int, array) = (self.int_type(), self.positions_type());
        let count = self.length(&Place::from(positions), array, 0, node);
        self.loop_nest(&[count], &mut Vec::new(), node, &mut |builder, at| {
            let from = Place::from(positions).project(Projection::Index(at.to_vec()));
            let position = builder.held(int, Operand::Copy(from), node);
            each(builder, at[0], position);
        });
    }
}
