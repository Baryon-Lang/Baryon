//! `a.T` and `a.reshape(shape)`, views of an array's memory under the rules slices follow
//! (decision 0074, roadmap 1.14.8).
//!
//! - `a.T` of an `Array`, `Fixed` or slice of two or more dimensions is an `Array` with its
//!   dimensions the other way round, the transpose of a matrix, and `a.transpose()` is the same
//!   view (roadmap 1.14.30). `c.transpose(1, 2, 0)` puts them in the order written (roadmap
//!   1.14.40).
//! - `a.reshape(n, m)` or `a.reshape((n, m))`, of 1 to 4 `int` lengths, reads the elements of
//!   an array in a new shape, an `Array` of that rank. It is a view of a variable or a `Fixed`
//!   array, and of a new array such as `a.copy()` it views that array for the statement.
//!   Lowering checks when the line runs that the lengths hold as many elements as the array,
//!   and panics otherwise.
//!
//! Neither may be bound to a name, returned or stored, as a slice may not: the `moves` module
//! reports that, with `.copy()` as the fix.
//!
//! Current limits, each a compile error that says it is not built yet: `reshape` of a slice,
//! a parameter or a field, which may not lie in memory in the order the new shape reads
//! (`NumPy` copies then); a length written as `-1`, which `NumPy` works out; and `order=`.

use crate::body::Body;
use crate::body::axes::axes_word;
use crate::body::calls::Arguments;
use crate::body::relations;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// The hint for an axis of `transpose` that is not a constant.
const ORDER: &str = "the compiler must know the order: write each axis as a literal or a `Final`, \
                     `c.transpose(1, 2, 0)`";

