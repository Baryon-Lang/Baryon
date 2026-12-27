//! Arrays (language reference, "Arrays"): indexing with bounds checks, whole-array arithmetic as
//! one [`Elementwise`] tree, `a.shape`, `a.size` and `len(a)`, and creating arrays with `zeros`,
//! `ones` and `fill`.

use crate::builder::Builder;
use crate::evaluation_order::Evaluated;
use crate::operators::{arithmetic, comparison};
use mir::{
    BinaryOperator, Check, Constant, ConstantValue, Elementwise, Local, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Shape, Type, TypeKind};

/// How the lengths of an array's dimensions are known.
enum Lengths<'a> {
    /// An `Array`: read at run time from the array.
    Runtime,
    /// A `Fixed` array: from its type.
    Fixed(&'a Shape),
}

impl<'db> Builder<'db> {
    /// The element `a[i, j]` names, after a bounds check of each index unless the program wrote
    /// `a.unchecked[i, j]` (decision 0010). A negative literal counts from the end. Indexing a
    /// tuple with a constant names the item. A subscript with a slice or a `None`, or with fewer
    /// indices than the array has dimensions, names a view (the `slices` module).
    pub(crate) fn subscript(&mut self, node: NodeId) -> Option<Place> {
        if self.is_class_element(node) {
            return self.class_element(node);
        }
        let (value, index) = (
            self.tree.child(node, Role::Value)?,
            self.tree.child(node, Role::Index)?,
        );
        let (value, indices) = self.joined_indices(value, self.index_parts(index));
        let (array, unchecked) = match self.unchecked_base(value) {
            Some(array) => (array, true),
            None => (value, false),
        };
        let fewer =
            self.is_array(self.ty(array)) && indices.len() < self.rank(self.ty(array)) as usize;
        if fewer
            || indices
                .iter()
                .any(|&index| self.tree.kind(index) == SyntaxKind::None || self.takes_range(index))
        {
            // `v.unchecked[0:2]` views `v`: viewed as written, `.unchecked` was read as a
            // field (roadmap 1.9.1015).
            return self.view(node, (array, unchecked), &indices);
        }
        if self.is_text_array(value) {
            let base = self.borrow(value);
            let length = self.text_array_length(&base, node);
            let position = self.index_within(Some(length), 0, index, false);
            return Some(self.text_array_element(&base, position, node));
        }
        if self.optional_array_element(value).is_some() {
            return self.optional_array_read(value, index, node);
        }
        let base_type = self.ty(array);
        match base_type.kind(self.db) {
            TypeKind::Dict { .. } => self.dict_value(node),
            TypeKind::Tuple(items) => {
                let Some(position) = self.constant_integer(index) else {
                    self.unsupported(node, "tuple indices that are not constants");
                    return None;
                };
                let length = i128::try_from(items.len()).ok()?; // `t[-1]` is the last (1.9.442).
                let field = u32::try_from(position + length * i128::from(position < 0)).ok()?;
                Some(self.borrow(value).project(Projection::Field(field)))
            }
            TypeKind::Array { .. }
            | TypeKind::DeviceArray { .. }
            | TypeKind::Fixed { .. }
            | TypeKind::List(_) => {
                let base = self.borrow(array);
                let mut locals = Vec::with_capacity(indices.len());
                for (dimension, index) in indices.into_iter().enumerate() {
                    let dimension = u32::try_from(dimension).ok()?;
                    locals.push(self.index(&base, base_type, dimension, index, unchecked));
                }
                Some(base.project(Projection::Index(locals)))
            }
            TypeKind::Parameter { .. } => Some(self.state_element(array, index, unchecked, node)),
            _ => {
                self.unsupported(node, "indexing strings");
                None
            }
        }
    }

    /// The array `a` in `a.unchecked`, when `value` is that attribute.
    pub(crate) fn unchecked_base(&self, value: NodeId) -> Option<NodeId> {
        let attribute = self.tree.child(value, Role::Attribute)?;
        (self.tree.kind(value) == SyntaxKind::Attribute && self.text_of(attribute) == "unchecked")
            .then(|| self.tree.child(value, Role::Value))
            .flatten()
    }

    /// The `i64` local holding `index`, the index into dimension `dimension` of the array at
    /// `array` of type `ty`, checked to be in range unless `unchecked`.
    pub(crate) fn index(
        &mut self,
        array: &Place,
        ty: Type<'db>,
        dimension: u32,
        index: NodeId,
        unchecked: bool,
    ) -> Local {
        let from_end = self.negative_literal(index);
        // An unchecked index that counts from the start needs no length.
        let length =
            (!unchecked || from_end.is_some()).then(|| self.length(array, ty, dimension, index));
        self.index_within(length, dimension, index, unchecked)
    }

