//! Frames (decision 0045): a `DataFrame` is stored as a tuple of its columns, each an `Array`
//! of rank 1, or the two buffers of a text array for a column of `str`, so this module is the
//! only place after the checker that knows a frame from a tuple.
//!
//! [`erase`] replaces every frame type by its tuple. The builder applies it to each type it
//! takes from the checker, so the body it builds, and with it every later stage, stores,
//! moves, borrows and frees a frame as a tuple of arrays. Where lowering must know the columns
//! by name, to find `trades.price` in the tuple, it reads the type the checker gave
//! ([`Builder::frame_columns`]).

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Argument, Builtin, Callee, TerminatorKind};
use mir::{Constant, ConstantValue, Local, Operand, Piece, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Float, FormatSpec, Nominal, Primitive, Type, TypeDb, TypeKind};

/// `ty` with every `DataFrame` type in it replaced by the tuple of arrays that stores it
/// ([`Type::frame_storage`]), every text array, `Array[str, 1]`, by the tuple of its two
/// buffers ([`Type::text_storage`]), and every array with missing values, `Array[T | None, 1]`,
/// by the tuple of its values and validity bitmap ([`Type::optional_storage`]), every quantity
/// by its number type and every unit by `f64` (decision 0078). A type with none of them in it
/// comes back unchanged.
///
/// A union's members are erased in place, in the order they have: a member cannot be a frame
/// (the checker rejects it), but it can hold one, as `Box[DataFrame[Row]]` does, and its
/// erased value must then match the erased member it is stored as (roadmap 1.9.1090). The
/// list is not sorted again, so a member keeps the position, and the tag, the checker gave it.
pub(crate) fn erase<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Type<'db> {
    let map = |ty: Type<'db>| erase(db, ty);
    let all = |types: &[Type<'db>]| types.iter().map(|&ty| map(ty)).collect::<Vec<_>>();
    let nominal = |nominal: &Nominal<'db>| Nominal {
        arguments: all(&nominal.arguments),
        ..nominal.clone()
    };
    let kind = match ty.kind(db) {
        TypeKind::DataFrame { .. } => return ty.frame_storage(db).map_or(ty, map),
        TypeKind::TextArray => return ty.text_storage(db).unwrap_or(ty),
        TypeKind::OptionalArray(_) => return ty.optional_storage(db).unwrap_or(ty),
        // Units are checked and gone (decision 0078): a quantity is its number, and a unit
        // read as a value is the number one.
        TypeKind::Quantity { value, .. } => return map(*value),
        TypeKind::Unit(_) => {
            return Type::new(db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        }
        TypeKind::Primitive(_)
        | TypeKind::Str
        | TypeKind::None
        | TypeKind::Array { .. }
        | TypeKind::DeviceArray { .. }
        | TypeKind::Fixed { .. }
        | TypeKind::Standard(_)
        | TypeKind::Parameter { .. }
        | TypeKind::Unknown => return ty,
        // Only a lambda's captures are stored; the signature stays as written, as a named
        // function's does.
        TypeKind::Function { captures, .. } if captures.is_empty() => return ty,
        TypeKind::Function {
            item,
            type_arguments,
            callable,
            captures,
        } => TypeKind::Function {
            item: *item,
            type_arguments: type_arguments.clone(),
            callable: *callable,
            captures: all(captures),
        },
        TypeKind::Tuple(items) => TypeKind::Tuple(all(items)),
        TypeKind::Union(members) => TypeKind::Union(all(members)),
        TypeKind::Unpacked(pack) => TypeKind::Unpacked(map(*pack)),
        TypeKind::List(item) => TypeKind::List(map(*item)),
        TypeKind::Dict { key, value } => TypeKind::Dict {
            key: *key,
            value: map(*value),
        },
        TypeKind::Optional(value) => TypeKind::Optional(map(*value)),
        TypeKind::Struct(class) => TypeKind::Struct(nominal(class)),
        TypeKind::Enum(class) => TypeKind::Enum(nominal(class)),
        TypeKind::Callable {
            parameters,
            modes,
            returns,
        } => TypeKind::Callable {
            parameters: all(parameters),
            modes: modes.clone(),
            returns: map(*returns),
        },
        TypeKind::Fallible { value, errors } => TypeKind::Fallible {
            value: map(*value),
            errors: errors.clone(),
        },
    };
    Type::new(db, kind)
}

