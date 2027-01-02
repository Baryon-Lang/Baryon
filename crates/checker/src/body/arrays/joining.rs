//! `Array.concatenate([a, b, …], axis=k)` and `Array.stack([a, b, …], axis=k)`: `NumPy`'s
//! `concatenate` and `stack`, of rank-1 arrays (roadmap 1.14.9) and of any rank with an axis
//! (1.14.15), called through `Array` as every `NumPy` function that makes an array is
//! (decision 0043).
//!
//! `Array.vstack` and `Array.hstack` are the two by `NumPy`'s other names (roadmap 1.14.30):
//! `vstack` puts arrays one above another, rank-1 arrays as the rows of a matrix, and `hstack`
//! side by side, rank-1 arrays end to end. `Array.column_stack` puts them side by side too, but
//! rank-1 arrays as the columns of a matrix, and `Array([a, b])` of arrays written out is
//! `Array.stack([a, b])` (roadmap 1.14.32). These two also take rank-1 arrays beside matrices, each
//! a column or a row of its own, as `column_stack([ones, x])` makes the matrix of a fit (1.14.75).
//!
//! Arrays written out in a list or a tuple, as the frames of `concat` are, are only read: the
//! list is never built, so no array moves into it and each can be used afterwards. Arrays held in a
//! list, which a loop or a comprehension filled, are joined from there, however many there are
//! (roadmap 1.14.79).
//! They have one element type, a number type or `bool`, since Baryon mixes no element types on
//! its own; `astype` converts one first, and one rank, as `NumPy` requires. `concatenate` gives an array
//! of the same type, joined along an existing axis, and `stack` one of a rank more, with a new
//! axis whose length is the number of arrays. The axis is a constant, as for `a.sum(axis=k)`,
//! 0 when it is not given; the lengths along the other axes are checked when the program runs.

mod blocks;

use crate::body::calls::Arguments;
use crate::body::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// What the axis of `concatenate` and `stack` is, for messages.
const JOIN_AXIS: &str = "the axis is a constant whole number, such as \
                         `Array.concatenate([a, b], axis=1)`";

/// The joining functions whose name says along which axis, so they take none.
const JOINS_BY_NAME: [&str; 3] = ["vstack", "hstack", "column_stack"];

impl<'db> Body<'db> {
    /// The call `node` of `Array.concatenate` or `Array.stack`, the function `name`: the type
    /// of the first array of its list, or an array of its elements of a rank more, after
    /// checking that every item is an array of numbers or `bool`s of that same type and that
    /// the axis, if one is given, is a constant within the result's rank.
    pub(super) fn array_joined(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if name == "block" {
            return self.array_block(node, arguments);
        }
        let Some((list, axis)) = self.joined_arguments(name, arguments) else {
            self.read_arrays(arguments);
            let message = format!("`Array.{name}` takes the arrays to join, in one list or tuple");
            let hint = join_example(name);
            return self
                .lowerer
                .error(node, &message, "wrong arguments", Some(&hint));
        };
        if !self.written_out(list) {
            return self.held_joined(node, name, (list, axis));
        }
        let items: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        if items.is_empty() {
            if let Some(axis) = axis {
                self.expression(axis, None);
            }
            let message = format!("`Array.{name}` needs at least one array");
            return self.lowerer.error(list, &message, "no arrays", None);
        }
        // `Array([a, b])` is `Array.stack([a, b])`; its messages name the call as written.
        let function = self.tree.child(node, Role::Function);
        let plain = function.is_some_and(|node| self.tree.kind(node) == SyntaxKind::Name);
        let callee = if plain {
            "Array(...)".to_owned()
        } else {
            format!("Array.{name}")
        };
        let joined = self.joined_items(name, &callee, &items);
        let Some((first, element, rank, mixed)) = joined else {
            if let Some(axis) = axis {
                self.expression(axis, None);
            }
            return self.lowerer.unknown();
        };
        if mixed {
            return Type::new(self.db, TypeKind::Array { element, rank: 2 });
        }
        self.joined_type(name, (first, element, rank), axis)
    }

