//! Columns of a frame that are one value of a class, not an array: a column of times is a `Time`
//! of many times, and one of positions a `SkyCoord` of many (decision 0100, roadmap 4.2.6.4 and
//! 4.2.6.5).
//!
//! An array's rows are chosen by the kernels of `<std>/frames.byn`. Here the class knows how, so
//! each operation on such a column is one call of a function of the library's file for the class,
//! `<std>/astrobaryon_table_times.byn` or `<std>/astrobaryon_table_positions.byn`: `length`,
//! `copied`, `masked`, `taken`, `element`, `gathered`, `repeated`, `joined`, `cells` and `unit`,
//! and for times, which have an order, `ranked` and `keyed`. The names are the same in both, so
//! only [`Builder::object_call`] knows which class it is. Each function borrows what it is given
//! and returns a new value. A column built from a list of its elements, of times, positions or
//! values that may be `None`, is made here too.

use crate::builder::Builder;
use crate::frames::erase;
use mir::{Argument, Callee, Local, Operand, Place, TerminatorKind};
use syntax::NodeId;
use types::{Column, Type, TypeKind};

/// The library's file of functions for a column of times.
const TIMES: &str = "astrobaryon_table_times";
/// The library's file of functions for a column of positions.
const POSITIONS: &str = "astrobaryon_table_positions";

impl<'db> Builder<'db> {
    /// Whether a column whose elements, or whose stored value, are of type `ty` is one value of a
    /// class. The checker lets no class into a frame but those this module knows and Python's
    /// dates, whose classes have no type argument and whose column is an array (the `dates`
    /// module).
    pub(crate) fn is_object(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Struct(class) if !class.arguments.is_empty())
    }

    /// Whether a column whose elements, or whose stored value, are of type `ty`, a class a column
    /// may hold, is one of sky positions; it is one of times otherwise.
    pub(crate) fn is_position(&self, ty: Type<'db>) -> bool {
        let TypeKind::Struct(class) = ty.kind(self.db) else {
            return false;
        };
        let source = class.file.source(self.db);
        let tree = self.db.parse(class.file).tree();
        tree.text(class.name, source.text()) == "SkyCoord"
    }

    /// Calls the function `name` of the library's file for a column of the class of `ty`, borrowing
    /// each of `arguments`, and gives the temporary of type `returns` that holds its result, which
    /// the caller owns. `None` after reporting at `node` that the library is missing.
    pub(crate) fn object_call(
        &mut self,
        (name, ty): (&str, Type<'db>),
        arguments: Vec<Place>,
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let file = if self.is_position(ty) {
            POSITIONS
        } else {
            TIMES
        };
        let Some(item) = self.library_function(file, name) else {
            self.unsupported(node, "a column of a class without the standard library");
            return None;
        };
        let result = self.temporary(returns, node);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments: Vec::new(),
            },
            arguments: arguments.into_iter().map(Argument::Borrow).collect(),
            destination: Place::from(result),
            target: next,
            error: None,
        });
        Some(result)
    }

    /// A whole number for each element of the column of `element`s at `values`, in their order and
    /// the same for equal ones, by which rows are grouped, joined and compared: of the times of a
    /// column, where those that differ only by the rounding of a change of scale are equal, or of
    /// Python's dates and spans ([`Builder::dated_ranks`]). `None` for a column of any other type,
    /// and after a report. The array is dropped when the statement ends. Cost: a sort of the
    /// times, or one pass over the dates.
    pub(crate) fn object_ranks(
        &mut self,
        values: &Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Place> {
        if let Some(dated) = self.dated(element) {
            return self.dated_ranks(values.clone(), dated, node);
        }
        if !self.is_object(element) {
            return None;
        }
        let positions = self.positions_type();
        let ranks = self.object_call(("keyed", element), vec![values.clone()], positions, node)?;
        self.drop_later(ranks);
        Some(Place::from(ranks))
    }

    /// The type a column of `element`s, a class a column may hold, is stored as.
    fn stored_column(&self, element: Type<'db>) -> Type<'db> {
        let column = Column {
            name: String::new(),
            element,
        };
        erase(self.db, column.array(self.db))
    }

    /// The elements of a key of an outer join from both frames, `sides` with the left frame's
    /// first, at the positions `rows` of the pairs in each: the left frame's where a pair has a
    /// left row, and otherwise the right frame's. They are times, or Python's dates and spans. The
    /// caller owns the new column. `None` after a report.
    pub(crate) fn either_object(
        &mut self,
        sides: &[Place; 2],
        element: Type<'db>,
        rows: &[Place; 2],
        node: NodeId,
    ) -> Option<Local> {
        let (int, positions) = (self.int_type(), self.positions_type());
        let stored = self.stored_column(element);
        let left = sides[0].clone();
        let count = if self.is_object(element) {
            self.object_call(("length", element), vec![left], int, node)?
        } else {
            let count = self.length(&left, stored, 0, node);
            self.held(int, count, node)
        };
        let both = self.objects_joined(sides, element, node)?;
        self.drop_later(both);
        let arguments = vec![rows[0].clone(), rows[1].clone(), Place::from(count)];
        let rows = self.frame_call("either_rows", Vec::new(), arguments, positions, node)?;
        self.drop_later(rows);
        let arguments = vec![Place::from(both), Place::from(rows)];
        if self.is_object(element) {
            return self.object_call(("taken", element), arguments, stored, node);
        }
        self.frame_call("taken", vec![element], arguments, stored, node)
    }

    /// The columns of two frames, `sides` with the left frame's first, end to end as a new column
    /// of `element`s, which the caller owns: times in the scale of the left frame's, or Python's
    /// dates and spans. `None` for a column of any other type, and after a report.
    pub(crate) fn objects_joined(
        &mut self,
        sides: &[Place; 2],
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        if self.is_object(element) {
            let stored = self.stored_column(element);
            return self.object_call(("joined", element), sides.to_vec(), stored, node);
        }
        self.dated(element)?;
        self.dates_joined(sides.to_vec(), element, node)
    }

    /// The result of [`Builder::object_call`] as an operand that moves it out of its temporary.
    pub(crate) fn object_result(
        &mut self,
        (name, ty): (&str, Type<'db>),
        arguments: Vec<Place>,
        returns: Type<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let result = self.object_call((name, ty), arguments, returns, node)?;
        Some(Operand::Move(Place::from(result)))
    }

    /// The stored form of `column` built from `items`, a list of its elements: the times or
    /// positions of a column of them, or the values and the validity bitmap of a column that may
    /// hold `None`. The cost is one pass over the list. `None` after an error is reported.
    pub(crate) fn column_of_items(
        &mut self,
        items: Local,
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let stored = erase(self.db, column.array(self.db));
        let items = Place::from(items);
        if self.is_object(column.element) {
            return self.object_result(("gathered", stored), vec![items], stored, node);
        }
        let TypeKind::Optional(element) = *column.element.kind(self.db) else {
            self.unsupported(node, "a column of this type");
            return None;
        };
        let parts = if matches!(element.kind(self.db), TypeKind::Str) {
            self.frame_call("text_optional_parts", Vec::new(), vec![items], stored, node)
        } else {
            let Some(filler) = self.filler(element) else {
                self.unsupported(node, "a column with missing values of this type");
                return None;
            };
            let filler = Place::from(self.held(element, Operand::Constant(filler), node));
            self.frame_call(
                "optional_parts",
                vec![element],
                vec![items, filler],
                stored,
                node,
            )
        };
        parts.map(|parts| Operand::Move(Place::from(parts)))
    }
}