impl<'db> Builder<'db> {
    /// The columns of the frame the expression `node` gives as the checker found them, units
    /// included; `None` when it is not a frame.
    pub(crate) fn checked_columns(&self, node: NodeId) -> Option<&'db [Column<'db>]> {
        match self.typed.expression(node)?.kind(self.db) {
            TypeKind::DataFrame { columns, .. } => Some(columns),
            _ => None,
        }
    }

    /// The columns of the frame the expression `node` gives, from the type the checker found,
    /// each as it is stored: a column with a unit is one of plain floats here (decision 0100).
    /// `None` when it is not a frame.
    pub(crate) fn frame_columns(&self, node: NodeId) -> Option<&'db [Column<'db>]> {
        let TypeKind::DataFrame { columns, row } = self.typed.expression(node)?.kind(self.db)
        else {
            return None;
        };
        // Types are interned, so the erased columns live as long as the database, as the
        // checker's do.
        let erased = Type::new(
            self.db,
            TypeKind::DataFrame {
                columns: columns
                    .iter()
                    .map(|column| column.map(|ty| erase(self.db, ty)))
                    .collect(),
                row: *row,
            },
        );
        match erased.kind(self.db) {
            TypeKind::DataFrame { columns, .. } => Some(columns),
            _ => None,
        }
    }

    /// The position, in the tuple that stores the frame `value`, of the column that `node`
    /// reads from it: `value.price` or `value["price"]`. `None` when `value` is not a frame or
    /// `node` reads no column of it.
    pub(crate) fn column_position(&self, value: NodeId, node: NodeId) -> Option<u32> {
        let columns = self.frame_columns(value)?;
        let name = match self.tree.kind(node) {
            SyntaxKind::Attribute => self.text_of(self.tree.child(node, Role::Attribute)?),
            SyntaxKind::Subscript => {
                let index = self.tree.child(node, Role::Index)?;
                let text = self.text_of(index);
                (self.tree.kind(index) == SyntaxKind::StringLiteral)
                    .then(|| text.get(1..text.len().checked_sub(1)?))??
            }
            _ => return None,
        };
        // `shape` and `columns` are the frame's own attributes, which hide a column of the
        // same name, as in pandas; `df["shape"]` reaches the column.
        if self.is_frame_attribute(node) {
            return None;
        }
        let position = columns.iter().position(|column| column.name == name)?;
        u32::try_from(position).ok()
    }

    /// The place of the column that `node` reads from a frame, `df.price` or `df["price"]`:
    /// that item of the frame's tuple. `None` when `node` reads no column.
    pub(crate) fn column(&mut self, node: NodeId) -> Option<Place> {
        let value = self.tree.child(node, Role::Value)?;
        let position = self.column_position(value, node)?;
        let frame = self.borrow(value);
        Some(frame.project(Projection::Field(position)))
    }

    /// Whether `node` reads `shape` or `columns` of a frame: values computed at each read,
    /// which name no place.
    pub(crate) fn is_frame_attribute(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.frame_columns(value).is_some())
            && self
                .tree
                .child(node, Role::Attribute)
                .is_some_and(|name| matches!(self.text_of(name), "shape" | "columns"))
    }

    /// `df.shape`, the tuple of the number of rows and the number of columns, or `df.columns`,
    /// a new list of the column names, into `place`.
    pub(crate) fn frame_attribute(&mut self, place: Place, node: NodeId) {
        let ty = self.ty(node);
        let (Some(value), Some(name)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Attribute),
        ) else {
            return;
        };
        let Some(columns) = self.frame_columns(value) else {
            return;
        };
        if self.text_of(name) == "columns" {
            // The names are known when compiling, but the frame is still computed, so a call
            // that gives it runs, and its errors are raised (roadmap 1.9.1146).
            self.borrow(value);
            let text = Type::new(self.db, TypeKind::Str);
            let names = columns
                .iter()
                .map(|column| {
                    Operand::Constant(Constant {
                        ty: text,
                        value: ConstantValue::Str(column.name.clone()),
                    })
                })
                .collect();
            return self.assign(place, Rvalue::Aggregate(ty, names), node);
        }
        let rows = self.frame_length(value, node);
        let count = i128::try_from(columns.len()).unwrap_or(i128::MAX);
        let count = Operand::Constant(Constant::integer(self.int_type(), count));
        self.assign(place, Rvalue::Aggregate(ty, vec![rows, count]), node);
    }

    /// The number of rows of the frame `value`: the length of its first column, since all
    /// its columns have one length.
    pub(crate) fn frame_length(&mut self, value: NodeId, node: NodeId) -> Operand<'db> {
        let stored = self.stored_columns(self.ty(value));
        let frame = self.borrow(value);
        let first = frame.project(Projection::Field(0));
        self.column_length(first, stored.first().copied(), node)
    }

    /// The types of the columns of a frame as it is stored, `ty` being its erased type: the
    /// items of its tuple. Empty when `ty` is not a tuple.
    fn stored_columns(&self, ty: Type<'db>) -> Vec<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Tuple(columns) => columns.clone(),
            _ => Vec::new(),
        }
    }

    /// `DataFrame({"price": prices, "volume": volumes})` into `place`: the arrays move into
    /// the frame's tuple in the order written, then each column's length is checked against
    /// the first one's, so a frame never holds columns of two lengths. A column of another
    /// length panics, as arrays of two lengths do in arithmetic.
    pub(crate) fn frame_new(&mut self, place: &Place, table: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let entries: Vec<NodeId> = self.tree.children_with(table, Role::Item).collect();
        let mut columns = Vec::with_capacity(entries.len());
        for entry in entries {
            let Some(value) = self.tree.child(entry, Role::Value) else {
                return self.unsupported(entry, "this column");
            };
            columns.push(self.operand(value));
        }
        self.assign(place.clone(), Rvalue::Aggregate(ty, columns), node);
        let stored = self.stored_columns(ty);
        let mut first = None;
        for (position, &column) in (0_u32..).zip(&stored) {
            let field = place.clone().project(Projection::Field(position));
            let found = self.column_length(field, Some(column), node);
            match &first {
                Some(first) => self.same_length(0, Operand::clone(first), found, node),
                None => first = Some(found),
            }
        }
    }

    /// Whether `node` reads a column of a frame, `df.price` or `df["price"]`.
    pub(crate) fn is_column(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Value)
            .is_some_and(|value| self.column_position(value, node).is_some())
    }

    /// `df["price"] = values` or `df.price = values`: the new array replaces the column, after
    /// a check that it has the frame's number of rows, so the columns keep one length. The
    /// value is computed first and the old column is dropped, as in any assignment.
    pub(crate) fn column_store(&mut self, target: NodeId, value: NodeId) {
        let ty = self.ty(target);
        let Some(column) = self.column(target) else {
            return;
        };
        let new = self.temporary(ty, value);
        self.write(Place::from(new), ty, value);
        let expected = self.column_length(column.clone(), Some(ty), target);
        let found = self.column_length(Place::from(new), Some(ty), target);
        self.same_length(0, expected, found, target);
        self.replace(column, Operand::Move(Place::from(new)), target);
    }

    /// `df.copy()` into `place`: a new frame holding a copy of each column of `frame`.
    pub(crate) fn frame_copy(&mut self, place: Place, frame: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let TypeKind::Tuple(arrays) = ty.kind(self.db) else {
            return self.unsupported(node, "`copy` of this value");
        };
        let source = self.borrow(frame);
        let mut columns = Vec::with_capacity(arrays.len());
        for (position, &array) in (0_u32..).zip(arrays) {
            let column = source.clone().project(Projection::Field(position));
            columns.push(self.column_copy(column, array, node));
        }
        self.assign(place, Rvalue::Aggregate(ty, columns), node);
    }

    /// A copy of the column at `column`, stored as `stored`: a copy of the array, or of both
    /// buffers of a text column, which is stored as a tuple of the two, or of the values and
    /// the validity bitmap of a column that may hold `None`, whose values are a tuple too
    /// when they are text, or of the times of a column of them.
    pub(crate) fn column_copy(
        &mut self,
        column: Place,
        stored: Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        if self.is_object(stored) {
            let copy = self.object_result(("copied", stored), vec![column.clone()], stored, node);
            return copy.unwrap_or(Operand::Copy(column));
        }
        let TypeKind::Tuple(buffers) = stored.kind(self.db) else {
            let copy = self.copy_view(column, stored, node);
            return Operand::Move(Place::from(copy));
        };
        let mut copies = Vec::with_capacity(buffers.len());
        for (position, &buffer) in (0_u32..).zip(buffers) {
            let source = column.clone().project(Projection::Field(position));
            copies.push(self.column_copy(source, buffer, node));
        }
        let whole = self.temporary(stored, node);
        self.assign(Place::from(whole), Rvalue::Aggregate(stored, copies), node);
        Operand::Move(Place::from(whole))
    }

    /// Whether `node` reads a row of a frame, `df[i]`: a subscript of a frame that names no
    /// column. It is a new struct at each read, so it names no place.
    pub(crate) fn is_frame_row(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.frame_columns(value).is_some())
            && !self.is_column(node)
    }

    /// `df[i]` into `place`: a struct holding element `i` of each column, in the schema's
    /// order, which is the struct's field order, a field of `str` as its own copy of the
    /// text ([`Builder::row_field`]). The index is checked against the number of
    /// rows as an array index is, and a negative literal counts from the end.
    pub(crate) fn frame_row(&mut self, place: Place, node: NodeId) {
        let ty = self.ty(node);
        let (Some(value), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        let Some(columns) = self.frame_columns(value) else {
            return;
        };
        if self.tree.kind(index) == SyntaxKind::List {
            return self.frame_select(place, value, node);
        }
        if self.tree.kind(index) == SyntaxKind::Slice
            || self.is_array(self.ty(index))
            || self.optional_array_element(index).is_some()
        {
            return self.frame_rows(place, value, index, node);
        }
        let frame = self.borrow(value);
        let count = self.counted_rows(value, &frame, node);
        let count = Operand::Copy(Place::from(count));
        let row = self.index_within(Some(count), 0, index, false);
        let fields = (0_u32..)
            .zip(columns)
            .map(|(position, column)| {
                let values = frame.clone().project(Projection::Field(position));
                self.row_field(values, column, row, node)
            })
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, fields), node);
    }

    /// The value of row `row` of `column`, whose values are at `values`, for a field of the
    /// struct of one row: a copy of the element, for a column that may hold `None` the
    /// element or `None`, and for a column of `str` a new `str` that
    /// owns a copy of the element's bytes, since the struct may outlive the frame. `row` is
    /// inside the column. Cost for a column of `str`: one allocation.
    pub(crate) fn row_field(
        &mut self,
        values: Place,
        column: &Column<'db>,
        row: Local,
        node: NodeId,
    ) -> Operand<'db> {
        if let &TypeKind::Optional(element) = column.element.kind(self.db) {
            // A column that may hold `None` gives the field a `T | None`: the library's
            // `optional_element` reads the value or, where the validity bit is 0, `None`.
            let arguments = vec![
                values.clone().project(Projection::Field(VALUES)),
                values.clone().project(Projection::Field(VALIDITY)),
                Place::from(row),
            ];
            if matches!(element.kind(self.db), TypeKind::Str) {
                // The field owns a copy of the text, as a field of `str` does.
                let name = "text_optional_element";
                let read = self.frame_call(name, Vec::new(), arguments, column.element, node);
                return match read {
                    Some(read) => Operand::Move(Place::from(read)),
                    None => Operand::Copy(values),
                };
            }
            let types = vec![element];
            return match self.frame_call("optional_element", types, arguments, column.element, node)
            {
                Some(read) => Operand::Copy(Place::from(read)),
                None => Operand::Copy(values.project(Projection::Index(vec![row]))),
            };
        }
        if self.is_object(column.element) {
            let arguments = vec![values.clone(), Place::from(row)];
            let read =
                self.object_result(("element", column.element), arguments, column.element, node);
            return read.unwrap_or(Operand::Copy(values));
        }
        if !matches!(column.element.kind(self.db), TypeKind::Str) {
            return Operand::Copy(values.project(Projection::Index(vec![row])));
        }
        let view = self.text_array_element(&values, row, node);
        let owned = self.temporary(column.element, node);
        let pieces = vec![Piece::Value(view, FormatSpec::default())];
        self.assign(Place::from(owned), Rvalue::Format(pieces), node);
        Operand::Move(Place::from(owned))
    }

    /// `DataFrame(rows)` into `place`, where `rows` is a list of the struct that names the
    /// frame's rows: one new array per field, of the list's length, filled in one pass over
    /// the list, so the cost is one read of the list and one write of the frame. A field of
    /// `str` becomes a text column in two more passes over the list
    /// ([`Builder::text_array_of`]), which copy the text. A field that may be `None`, or is a
    /// `Time`, is gathered into a list in the pass, from which [`Builder::column_of_items`]
    /// builds the column: one more pass, and the list, freed when the statement ends.
    pub(crate) fn frame_from_rows(&mut self, place: Place, rows: NodeId, node: NodeId) {
        let ty = self.ty(node);
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "this `DataFrame`");
        };
        let list = self.borrow(rows);
        let length = self.temporary(self.int_type(), node);
        self.assign(Place::from(length), Rvalue::Length(list.clone(), 0), node);
        let length = Operand::Copy(Place::from(length));
        // A column of numbers is a new array filled in the pass below; a column of `str` is
        // built from the rows' field in two passes of its own; a column that may hold `None`
        // is built after the pass from a list of the rows' field, which the pass fills.
        let arrays: Vec<_> = (0_u32..)
            .zip(columns)
            .map(|(position, column)| {
                let array = erase(self.db, column.array(self.db));
                let local = self.temporary(array, node);
                let mut items = None;
                match column.element.kind(self.db) {
                    TypeKind::Str => {
                        let field = (&list, Some(position));
                        self.text_array_of(&Place::from(local), field, length.clone(), array, node);
                    }
                    TypeKind::Optional(_) | TypeKind::Struct(_) => {
                        let gathered = Type::new(self.db, TypeKind::List(column.element));
                        let fields = self.temporary(gathered, node);
                        let empty = Rvalue::Aggregate(gathered, Vec::new());
                        self.assign(Place::from(fields), empty, node);
                        self.drop_later(fields);
                        items = Some(fields);
                    }
                    _ => {
                        let lengths = vec![length.clone()];
                        self.assign(Place::from(local), Rvalue::NewArray(array, lengths), node);
                    }
                }
                (local, column, items)
            })
            .collect();
        let nothing = self.temporary(Type::new(self.db, TypeKind::None), node);
        self.loop_nest(&[length], &mut Vec::new(), node, &mut |builder, indices| {
            let row = list.clone().project(Projection::Index(indices.to_vec()));
            for (position, &(array, column, items)) in (0_u32..).zip(&arrays) {
                let field = row.clone().project(Projection::Field(position));
                if let Some(items) = items {
                    // Text is copied for the list, which owns its items.
                    let item = if builder.holds_text(column.element) {
                        let name = "text_copied";
                        let fields = vec![field];
                        match builder.frame_call(name, Vec::new(), fields, column.element, node) {
                            Some(copy) => Operand::Move(Place::from(copy)),
                            None => return,
                        }
                    } else {
                        Operand::Copy(field)
                    };
                    builder.then(node, |next| TerminatorKind::Call {
                        callee: Callee::Builtin(Builtin::Append),
                        arguments: vec![Argument::InOut(Place::from(items)), Argument::Owned(item)],
                        destination: Place::from(nothing),
                        target: next,
                        error: None,
                    });
                } else if !matches!(column.element.kind(builder.db), TypeKind::Str) {
                    let element = Place::from(array).project(Projection::Index(indices.to_vec()));
                    builder.assign(element, Rvalue::Use(Operand::Copy(field)), node);
                }
            }
        });
        for &(array, column, items) in &arrays {
            let Some(items) = items else {
                continue;
            };
            let Some(gathered) = self.column_of_items(items, column, node) else {
                return;
            };
            self.assign(Place::from(array), Rvalue::Use(gathered), node);
        }
        let columns = arrays
            .into_iter()
            .map(|(array, _, _)| Operand::Move(Place::from(array)))
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, columns), node);
    }
}
