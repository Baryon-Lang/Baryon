//! `Array(values)`: an array with the elements of a list.
//!
//! A list of a copy type gives a rank-1 `Array`, a list of `str` a text array (decision 0045),
//! and a list whose items may be `None` an array with missing values.
//!
//! `Array([[1.0, 2.0], [3.0, 4.0]])` gives an array of rank 2 or more from nested list
//! displays (roadmap 1.14.10), as `NumPy` users write `np.array([[...], [...]])`. The rank
//! is the depth of the nesting and the shape is read from the literal, so the example is an
//! `Array[f64, 2]` of shape `(2, 2)`. The elements follow the rules of a rank-1
//! `Array(values)`: their type is the list display's, or the one the context needs, so
//! `a: Array[f64, 2] = Array([[1, 2], [3, 4]])` holds floats.
//!
//! Every list at one depth must have the same length. Where the lists are written out, a
//! ragged literal is a compile error here, where `NumPy` raises `ValueError` when the program
//! runs. A list of lists held in a variable, `Array(rows)` with `rows: list[list[f64]]`, or a
//! display with such a list inside it, gives an array of the same rank (roadmap 1.14.14);
//! lowering checks its lengths when the program runs and panics on a ragged one.
//!
//! Whole numbers written beside floats are floats, in any order, as in `NumPy`:
//! `Array([1, 2.5])` and `Array([[1, 2.5], [3, 4]])` hold `f64`s (roadmap 1.14.59). Only number
//! literals mix: a whole-number variable beside a float is an error, as is a literal that an
//! `f64` cannot hold exactly.
//!
//! A tuple written out, at any depth, is read as the list of its items, as `NumPy` reads
//! `np.array([(1.5, 2, 3), (4, 5, 6)])`, and a list or tuple of arrays written out,
//! `Array((a, b))`, is `Array.stack` of them (roadmap 1.14.32).