    /// Checks the arguments of a joining call that is refused. The arrays of a list are only read,
    /// as in a call that joins them, so that none is reported as moved.
    pub(super) fn read_arrays(&mut self, arguments: &Arguments) {
        let given = arguments.positional.iter().copied();
        let given = given.chain(arguments.keywords.iter().map(|&(_, value)| value));
        for argument in given.collect::<Vec<_>>() {
            if self.written_out(argument) {
                let items: Vec<NodeId> = self.tree.children_with(argument, Role::Item).collect();
                for item in items {
                    self.expression(item, None);
                }
            } else {
                self.expression(argument, None);
            }
        }
    }

    /// The type, the element type and the rank of the first of `items`, arrays written out in a
    /// call of `callee`, the joining function `name`, and whether rank-1 arrays and matrices
    /// stand among them together. `None` after reporting an item that does not join the others.
    pub(super) fn joined_items(
        &mut self,
        name: &str,
        callee: &str,
        items: &[NodeId],
    ) -> Option<(Type<'db>, Type<'db>, u32, bool)> {
        let mut first: Option<Type<'db>> = None;
        let mut complete = true;
        let mut mixed = false;
        for &item in items {
            let found = self.expression(item, first);
            // A type parameter's value may stand for any type, and lowering needs each array's
            // shape, so it is reported as any other item that is not an array (roadmap 1.9.445).
            if relations::is_unknown(self.db, found) {
                complete = false;
                continue;
            }
            let joins = matches!(
                found.kind(self.db),
                TypeKind::Array { element, .. }
                    if matches!(element.kind(self.db), TypeKind::Primitive(_))
            );
            if !joins {
                let message = format!(
                    "`{callee}` joins arrays of numbers or `bool`s, found `{}`",
                    self.show(found)
                );
                self.lowerer.error(item, &message, "not joined", None);
                complete = false;
                continue;
            }
            let Some(first) = first else {
                first = Some(found);
                continue;
            };
            if found != first && self.lines_and_matrices(name, found, first) {
                mixed = true;
            } else if found != first {
                self.joined_mismatch(item, callee, found, first);
                complete = false;
            }
        }
        match first.filter(|_| complete)?.kind(self.db) {
            &TypeKind::Array { element, rank } => Some((first?, element, rank, mixed)),
            _ => None,
        }
    }