    /// The `i64` local holding `index`, an index into dimension `dimension` of something of
    /// length `length`, an array or a `str`, checked to be in range unless `unchecked`. A
    /// negative literal counts back from the length. `length` is `None` only for an unchecked
    /// index that does not count from the end, which needs none.
    pub(crate) fn index_within(
        &mut self,
        length: Option<Operand<'db>>,
        dimension: u32,
        index: NodeId,
        unchecked: bool,
    ) -> Local {
        let int = self.int_type();
        let from_end = self.negative_literal(index);
        let local = self.temporary(int, index);
        let value = match (from_end, &length) {
            (Some(from_end), Some(Operand::Constant(constant))) => {
                let ConstantValue::Integer(length) = constant.value else {
                    return local;
                };
                Rvalue::Use(Operand::Constant(Constant::integer(int, length - from_end)))
            }
            (Some(from_end), Some(length)) => Rvalue::Binary(
                BinaryOperator::Subtract,
                length.clone(),
                Operand::Constant(Constant::integer(int, from_end)),
            ),
            _ => Rvalue::Use(self.operand_as(index, int)),
        };
        self.assign(Place::from(local), value, index);
        let Some(length) = length.filter(|_| !unchecked) else {
            return local;
        };
        // An index known when compiling, into a `Fixed` array of a length known too, needs no
        // check when it is in range; one out of range keeps its check, so no path the checker
        // misses writes past the array (roadmap 1.9.878).
        if let Operand::Constant(constant) = &length
            && let ConstantValue::Integer(count) = constant.value
        {
            let resolved = match from_end {
                Some(from_end) => Some(count - from_end),
                None => self.constant_integer(index),
            };
            if resolved.is_some_and(|at| (0..count).contains(&at)) {
                return local;
            }
        }
        let boolean = self.boolean_type();
        let (above, below, inside) = (
            self.temporary(boolean, index),
            self.temporary(boolean, index),
            self.temporary(boolean, index),
        );
        let zero = Operand::Constant(Constant::integer(int, 0));
        let copy = Operand::Copy(Place::from(local));
        self.assign(
            Place::from(above),
            Rvalue::Binary(BinaryOperator::GreaterEqual, copy.clone(), zero),
            index,
        );
        self.assign(
            Place::from(below),
            Rvalue::Binary(BinaryOperator::Less, copy.clone(), length.clone()),
            index,
        );
        self.assign(
            Place::from(inside),
            Rvalue::Binary(
                BinaryOperator::BitAnd,
                Operand::Copy(Place::from(above)),
                Operand::Copy(Place::from(below)),
            ),
            index,
        );
        self.then(index, |target| TerminatorKind::Assert {
            condition: Operand::Copy(Place::from(inside)),
            check: Check::IndexInBounds {
                dimension,
                index: copy,
                length,
            },
            target,
        });
        local
    }