use crate::body::Body;
use crate::body::calls::Arguments;
use crate::body::relations;
use crate::forms::is_copy;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Float, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `Array(values)`: a rank-1 array with the elements of a list, or an array of rank 2 or
    /// more from nested list displays.
    pub(in crate::body) fn array_from_list(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if let Some(refused) = self.keyword_builtin(node, "Array", arguments) {
            return refused;
        }
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { element, rank: 1 }) => {
                Some(Type::new(self.db, TypeKind::List(*element)))
            }
            Some(TypeKind::TextArray) => {
                let text = Type::new(self.db, TypeKind::Str);
                Some(Type::new(self.db, TypeKind::List(text)))
            }
            Some(TypeKind::OptionalArray(element)) => {
                let item = Type::new(self.db, TypeKind::Optional(*element));
                Some(Type::new(self.db, TypeKind::List(item)))
            }
            _ => None,
        };
        let [values] = arguments.positional.as_slice() else {
            self.untyped(arguments);
            let hint = self.one_list_note(&arguments.positional);
            return self.lowerer.error(
                node,
                "`Array(...)` takes one list",
                "wrong arguments",
                Some(&hint),
            );
        };
        self.list_tuples(*values);
        let expected = expected.filter(|&ty| !self.has_fewer_axes(*values, ty));
        if self.displays_arrays(*values) {
            return self.array_joined(node, "stack", arguments);
        }
        if self.is_nested_array(*values, expected) {
            return self.nested_array(*values, expected);
        }
        let wanted = wanted.or_else(|| self.mixed_floats(*values));
        let found = self.expression(*values, wanted);
        if let Some(joined) = self.held_arrays_type("stack", found, None) {
            return joined;
        }
        match found.kind(self.db) {
            TypeKind::List(element) if is_copy(self.db, *element) => Type::new(
                self.db,
                TypeKind::Array {
                    element: *element,
                    rank: 1,
                },
            ),
            // A list whose items may be `None` gives an array with missing values.
            TypeKind::List(item) if self.lowerer.optional_element(*item).is_some() => {
                let element = self.lowerer.optional_element(*item).unwrap_or(*item);
                Type::new(self.db, TypeKind::OptionalArray(element))
            }
            // A list of `str` gives a text array (decision 0045), which reads the list.
            TypeKind::List(element) if matches!(element.kind(self.db), TypeKind::Str) => {
                Type::new(self.db, TypeKind::TextArray)
            }
            TypeKind::List(element)
                if matches!(element.kind(self.db), TypeKind::List(_))
                    && !self.is_list_display(*values) =>
            {
                self.nested_type(*values, found)
            }
            TypeKind::List(element) => {
                let message = format!(
                    "an array's elements must be a copy type, found `{}`",
                    self.show(*element)
                );
                self.lowerer
                    .error(*values, &message, "not a copy type", None)
            }
            _ if relations::is_open(self.db, found) => self.lowerer.unknown(),
            _ => {
                let message = format!("`Array(...)` takes a list, found `{}`", self.show(found));
                let array = matches!(found.kind(self.db), TypeKind::Array { .. });
                let hint = array.then_some("a new array with the same elements is `a.copy()`");
                self.lowerer.error(*values, &message, "not a list", hint)
            }
        }
    }

    /// What to write for `Array(...)` with `arguments`, other than one of them: numbers, lists or
    /// arrays of one type go in one list, and a type at the end, the `dtype` of `NumPy`'s
    /// `np.array(values, dtype)`, converts the array.
    fn one_list_note(&mut self, arguments: &[NodeId]) -> String {
        if let &[values, dtype] = arguments
            && self.names_type(dtype)
        {
            return format!(
                "convert the array it makes, `Array({}).astype({})`",
                self.quoted(values),
                self.quoted(dtype)
            );
        }
        let types: Option<Vec<_>> = arguments
            .iter()
            .map(|&value| self.recorded(value))
            .collect();
        let types = types.unwrap_or_default();
        let numbers = types.iter().all(|&ty| self.is_arithmetic_number(ty));
        let rows = types.iter().all(|&ty| {
            ty == types[0] && matches!(ty.kind(self.db), TypeKind::Array { .. } | TypeKind::List(_))
        });
        let written: Vec<&str> = arguments
            .iter()
            .map(|&value| self.tree.text(value, self.text))
            .collect();
        let values = written.join(", ");
        if !types.is_empty() && (numbers || rows) && values.len() < 40 {
            return format!("write the values as one list: `Array([{values}])`");
        }
        "for example `Array(values)` with `values: list[f64]`".to_owned()
    }

    /// Marks the tuple display `node`, and those among its items, or among the items of the list
    /// display `node`, as read as lists, at every depth.
    fn list_tuples(&mut self, node: NodeId) {
        if !self.written_out(node) {
            return;
        }
        if self.tree.kind(node) == SyntaxKind::Tuple {
            self.listed_tuples.insert(node);
        }
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        for item in items {
            self.list_tuples(item);
        }
    }

    /// Whether `node` is a list written out, or a tuple written out that is read as one.
    fn is_list_display(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::List || self.listed_tuples.contains(&node)
    }

    /// Whether `values`, a list or tuple written out, holds arrays, by its first item. An item
    /// that is itself written out is a row of elements, so its type is not asked for.
    fn displays_arrays(&mut self, values: NodeId) -> bool {
        if !self.written_out(values) {
            return false;
        }
        let first = self.tree.children_with(values, Role::Item).next();
        first.is_some_and(|item| {
            matches!(
                self.tree.kind(item),
                SyntaxKind::Name
                    | SyntaxKind::Attribute
                    | SyntaxKind::Subscript
                    | SyntaxKind::Call
                    | SyntaxKind::BinaryOperation
                    | SyntaxKind::UnaryOperation
            ) && self
                .trial_type(item)
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Array { .. }))
        })
    }

    /// The type that `values`, the argument of `Array(values)` or of an overloaded function,
    /// needs when it is written out in whole numbers and floats: a list of `f64`, as deep as its
    /// lists go. A float may be any expression, `[0, math.pi / 2]` (issue #2777); a whole number is
    /// a literal that an `f64` holds exactly. `None` for any other list, whose items then keep
    /// their own types.
    pub(in crate::body) fn mixed_floats(&mut self, values: NodeId) -> Option<Type<'db>> {
        let mut depth = 0_u32;
        let mut level = Some(values);
        while let Some(list) = level.filter(|&list| self.is_list_display(list)) {
            depth += 1;
            level = self.tree.children_with(list, Role::Item).next();
        }
        let (mut whole, mut fraction, mut others) = (false, false, Vec::new());
        let exact = self.sorted_items(values, &mut whole, &mut fraction, &mut others);
        if !(exact && whole && (fraction || !others.is_empty())) {
            return None;
        }
        let double = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        if others
            .into_iter()
            .any(|item| self.trial_type(item) != Some(double))
        {
            return None;
        }
        Some((0..depth).fold(double, |inner, _| Type::new(self.db, TypeKind::List(inner))))
    }

    /// Sorts what the list display `node` holds at every depth: sets `whole` when an item is a
    /// literal whole number and `fraction` when one is a literal float, and adds every item that is
    /// no number literal to `others`. Returns whether an `f64` holds every whole number exactly and
    /// none is imaginary.
    fn sorted_items(
        &self,
        node: NodeId,
        whole: &mut bool,
        fraction: &mut bool,
        others: &mut Vec<NodeId>,
    ) -> bool {
        if self.is_list_display(node) {
            return self
                .tree
                .children_with(node, Role::Item)
                .all(|item| self.sorted_items(item, whole, fraction, others));
        }
        if !self.is_number_literal(node) {
            others.push(node);
            return true;
        }
        if self.is_imaginary(node) {
            return false;
        }
        let mut digits = node;
        while let Some(value) = self.tree.child(digits, Role::Value) {
            digits = value;
        }
        if self.tree.kind(digits) == SyntaxKind::Integer {
            *whole = true;
            return self.lowerer.magnitude(digits).is_some_and(is_exact);
        }
        *fraction = true;
        true
    }

    /// Whether `values`, the argument of `Array(values)`, is a list display with a list
    /// display among its items, or the context needs an array of rank 2 or more: either way the
    /// call builds a nested array. Any other context, such as the rank-1 hint the right side of
    /// `a @ b` gets, leaves a nested display nested, and a wrong rank is reported where the
    /// array is used. Where the context needs a text array or an array with missing values, or
    /// its type was itself an error, the rank-1 rules report what is wrong.
    fn is_nested_array(&self, values: NodeId, expected: Option<Type<'db>>) -> bool {
        let wanted_rank = match expected.map(|ty| (ty, ty.kind(self.db))) {
            Some((_, TypeKind::TextArray | TypeKind::OptionalArray(_))) => return false,
            Some((ty, _)) if relations::is_open(self.db, ty) => return false,
            Some((_, TypeKind::Array { rank, .. })) => *rank >= 2,
            _ => false,
        };
        let nested_display = self.is_list_display(values)
            && self
                .tree
                .children_with(values, Role::Item)
                .any(|item| self.is_list_display(item));
        wanted_rank || nested_display
    }

    /// Whether `values`, written out, makes an array of fewer axes than `expected`, an array of two
    /// or more: `[1.0, 2.0]` for an `Array[f64, 2]`. The array then keeps its own type, and the
    /// place that needs the other one says that the axes differ, where the lists would each be
    /// told that their items are no lists. By the first item of each depth, as the shape is.
    fn has_fewer_axes(&mut self, values: NodeId, expected: Type<'db>) -> bool {
        let TypeKind::Array { rank: wanted, .. } = *expected.kind(self.db) else {
            return false;
        };
        let (mut depth, mut item) = (0, values);
        while depth < wanted && self.is_list_display(item) {
            let Some(first) = self.tree.children_with(item, Role::Item).next() else {
                return false;
            };
            (depth, item) = (depth + 1, first);
        }
        depth > 0
            && depth < wanted
            && self
                .trial_type(item)
                .is_some_and(|ty| self.is_arithmetic_number(ty))
    }

    /// `Array(values)` with `values` nested list displays: an `Array` whose rank is the depth
    /// of the nesting, after checking that every level is written out and rectangular.
    fn nested_array(&mut self, values: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        let wanted = match expected.map(|ty| ty.kind(self.db)) {
            Some(&TypeKind::Array { element, rank }) if rank >= 2 => {
                Some((0..rank).fold(element, |inner, _| {
                    Type::new(self.db, TypeKind::List(inner))
                }))
            }
            _ => self.mixed_floats(values),
        };
        let found = self.expression(values, wanted);
        if relations::is_open(self.db, found) {
            return self.lowerer.unknown();
        }
        if let Some(joined) = self.held_arrays_type("stack", found, None) {
            return joined;
        }
        let array = self.nested_type(values, found);
        match array.kind(self.db) {
            TypeKind::Array { rank, .. } if !self.rectangular(values, *rank) => {
                self.lowerer.unknown()
            }
            _ => array,
        }
    }

    /// The `Array` that the list of lists `found`, the type of `values`, gives: its rank is
    /// how deep the lists go and its element type the innermost one, which must be a copy
    /// type.
    fn nested_type(&mut self, values: NodeId, found: Type<'db>) -> Type<'db> {
        let (mut element, mut rank) = (found, 0_u32);
        while let TypeKind::List(inner) = element.kind(self.db) {
            (element, rank) = (*inner, rank + 1);
        }
        if rank == 0 {
            let message = format!("`Array(...)` takes a list, found `{}`", self.show(found));
            return self.lowerer.error(values, &message, "not a list", None);
        }
        if !is_copy(self.db, element) {
            let message = format!(
                "an array built from nested lists holds a copy type such as `f64`, found `{}`",
                self.show(element)
            );
            return self
                .lowerer
                .error(values, &message, "not a copy type", None);
        }
        Type::new(self.db, TypeKind::Array { element, rank })
    }

    /// Whether the nested list display `values`, `rank` levels deep, has the same length at
    /// every list of one depth, after reporting where not. The lengths are those of the first
    /// list at each depth, as far down as the first lists are written out; a list held in a
    /// variable, and what lies below it, is checked when the program runs.
    pub(in crate::body) fn rectangular(&mut self, values: NodeId, rank: u32) -> bool {
        let mut shape = Vec::new();
        let mut level = Some(values);
        for _ in 0..rank {
            let Some(list) = level.filter(|&list| self.is_list_display(list)) else {
                break;
            };
            shape.push(self.tree.children_with(list, Role::Item).count());
            level = self.tree.children_with(list, Role::Item).next();
        }
        self.rectangular_level(values, &shape, rank)
    }

    /// Checks the list `node` against `shape`, the lengths from its depth down, `depth` levels
    /// of lists deep.
    fn rectangular_level(&mut self, node: NodeId, shape: &[usize], depth: u32) -> bool {
        if !self.is_list_display(node) {
            // A list held in a variable or made by a call is checked when the program runs;
            // an item that is not a list at all has been reported as a list item of the wrong
            // type.
            let typed = self.typed.expressions.get(&types::Key(node)).copied();
            return typed.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::List(_)));
        }
        // Below a list held in a variable the lengths are known only when the program runs.
        let Some(&length) = shape.first() else {
            return true;
        };
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        if items.len() != length {
            let message = format!(
                "the lists that make an array must all have the same length at each depth: \
                 this one has {}, the first at its depth has {length}",
                plural(items.len()),
            );
            self.lowerer.error(
                node,
                &message,
                &format!("expected {}", plural(length)),
                Some(
                    "`NumPy` raises `ValueError` for a ragged list when the program runs; \
                     Baryon checks the shape when it compiles",
                ),
            );
            return false;
        }
        if depth <= 1 {
            return true;
        }
        let inner = shape.get(1..).unwrap_or_default();
        items
            .into_iter()
            .all(|item| self.rectangular_level(item, inner, depth - 1))
    }
}

/// `count` items, as a message says it: "1 item", "3 items".
fn plural(count: usize) -> String {
    if count == 1 {
        "1 item".to_owned()
    } else {
        format!("{count} items")
    }
}

/// Whether an `f64` holds the whole number `size` exactly: its digits in base 2, less the zeros at
/// the end, are 53 or fewer.
fn is_exact(size: u64) -> bool {
    size == 0 || size.ilog2() - size.trailing_zeros() < 53
}