    /// Whether the function `name` joins an array of the type `found` and one of `first` though
    /// their ranks differ: a rank-1 array beside a matrix is a column of `column_stack` and a row
    /// of `vstack`, as in `NumPy`.
    fn lines_and_matrices(&self, name: &str, found: Type<'db>, first: Type<'db>) -> bool {
        match (found.kind(self.db), first.kind(self.db)) {
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: other,
                    rank: other_rank,
                },
            ) => {
                matches!(name, "vstack" | "column_stack")
                    && element == other
                    && *rank <= 2
                    && *other_rank <= 2
            }
            _ => false,
        }
    }

    /// The list of arrays and the axis argument, if there is one, of `Array.concatenate` or
    /// `Array.stack`: the list written out, then the axis as a second argument or `axis=`.
    /// `None` for any other arguments.
    fn joined_arguments(
        &self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<(NodeId, Option<NodeId>)> {
        let by_name = JOINS_BY_NAME.contains(&name);
        match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[list], []) => Some((list, None)),
            (&[list, axis], []) if !by_name => Some((list, Some(axis))),
            (&[list], &[(keyword, axis)])
                if !by_name && self.tree.text(keyword, self.text) == "axis" =>
            {
                Some((list, Some(axis)))
            }
            _ => None,
        }
    }

    /// The call `node` of the joining function `name` with `list`, which is not written out: a
    /// variable, a call or a comprehension of the type `list[Array[T, n]]`, whose arrays are
    /// counted when the program runs (roadmap 1.14.79).
    fn held_joined(
        &mut self,
        node: NodeId,
        name: &str,
        (list, axis): (NodeId, Option<NodeId>),
    ) -> Type<'db> {
        let found = self.expression(list, None);
        if let Some(joined) = self.held_arrays_type(name, found, axis) {
            return joined;
        }
        if let Some(axis) = axis {
            self.expression(axis, None);
        }
        if relations::is_open(self.db, found) {
            return self.lowerer.unknown();
        }
        // `concatenate(a, b)`: the second array stands where an axis would.
        let message = if axis.is_some() {
            format!("`Array.{name}` takes the arrays to join, in one list or tuple")
        } else {
            format!(
                "`Array.{name}` takes a list of arrays to join, found `{}`",
                self.show(found)
            )
        };
        let hint = join_example(name);
        self.lowerer
            .error(node, &message, "wrong arguments", Some(&hint))
    }

    /// The type that the joining function `name` gives for a list of the type `found`, when its
    /// items are arrays of numbers, `bool`s or a generic function's `T`, all of one type since
    /// they are in one list.
    pub(super) fn held_arrays_type(
        &mut self,
        name: &str,
        found: Type<'db>,
        axis: Option<NodeId>,
    ) -> Option<Type<'db>> {
        let &TypeKind::List(item) = found.kind(self.db) else {
            return None;
        };
        let &TypeKind::Array { element, rank } = item.kind(self.db) else {
            return None;
        };
        let joins = matches!(
            element.kind(self.db),
            TypeKind::Primitive(_) | TypeKind::Parameter { .. }
        );
        joins.then(|| self.joined_type(name, (item, element, rank), axis))
    }

    /// Whether `node` is a list or a tuple written out, the two ways `NumPy` code writes the
    /// arrays to join.
    pub(super) fn written_out(&self, node: NodeId) -> bool {
        matches!(self.tree.kind(node), SyntaxKind::List | SyntaxKind::Tuple)
    }

    /// The type `Array.{name}` gives for arrays of type `first`, of `element`s and `rank`,
    /// after checking `axis`, if one is given, against the result's rank: `first` for
    /// `concatenate`, and an array of a rank more for `stack`.
    fn joined_type(
        &mut self,
        name: &str,
        (first, element, rank): (Type<'db>, Type<'db>, u32),
        axis: Option<NodeId>,
    ) -> Type<'db> {
        let stacked = name == "stack" || (matches!(name, "vstack" | "column_stack") && rank == 1);
        let result_rank = if stacked { rank + 1 } else { rank };
        if let Some(axis) = axis {
            let count = i64::from(result_rank);
            let shown = if name == "stack" {
                format!("`Array.stack` of arrays of rank {rank}, whose result has {count} axes")
            } else {
                format!("arrays of rank {rank}")
            };
            if let Err(failed) = self.constant_axis(axis, count, &shown, JOIN_AXIS) {
                return failed;
            }
        }
        if stacked {
            Type::new(
                self.db,
                TypeKind::Array {
                    element,
                    rank: result_rank,
                },
            )
        } else {
            first
        }
    }

    /// Reports that the array `item` of the call of `callee`, of type `found`, is not of the first
    /// array's type, `first`: another rank, or another element type.
    pub(super) fn joined_mismatch(
        &mut self,
        item: NodeId,
        callee: &str,
        found: Type<'db>,
        first: Type<'db>,
    ) {
        let rank = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank,
            _ => 0,
        };
        let (found_rank, first_rank) = (rank(found), rank(first));
        if found_rank != first_rank {
            let message = format!(
                "`{callee}` joins arrays of one rank: this array has rank {found_rank}, the \
                 first has rank {first_rank}"
            );
            self.lowerer
                .error(item, &message, "another rank", Some(NUMPY_RANKS));
            return;
        }
        let message = format!(
            "`{callee}` joins arrays of one element type: this array is `{}`, the first is \
             `{}`",
            self.show(found),
            self.show(first)
        );
        self.lowerer.error(
            item,
            &message,
            "another element type",
            Some("convert one first, as in `b.astype(f64)`"),
        );
    }
}

/// The hint for arrays of different ranks.
const NUMPY_RANKS: &str = "`NumPy` raises `ValueError` there too; `Array.stack` adds an axis, and \
                           `m[0, :]` takes a row of a matrix; `column_stack` joins columns and \
                           matrices, and `vstack` rows and matrices";

/// How the joining function `name` is called, for a hint.
fn join_example(name: &str) -> String {
    if JOINS_BY_NAME.contains(&name) {
        format!("for example `Array.{name}([a, b])`; it takes no axis")
    } else {
        format!("for example `Array.{name}([a, b])` or `Array.{name}([a, b], axis=1)`")
    }
}