impl<'db> Body<'db> {
    /// The type of `a.T`, the attribute `node`, for the array `base`: an `Array` of its rank
    /// and its elements, or an error for an array of one dimension.
    pub(super) fn transpose(&mut self, node: NodeId, base: Type<'db>) -> Type<'db> {
        let (element, rank) = match base.kind(self.db) {
            TypeKind::Array { element, rank } => (*element, *rank as usize),
            TypeKind::Fixed { element, shape } => (*element, shape.rank()),
            _ => return self.lowerer.unknown(),
        };
        if rank < 2 {
            let message = format!(
                "a transpose takes an array of two or more dimensions, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(
                node,
                &message,
                "one dimension",
                Some("an array of one dimension is its own transpose; `v[:, None]` is a column"),
            );
        }
        let rank = u32::try_from(rank).unwrap_or(u32::MAX);
        Type::new(self.db, TypeKind::Array { element, rank })
    }

    /// The type of `a.transpose()` or `c.transpose(1, 2, 0)`, the call `node` of the array
    /// `base`: the view `a.T` is, or one with the axes in the order the arguments give, one
    /// constant for each axis, also written as one tuple, `c.transpose((1, 2, 0))`.
    pub(super) fn transpose_call(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if arguments.positional.is_empty() && arguments.keywords.is_empty() {
            return self.transpose(node, base);
        }
        if !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`transpose` takes no keyword arguments",
                "a keyword argument given",
                Some("write the axes in order: `c.transpose(1, 2, 0)`"),
            );
        }
        let transposed = self.transpose(node, base);
        let TypeKind::Array { rank, .. } = *transposed.kind(self.db) else {
            self.untyped(arguments);
            return transposed;
        };
        let rank = i64::from(rank);
        let shown = format!(
            "`{}`, which has {rank} {}",
            self.show(base),
            axes_word(rank)
        );
        let axes = self.lengths_written(arguments);
        let mut named = Vec::new();
        for &axis in &axes {
            match self.constant_axis(axis, rank, &shown, ORDER) {
                Ok(position) if named.contains(&position) => {
                    return self.lowerer.error(
                        axis,
                        &format!("axis {position} is named twice"),
                        "named before",
                        Some("`transpose` names each axis once, in the new order"),
                    );
                }
                Ok(position) => named.push(position),
                Err(failed) => return failed,
            }
        }
        if i64::try_from(named.len()) != Ok(rank) {
            let message = format!(
                "`transpose` names every axis of {shown}, but {} {} given",
                named.len(),
                if named.len() == 1 { "is" } else { "are" }
            );
            return self.lowerer.error(
                node,
                &message,
                "an axis is missing",
                Some("write all the axes in their new order, or none to turn them all round"),
            );
        }
        transposed
    }

    /// The type of `a.flatten()`, the call `node` of the array `base` of `element`s: a new
    /// `Array` of rank 1, never a view.
    pub(super) fn flattened(
        &mut self,
        node: NodeId,
        element: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if arguments.positional.is_empty() && arguments.keywords.is_empty() {
            return Type::new(self.db, TypeKind::Array { element, rank: 1 });
        }
        self.untyped(arguments);
        let hint = "it reads the elements row by row, `NumPy`'s `order=\"C\"`; for column by \
                    column, flatten the transpose: `m.T.flatten()`";
        let message = "`flatten` takes no arguments";
        self.lowerer
            .error(node, message, "arguments given", Some(hint))
    }

    /// The type of `a.reshape(...)`, the call `node` of the array `base` of `element`s with
    /// `arguments`: an `Array` with one dimension per length.
    pub(super) fn reshape(
        &mut self,
        node: NodeId,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let lengths = self.lengths_written(arguments);
        // One tuple held in a variable or read from another array, `a.reshape(b.shape)`, gives
        // as many dimensions as it has items (roadmap 1.7.100).
        let mut dimensions = lengths.len();
        let mut failed = false;
        // One length written `-1` is worked out from the others when the program runs (decision
        // 0074, amended 2026-12-24); two leave no way to tell.
        let mut inferred = false;
        for &length in &lengths {
            let found = self.expression(length, Some(int));
            if let (TypeKind::Tuple(items), 1) = (found.kind(self.db), lengths.len())
                && items.iter().all(|&item| item == int)
            {
                dimensions = items.len();
                continue;
            }
            failed |= !relations::compatible(self.db, int, found);
            self.expect(length, int, found, "each length is");
            if self.is_minus_one(length) && std::mem::replace(&mut inferred, true) {
                self.lowerer.error(
                    length,
                    "only one length of `reshape` may be `-1`",
                    "a second length to work out",
                    Some("`-1` is worked out from the other lengths, so write this one out"),
                );
                failed = true;
            }
        }
        if !arguments.keywords.is_empty() {
            for &(_, value) in &arguments.keywords {
                self.expression(value, None);
            }
            return self.lowerer.error(
                node,
                "`reshape` takes no keyword arguments yet",
                "`order=` is not built yet",
                None,
            );
        }
        if dimensions == 0 || dimensions > 4 {
            let message = format!("`reshape` takes 1 to 4 lengths, found {dimensions}");
            return self.lowerer.error(
                node,
                &message,
                "wrong number of lengths",
                Some("write the new shape's lengths: `a.reshape(3, 4)`"),
            );
        }
        if !self.reshapes_in_place(node, base) {
            let call = self.tree.text(node, self.text);
            let hint = match call.rsplit_once(".reshape(") {
                Some((receiver, rest)) => {
                    format!("copy it first: `{receiver}.copy().reshape({rest}`")
                }
                None => "copy it first, with `.copy()`".to_owned(),
            };
            return self.lowerer.error(
                node,
                "`reshape` of a slice, a parameter or a field is not built yet",
                "may not lie in memory in the new shape's order",
                Some(&hint),
            );
        }
        if failed {
            return self.lowerer.unknown();
        }
        let rank = u32::try_from(dimensions).unwrap_or(4);
        Type::new(self.db, TypeKind::Array { element, rank })
    }

    /// The lengths of a `reshape` call or the axes of a `transpose` call: its positional
    /// arguments, or the items of its one tuple argument, `a.reshape((2, 3))`.
    fn lengths_written(&self, arguments: &Arguments) -> Vec<NodeId> {
        match *arguments.positional.as_slice() {
            [tuple] if self.tree.kind(tuple) == SyntaxKind::Tuple => {
                self.tree.children_with(tuple, Role::Item).collect()
            }
            _ => arguments.positional.clone(),
        }
    }

    /// Whether `node` is written `-1`, as lowering's `views` module asks too.
    fn is_minus_one(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::UnaryOperation
            && self.tree.text(node, self.text).replace(' ', "") == "-1"
    }

    /// Whether the receiver of the `reshape` call `node`, of type `base`, is known to lie in
    /// memory in row-major order: a `Fixed` array, a new array a call or an operation gives,
    /// or a variable the function holds, which is not a parameter unless it is `Owned`.
    fn reshapes_in_place(&self, node: NodeId, base: Type<'db>) -> bool {
        if matches!(base.kind(self.db), TypeKind::Fixed { .. }) {
            return true;
        }
        let Some(receiver) = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value))
        else {
            return false;
        };
        // A new array, such as `a.copy()` or `a * 2.0`, is in row-major order. A conditional lends
        // the branch that runs, so each must be.
        self.branches(receiver).into_iter().all(|branch| {
            !matches!(
                self.tree.kind(branch),
                SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
            ) && !self.is_array_view(branch)
                || self.held_in_row_major(branch)
        })
    }

    /// Whether the variable `receiver` holds an array of its own, in row-major order: not a
    /// parameter unless it is `Owned`, and not a `case` capture unless what it captures is
    /// such a variable. A loop variable borrows an element of a list, an array of its own.
    /// A capture or a loop variable has a name of its own, so comparing names with the
    /// parameters alone took `case x:` of a borrowed `a` for an array the function owns, and
    /// a reshape of a reversed view read past its memory (roadmap 1.9.1045, Neon's issue
    /// #1444).
    fn held_in_row_major(&self, receiver: NodeId) -> bool {
        if self.tree.kind(receiver) != SyntaxKind::Name {
            return false;
        }
        let Some(&Definition::Local(binding)) = self.lowerer.definition(receiver) else {
            return false;
        };
        if let Some(&subject) = self.captures.get(&binding) {
            return subject != receiver && self.held_in_row_major(subject);
        }
        let name = self.tree.text(receiver, self.text);
        self.signature
            .parameters
            .iter()
            .find(|parameter| parameter.name == name)
            .is_none_or(|parameter| parameter.mode == Mode::Owned)
    }

    /// Whether `node` is a view `a.T`, `a.transpose()` or `a.reshape(...)` gives, which cannot
    /// be kept, of an array or of a quantity's array.
    pub(in crate::body) fn is_array_view(&self, node: NodeId) -> bool {
        let (attribute, value) = match self.tree.kind(node) {
            SyntaxKind::Attribute => (Some(node), self.tree.child(node, Role::Value)),
            SyntaxKind::Call => {
                let function = self.tree.child(node, Role::Function);
                let value = function.and_then(|function| self.tree.child(function, Role::Value));
                (function, value)
            }
            _ => return false,
        };
        let (Some(attribute), Some(value)) = (attribute, value) else {
            return false;
        };
        if self.tree.kind(attribute) != SyntaxKind::Attribute {
            return false;
        }
        let wanted = |name: &str| {
            if node == attribute {
                name == "T"
            } else {
                matches!(name, "reshape" | "transpose")
            }
        };
        let named = self
            .tree
            .child(attribute, Role::Attribute)
            .is_some_and(|name| wanted(self.tree.text(name, self.text)));
        // A quantity's array has the same views, in its unit (roadmap 1.9.983, Neon's #1228).
        named
            && self.typed.expression(value).is_some_and(|ty| {
                matches!(
                    self.unit_view(ty).0.kind(self.db),
                    TypeKind::Array { .. } | TypeKind::Fixed { .. }
                )
            })
    }

    /// The array that `node` reshapes, `a` of `a.reshape(...)`, when it is an `Array`. `None` for
    /// any other expression, and for a `Fixed` or a quantity array.
    fn reshaped(&self, node: NodeId) -> Option<NodeId> {
        if self.tree.kind(node) != SyntaxKind::Call || !self.is_array_view(node) {
            return None;
        }
        let function = self.tree.child(node, Role::Function)?;
        let name = self.tree.child(function, Role::Attribute)?;
        let array = self.tree.child(function, Role::Value)?;
        let ty = self.typed.expression(array)?;
        (self.tree.text(name, self.text) == "reshape"
            && matches!(ty.kind(self.db), TypeKind::Array { .. }))
        .then_some(array)
    }

    /// Whether `node` is `a.reshape(...)` of an array made in the same expression, by a call or an
    /// operation, as in `Array.arange(15).reshape(3, 5)`. Nothing else holds that array, so
    /// keeping its reshape keeps the array itself in its new shape, with no copy (decision 0074,
    /// amended 2026-12-24). A `Fixed` array's elements are not memory that can be handed over, and
    /// a conditional may lend an array that has a name, so the reshape of either is a view.
    pub(in crate::body) fn reshapes_new_array(&self, node: NodeId) -> bool {
        self.reshaped(node).is_some_and(|array| {
            matches!(
                self.tree.kind(array),
                SyntaxKind::Call
                    | SyntaxKind::BinaryOperation
                    | SyntaxKind::UnaryOperation
                    | SyntaxKind::Compare
            ) && !self.is_array_view(array)
        })
    }

    /// How to keep the view `node` in a name: with a copy. The reshape of an array that has a name
    /// says why it needs one, since that of an array made in the same expression does not.
    pub(in crate::body) fn kept_view_advice(&self, node: NodeId) -> String {
        let view = self.tree.text(node, self.text);
        match self.reshaped(node) {
            Some(array) if self.tree.kind(array) == SyntaxKind::Name => format!(
                "`{}` still holds this array, so to keep it in another shape, copy it: \
                 `{view}.copy()`; only an array made in the same expression, as in \
                 `Array.arange(6).reshape(2, 3)`, needs no copy",
                self.tree.text(array, self.text)
            ),
            _ => format!(
                "a view can be passed to a call or assigned to, but to keep it, copy it: \
                 `{view}.copy()`"
            ),
        }
    }

    /// Reports `target`, a target of unpacking or of a `for` loop, when it is a view of an
    /// array, `xs[0:2]` or `a.T`, or a frame's column, `df["a"]`, and returns whether it did.
    /// Binding a part there would replace the view or the column with a new array, freeing
    /// the memory under it or leaving the frame's columns of different lengths (roadmap
    /// 1.9.879 and 1.9.880, Neon's issues #1336 and #1337). An assignment of its own writes
    /// the elements, or checks the column's length.
    ///
    /// The elements an array chooses, `xs[xs < 0.0]`, and an element of an array with missing
    /// values, `values[1]`, are reported too: an assignment writes them through the array, and
    /// a bound part was compiled as a plain store that clang refused or that was lost (roadmap
    /// 1.9.882, Neon's issue #1339).
    pub(in crate::body) fn shared_part_target(&mut self, target: NodeId) -> bool {
        let (label, hint) = if self.is_array_view(target) {
            let text = self.tree.text(target, self.text);
            (
                "a view of an array",
                format!(
                    "assign into `{text}` in a statement of its own, through a subscript: \
                     `{text}[...] = value`"
                ),
            )
        } else if self.is_view(target) || self.is_column_read(target) {
            let text = self.tree.text(target, self.text);
            let label = if self.is_view(target) {
                "a view of an array"
            } else {
                "a frame's column"
            };
            (
                label,
                format!("assign it in a statement of its own: `{text} = value`"),
            )
        } else if self.is_selection(target) || self.is_missing_values_element(target) {
            let text = self.tree.text(target, self.text);
            (
                "written through its array",
                format!("assign it in a statement of its own: `{text} = value`"),
            )
        } else {
            return false;
        };
        let text = self.tree.text(target, self.text);
        let message = format!("`{text}` cannot be a target of unpacking or of a loop yet");
        self.lowerer.error(target, &message, label, Some(&hint));
        true
    }

    /// Whether `target` names an element of an array with missing values, `values[1]`, which
    /// is stored as its value and a bit of the validity bitmap, not as a place of its own.
    fn is_missing_values_element(&self, target: NodeId) -> bool {
        self.tree.kind(target) == SyntaxKind::Subscript
            && self
                .tree
                .child(target, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::OptionalArray(_)))
    }
}