    /// The length of dimension `dimension` of the array at `array` of type `ty`, as an `i64`
    /// operand: a constant for a `Fixed` array, read into a temporary for an `Array`.
    pub(crate) fn length(
        &mut self,
        array: &Place,
        ty: Type<'db>,
        dimension: u32,
        node: NodeId,
    ) -> Operand<'db> {
        if let Some(Lengths::Fixed(shape)) = self.lengths(ty) {
            let length = shape.lengths()[dimension as usize];
            return Operand::Constant(Constant::integer(self.int_type(), i128::from(length)));
        }
        let local = self.temporary(self.int_type(), node);
        self.assign(
            Place::from(local),
            Rvalue::Length(array.clone(), dimension),
            node,
        );
        Operand::Copy(Place::from(local))
    }

    /// How the lengths of an array of type `ty` are known; `None` when it is not an array.
    fn lengths(&self, ty: Type<'db>) -> Option<Lengths<'db>> {
        match ty.kind(self.db) {
            TypeKind::Array { .. } => Some(Lengths::Runtime),
            TypeKind::Fixed { shape, .. } => Some(Lengths::Fixed(shape)),
            _ => None,
        }
    }

    /// The `k` of an index that is the constant `-k`, which counts back from the end: a
    /// literal `-1`, a `Final` constant, or `+`, `-` and `*` over them, as the checker counts
    /// it (roadmap 1.9.1014, Neon's issue #1387). `-0` is 0, as in Python, the first element:
    /// it gives `None`, so callers index from the start rather than at the length, one past the
    /// end (roadmap 1.9.1012, Neon's issue #1385).
    pub(crate) fn negative_literal(&self, node: NodeId) -> Option<i128> {
        // `-MIN` is past `i64`, so the index `MIN` is left to the bounds check (roadmap
        // 1.9.1189, Neon's issue #1639).
        self.constant_integer(node)
            .filter(|&value| value < 0)
            .and_then(i128::checked_neg)
            .filter(|&value| i64::try_from(value).is_ok())
    }

    /// The number of dimensions of an array type, or 0 for anything else.
    pub(crate) fn rank(&self, ty: Type<'db>) -> u32 {
        match ty.kind(self.db) {
            TypeKind::Array { rank, .. } | TypeKind::DeviceArray { rank, .. } => *rank,
            TypeKind::Fixed { shape, .. } => u32::try_from(shape.rank()).unwrap_or(0),
            _ => 0,
        }
    }

    /// The element type of an array type, or the type itself for a scalar.
    pub(crate) fn element(&self, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => *element,
            _ => ty,
        }
    }

    /// Whether `ty` is an `Array` or a `Fixed` array.
    pub(crate) fn is_array(&self, ty: Type<'db>) -> bool {
        self.lengths(ty).is_some()
    }

    /// A whole-array expression, `a + b * k`, into `place` as one [`Elementwise`] tree, which
    /// array expansion turns into a loop nest after fusion has seen it (decision 0018).
    /// The matrix product `a @ b` is not element by element; it builds its own loop nest (the
    /// `matrix` module), and is a leaf when it appears inside a larger expression.
    pub(crate) fn elementwise(&mut self, place: Place, node: NodeId) {
        if self.is_matrix_product(node) {
            return self.matrix_product(place, node);
        }
        if self.is_text_comparison(node) {
            return self.text_array_comparison(place, node);
        }
        if self.is_dated_operation(node) {
            return self.dated_operation(place, node);
        }
        if let Some(list) = self.listed_quantity(node) {
            return self.quantity_from_list(&place, list, node);
        }
        let element = self.element(self.ty(node));
        if let Some(tree) = self.tree_of(node, element) {
            self.assign(place, Rvalue::Elementwise(Box::new(tree)), node);
        }
    }

    /// The [`Elementwise`] tree of `node`: operators whose result is an array become nodes,
    /// arrays and scalars leaves. A scalar converts to `element`, the element type of the
    /// operator it is an operand of. Each operator node works in its own element type, and a
    /// comparison is a node whose sides have their own element type, not `bool`.
    pub(crate) fn tree_of(&mut self, node: NodeId, element: Type<'db>) -> Option<Elementwise<'db>> {
        if let Some(step) = self.unit_step(node) {
            return self.unit_tree(node, element, step);
        }
        let ty = self.ty(node);
        // Computed early, to keep the source's order: read from there, not computed again.
        if self.is_array(ty) && matches!(self.evaluated.get(&node), Some(Evaluated::Value(_))) {
            return Some(Elementwise::Leaf(self.array_leaf(node)));
        }
        let child = |role| self.tree.child(node, role);
        // An operator on a struct, or a comparison of one, is a call of its method (decision
        // 0081): a leaf. One on an array of dates is a call too.
        let kind = match self.tree.kind(node) {
            _ if self.is_operator_call(node)
                || self.is_struct_comparison(node)
                || self.is_dated_operation(node) =>
            {
                SyntaxKind::Call
            }
            kind => kind,
        };
        match kind {
            // `[1, 2] * u.deg` is built whole, so it is a leaf.
            _ if self.listed_quantity(node).is_some() => {
                Some(Elementwise::Leaf(self.array_leaf(node)))
            }
            SyntaxKind::BinaryOperation if self.is_array(ty) && !self.is_matrix_product(node) => {
                let syntax = self.tree.node(node).operator();
                // `**` is one operation on each pair of elements (roadmap 1.9.58).
                let power = (syntax == Operator::Power).then_some(BinaryOperator::Power);
                let Some(operator) = arithmetic(syntax).or(power) else {
                    self.unsupported(node, &format!("`{}` on arrays", syntax.symbol()));
                    return None;
                };
                // Each operator works in its own element type: the integer part of a float
                // expression, `half + (big - k)`, is computed in integers, as `NumPy` does
                // (roadmap 1.9.472, issue #1626). Before, it took the outer float type, so
                // `big - k` lost bits, `c % 2` was a float remainder and `5 // zero` gave `inf`.
                let own = self.element(ty);
                if self.refused_vectors(own, node) {
                    return None;
                }
                let (left, right) = (child(Role::Left)?, child(Role::Right)?);
                let left = self.tree_of(left, own)?;
                let right = self.right_tree(operator, right, own)?;
                Some(Elementwise::Binary(
                    operator,
                    Box::new(left),
                    Box::new(right),
                ))
            }
            SyntaxKind::UnaryOperation if self.is_array(ty) && self.is_array_unary(node) => {
                self.unary_tree(node, self.element(ty))
            }
            SyntaxKind::Compare if self.is_array(ty) && !self.is_text_comparison(node) => {
                self.comparison_tree(node)
            }
            SyntaxKind::Call | SyntaxKind::Attribute if self.is_element_call(node) => {
                self.element_call_tree(node)
            }
            _ if self.is_array(ty) => Some(Elementwise::Leaf(self.array_leaf(node))),
            _ => Some(Elementwise::Leaf(self.operand_as(node, element))),
        }
    }

    /// The [`Elementwise`] tree of `a > b`, a comparison with an array on either side, which
    /// gives an array of `bool`s (roadmap 3.13.1). Each side is a tree of its own element type,
    /// and a side that is a single value converts to the type the two sides' elements meet in,
    /// so `counts > 1.5` compares as floats. The checker allows one comparison, not a chain.
    fn comparison_tree(&mut self, node: NodeId) -> Option<Elementwise<'db>> {
        let comparator = self.tree.children_with(node, Role::Item).next()?;
        let syntax = self.tree.node(comparator).operator();
        let Some(operator) = comparison(syntax) else {
            self.unsupported(node, &format!("`{}` on arrays", syntax.symbol()));
            return None;
        };
        let left = self.tree.child(node, Role::Left)?;
        let right = self.tree.child(comparator, Role::Right)?;
        let element = |builder: &Self, side: NodeId| {
            let ty = builder.ty(side);
            if builder.is_array(ty) {
                builder.element(ty)
            } else {
                ty
            }
        };
        let (left_element, right_element) = (element(self, left), element(self, right));
        if self.refused_vectors(left_element, node) || self.refused_vectors(right_element, node) {
            return None;
        }
        let common = self.comparison_type(left_element, right_element);
        let side = |builder: &mut Self, side: NodeId, own: Type<'db>| {
            if builder.is_array(builder.ty(side)) {
                builder.tree_of(side, own)
            } else {
                Some(Elementwise::Leaf(builder.operand_as(side, common)))
            }
        };
        let left = side(self, left, left_element)?;
        let right = side(self, right, right_element)?;
        Some(Elementwise::Binary(
            operator,
            Box::new(left),
            Box::new(right),
        ))
    }

    /// Whether `node` reads `a.shape`, one of its entries `a.shape[k]`, `a.size` or
    /// `a.ndim` of an array `a`, on the host or on a GPU. None of them is a place: each is
    /// computed from the lengths, or from the type.
    pub(crate) fn is_array_attribute(&self, node: NodeId) -> bool {
        if self.tree.kind(node) == SyntaxKind::Subscript {
            // `a.shape[i]` and `a.shape[1:]` read the tuple itself (the `items_of_tuples` module).
            let constant = self
                .tree
                .child(node, Role::Index)
                .is_some_and(|index| self.constant_integer(index).is_some());
            return constant
                && self.tree.child(node, Role::Value).is_some_and(|value| {
                    self.is_array_attribute(value)
                        && self
                            .tree
                            .child(value, Role::Attribute)
                            .is_some_and(|name| self.text_of(name) == "shape")
                });
        }
        self.tree.kind(node) == SyntaxKind::Attribute
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.dimensions(value) > 0)
            && self
                .tree
                .child(node, Role::Attribute)
                .is_some_and(|name| matches!(self.text_of(name), "shape" | "size" | "ndim"))
    }

    /// `a.shape`, the tuple of the lengths, `a.shape[k]`, one length, `a.size`, their
    /// product, or `a.ndim`, how many there are, into `place`.
    pub(crate) fn array_attribute(&mut self, place: Place, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Subscript {
            return self.shape_entry(place, node);
        }
        let (Some(value), Some(name)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Attribute),
        ) else {
            return;
        };
        let ty = self.ty(value);
        if self.text_of(name) == "ndim" {
            self.borrow(value);
            let rank = Constant::integer(self.int_type(), i128::from(self.dimensions(value)));
            return self.assign(place, Rvalue::Use(Operand::Constant(rank)), node);
        }
        let lengths = if self.is_plain_array(value) {
            let array = self.borrow(value);
            (0..self.rank(ty))
                .map(|dimension| self.length(&array, ty, dimension, node))
                .collect()
        } else {
            vec![self.counted(value, node)]
        };
        if self.text_of(name) == "shape" {
            return self.assign(place, Rvalue::Aggregate(self.ty(node), lengths), node);
        }
        let mut lengths = lengths.into_iter();
        let Some(first) = lengths.next() else {
            return;
        };
        self.assign(place.clone(), Rvalue::Use(first), node);
        for length in lengths {
            self.assign(
                place.clone(),
                Rvalue::Binary(
                    BinaryOperator::Multiply,
                    Operand::Copy(place.clone()),
                    length,
                ),
                node,
            );
        }
    }

    /// `a.shape[k]`, the length of dimension `k`, into `place`. The checker requires `k` to be
    /// a constant in range; a negative one counts from the end, a negative `Final` too (roadmap
    /// 1.9.1013, Neon's issue #1386, which left `place` unwritten).
    fn shape_entry(&mut self, place: Place, node: NodeId) {
        let (Some(shape), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        let Some(value) = self.tree.child(shape, Role::Value) else {
            return;
        };
        let ty = self.ty(value);
        let rank = i128::from(self.dimensions(value));
        let Some(position) = self.constant_integer(index) else {
            return self.unsupported(node, "`shape` indices that are not constants");
        };
        let dimension = position + rank * i128::from(position < 0);
        let Some(dimension) = u32::try_from(dimension).ok().filter(|_| dimension < rank) else {
            return self.unsupported(node, "`shape` indices out of range");
        };
        if !self.is_plain_array(value) {
            return self.len(place, value, node);
        }
        let array = self.borrow(value);
        let length = self.length(&array, ty, dimension, node);
        self.assign(place, Rvalue::Use(length), node);
    }

    /// Whether the array `value` holds its lengths itself, as every array does but one of
    /// `str` and one with missing values, whose one length [`Self::len`] works out.
    fn is_plain_array(&self, value: NodeId) -> bool {
        !self.is_text_array(value) && self.optional_array_element(value).is_none()
    }

    /// The number of dimensions of the array `value`, one for an array of `str` or one with
    /// missing values, or 0 when it is not an array.
    fn dimensions(&self, value: NodeId) -> u32 {
        if self.is_plain_array(value) {
            self.rank(self.ty(value))
        } else {
            1
        }
    }

    /// `len(value)` in a temporary.
    fn counted(&mut self, value: NodeId, node: NodeId) -> Operand<'db> {
        let count = self.temporary(self.int_type(), node);
        self.len(Place::from(count), value, node);
        Operand::Copy(Place::from(count))
    }

    /// `len(a)`: the length of an array's first dimension, a list's number of elements, or a
    /// `str`'s number of characters, into `place`.
    pub(crate) fn len(&mut self, place: Place, argument: NodeId, node: NodeId) {
        let ty = self.ty(argument);
        if matches!(ty.kind(self.db), TypeKind::Str) {
            return self.text_length(place, argument, node);
        }
        if self.frame_columns(argument).is_some() {
            let rows = self.frame_length(argument, node);
            return self.assign(place, Rvalue::Use(rows), node);
        }
        if self.is_text_array(argument) {
            let array = self.borrow(argument);
            let length = self.text_array_length(&array, node);
            return self.assign(place, Rvalue::Use(length), node);
        }
        if self.optional_array_element(argument).is_some() {
            return self.optional_array_len(place, argument, node);
        }
        // The checker's own type: a frame or a unit's value is a tuple only from here on.
        let written = self.typed.expression(argument).map(|ty| ty.kind(self.db));
        if let Some(TypeKind::Tuple(items)) = written {
            return self.tuple_length(place, items.len(), argument, node);
        }
        if !self.has_length(ty) {
            return self.unsupported(node, "`len` of this type");
        }
        let array = self.borrow(argument);
        let length = self.length(&array, ty, 0, node);
        self.assign(place, Rvalue::Use(length), node);
    }
}
