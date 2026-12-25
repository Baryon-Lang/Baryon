//! Taking the missing values out (decision 0045, part 3, roadmap 3.13.6): `dropna()` and
//! `fillna(value)` of an array with missing values and of a frame, and the reductions of an
//! array that skip them, `count`, `sum`, `mean`, `min` and `max`. The rows of a column that
//! may hold `None` are chosen here too ([`Builder::chosen_column`]).
//!
//! The result holds no `None`, so it is stored as a plain array: `dropna` chooses the values
//! whose validity bit is set, through the mask the library's `missing` makes and the
//! [`Builder::chosen_values`] every choice of rows uses, and `fillna` copies the values and
//! writes the value where a bit is clear, in the library's `filled`
//! (`<std>/frame_missing.byn`, decision 0038). A frame does the same for each column that may
//! hold `None`, with one mask for all of them, and copies or chooses from its other columns.
//!
//! In a column of floats a NaN is missing beside a `None`, as in pandas (roadmap 3.13.43): the
//! `frame_numbers` module takes those.

use crate::builder::Builder;
use crate::frame_distinct::Key;
use crate::frame_numbers::Floats;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{
    BinaryOperator, Constant, ConstantValue, Local, Operand, Place, Projection, Rvalue,
    TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `values.dropna()` on the array with missing values `array`, into `place`: a new
    /// `Array[T, 1]` of the elements that are there, in order. Cost: one pass over the
    /// bitmap for a mask of one byte for each element, dropped when the statement ends, and
    /// one pass that copies the values kept.
    pub(crate) fn optional_array_dropped(&mut self, place: Place, array: NodeId, node: NodeId) {
        if let Some(floats) = self.floats_of(array) {
            if let Some(kept) = self.numbers_of(&floats, node) {
                self.assign(place, Rvalue::Use(Operand::Move(Place::from(kept))), node);
            }
            return;
        }
        let Some(element) = self.optional_array_element(array) else {
            return self.unsupported(node, "`dropna` of this value");
        };
        let base = self.borrow(array);
        let length = self.optional_array_length(&base, element, node);
        let bits = base.clone().project(Projection::Field(VALIDITY));
        let Some(mask) = self.validity_mask(bits, length, false, node) else {
            return;
        };
        self.drop_later(mask);
        let values = base.project(Projection::Field(VALUES));
        let arguments = vec![values, Place::from(mask)];
        if let Some(kept) = self.values_call("masked", element, arguments, node) {
            self.assign(place, Rvalue::Use(Operand::Move(Place::from(kept))), node);
        }
    }

    /// `values.fillna(value)` on the array with missing values `array`, into `place`: a new
    /// `Array[T, 1]` with `value` where an element was `None`, or NaN in an array of floats.
    /// Cost: a copy of the values and one pass over the bitmap.
    pub(crate) fn optional_array_filled(
        &mut self,
        place: Place,
        array: NodeId,
        value: NodeId,
        node: NodeId,
    ) {
        if let Some(floats) = self.floats_of(array) {
            let value = self.keyword_value(value);
            let value = self.borrowed_fill(value, floats.element);
            if let Some(filled) = self.numbers_filled(&floats, value, node) {
                self.assign(place, Rvalue::Use(filled), node);
            }
            return;
        }
        let Some(element) = self.optional_array_element(array) else {
            return self.unsupported(node, "`fillna` of this value");
        };
        let base = self.borrow(array);
        let value = self.keyword_value(value);
        let value = self.borrowed_fill(value, element);
        if let Some(filled) = self.none_filled(&base, element, value, node) {
            self.assign(place, Rvalue::Use(filled), node);
        }
    }

    /// The fill value `node` of `fillna`, converted to `to`: read where it is, as the checker
    /// takes it, borrowed. Reading it as an operand moved a narrowed variable's field out of the
    /// variable, `fillna(ob.s)`, and freed it at the statement's end while the variable still
    /// held it (roadmap 1.9.1149).
    fn borrowed_fill(&mut self, node: NodeId, to: Type<'db>) -> Operand<'db> {
        let found = self.ty(node);
        let borrowed = Operand::Copy(self.borrow(node));
        self.convert(borrowed, found, to, node)
    }

    /// A new `Array[element, 1]` of the values of the array with missing values at `base`,
    /// with `value` where an element is `None`: the library's `filled`. `None` after a
    /// report.
    pub(crate) fn none_filled(
        &mut self,
        base: &Place,
        element: Type<'db>,
        value: Operand<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let value = Place::from(self.held(element, value, node));
        let values = base.clone().project(Projection::Field(VALUES));
        let bits = base.clone().project(Projection::Field(VALIDITY));
        let arguments = vec![values, bits, value];
        let filled = self.values_call("filled", element, arguments, node)?;
        Some(Operand::Move(Place::from(filled)))
    }

    /// The two keys that stand for the column that may hold `None` stored at `column`, whose
    /// values are `element`s, where rows are compared: the library's `absence`, 0 for a
    /// value and 1 for `None`, and the values with the filler where one is `None`, a `bool`
    /// as the integers 0 and 1. Two rows match in both exactly when both hold `None` or both
    /// hold the same value, so a `None` equals a `None`, as pandas compares rows for
    /// `drop_duplicates`. Both arrays are dropped when the statement ends. `None` after a
    /// report.
    pub(crate) fn optional_keys(
        &mut self,
        column: &Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<[Key<'db>; 2]> {
        let int = self.int_type();
        let flags = self.absence(column, element, node)?;
        if matches!(element.kind(self.db), TypeKind::Str) {
            // The values hold an empty text under each `None`, and the flags tell that from
            // a row whose text is empty.
            let values = column.clone().project(Projection::Field(VALUES));
            let codes = self.text_codes(values, node)?;
            return Some([(Place::from(flags), int), (codes, int)]);
        }
        let filler = Operand::Constant(self.filler(element)?);
        let Operand::Move(values) = self.none_filled(column, element, filler, node)? else {
            return None;
        };
        let local = values.local;
        self.drop_later(local);
        let values = match element.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => {
                (self.converted(values, element, int, node), int)
            }
            _ => (values, element),
        };
        Some([(Place::from(flags), int), values])
    }

    /// The library's `absence` for the column that may hold `None` stored at `column`, whose
    /// values are `element`s: a new array of 0 for each row that has a value and 1 for each
    /// `None`, so a sort by it puts each `None` last. It is dropped when the statement
    /// ends. `None` after a report.
    pub(crate) fn absence(
        &mut self,
        column: &Place,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Local> {
        let count = self.optional_array_length(column, element, node);
        let count = Place::from(self.held(self.int_type(), count, node));
        let bits = column.clone().project(Projection::Field(VALIDITY));
        let positions = self.positions_type();
        let flags = self.frame_call("absence", Vec::new(), vec![bits, count], positions, node)?;
        self.drop_later(flags);
        Some(flags)
    }

    /// `names.min()` or `names.max()`, the largest when `largest`, of the array of text with
    /// missing values stored as `values` and `bits`, into `place`: a new `str`, a copy of the
    /// text that comes first or last by Python's `<` among those that are there, of which
    /// the caller has checked there is one. The texts that are there are gathered into a
    /// text array, freed when the statement ends, and the library's `text_extreme` scans it.
    fn optional_text_extreme(
        &mut self,
        place: Place,
        largest: bool,
        (values, bits): (Place, Place),
        node: NodeId,
    ) {
        let texts = erase(self.db, Type::new(self.db, TypeKind::TextArray));
        let arguments = vec![values, bits];
        let Some(there) = self.frame_call("text_present", Vec::new(), arguments, texts, node)
        else {
            return;
        };
        self.drop_later(there);
        let boolean = self.boolean_type();
        let largest = Operand::Constant(Constant {
            ty: boolean,
            value: ConstantValue::Bool(largest),
        });
        let largest = Place::from(self.held(boolean, largest, node));
        let text = Type::new(self.db, TypeKind::Str);
        let arguments = vec![Place::from(there), largest];
        let Some(result) = self.frame_call("text_extreme", Vec::new(), arguments, text, node)
        else {
            return;
        };
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(result))), node);
    }

    /// `values.count()`, `sum()`, `min()`, `max()`, `mean()`, `var()` or `std()`, the method
    /// `method`, on the array with missing values `array`, into `place`: the reduction of the
    /// elements that are there.
    ///
    /// `sum`, `mean`, `var` and `std` gather those elements into a new array, freed when the
    /// statement ends, and reduce it as any array is reduced ([`Builder::sum_of`],
    /// [`Builder::statistic_of`]), so a float sum has the bits of `values.dropna().sum()`.
    /// The mean, the variance and the standard deviation are NaN when no element is there,
    /// as those of an empty array are. `min` and `max` scan in the
    /// library after a check that an element is there, and panic as they do on an empty
    /// array when none is.
    pub(crate) fn optional_array_reduced(
        &mut self,
        place: Place,
        method: &str,
        array: NodeId,
        node: NodeId,
    ) {
        let Some(element) = self.optional_array_element(array) else {
            return self.unsupported(node, "this reduction of an array with missing values");
        };
        let int = self.int_type();
        let result = self.ty(node);
        let base = self.borrow(array);
        let values = base.clone().project(Projection::Field(VALUES));
        let bits = base.clone().project(Projection::Field(VALIDITY));
        let length = self.optional_array_length(&base, element, node);
        let length = Place::from(self.held(int, length, node));
        if method == "count" && self.is_a_float(element) {
            let arguments = vec![values, bits];
            let count = self.frame_call("count_numbers", vec![element], arguments, int, node);
            if let Some(count) = count {
                self.assign(place, Rvalue::Use(Operand::Copy(Place::from(count))), node);
            }
            return;
        }
        let arguments = vec![bits.clone(), length.clone()];
        let Some(count) = self.frame_call("present_count", Vec::new(), arguments, int, node) else {
            return;
        };
        let count = Operand::Copy(Place::from(count));
        if method == "count" {
            return self.assign(place, Rvalue::Use(count), node);
        }
        if matches!(method, "min" | "max") {
            self.not_empty(std::slice::from_ref(&count), false, node);
            if matches!(element.kind(self.db), TypeKind::Str) {
                return self.optional_text_extreme(place, method == "max", (values, bits), node);
            }
            let Some(start) = self.filler(element) else {
                return self.unsupported(node, "this reduction of an array with missing values");
            };
            let start = Place::from(self.held(element, Operand::Constant(start), node));
            let boolean = self.boolean_type();
            let smallest = Constant {
                ty: boolean,
                value: ConstantValue::Bool(method == "min"),
            };
            let smallest = Place::from(self.held(boolean, Operand::Constant(smallest), node));
            let arguments = vec![values, bits, start, smallest];
            let found = self.frame_call("present_extreme", vec![element], arguments, element, node);
            if let Some(found) = found {
                self.assign(place, Rvalue::Use(Operand::Copy(Place::from(found))), node);
            }
            return;
        }
        // With no gap, the values are the elements that are there: nothing is gathered.
        let complete = Rvalue::Binary(BinaryOperator::Equal, count, Operand::Copy(length));
        let is_complete = self.temporary(self.boolean_type(), node);
        self.assign(Place::from(is_complete), complete, node);
        let (then, otherwise, after) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(
            Operand::Copy(Place::from(is_complete)),
            (then, otherwise),
            node,
        );
        self.start(then);
        self.elements_reduced(place.clone(), method, (&values, element, result), node);
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(otherwise);
        let parts = (values.clone(), bits.clone());
        let Some(there) = self.present_values(element, parts, node) else {
            return;
        };
        let there = Place::from(there);
        self.elements_reduced(place.clone(), method, (&there, element, result), node);
        self.terminate(TerminatorKind::Goto(after), node);
        self.start(after);
        if self.is_a_float(element) {
            let floats = Floats {
                element,
                values,
                bits: Some(bits),
            };
            self.unless_a_number(&place.clone(), node, |builder| {
                if let Some(numbers) = builder.numbers_of(&floats, node) {
                    builder.drop_later(numbers);
                    let numbers = Place::from(numbers);
                    builder.elements_reduced(place, method, (&numbers, element, result), node);
                }
            });
        }
    }

    /// `sum()`, `any()`, `all()`, `mean()`, `var()` or `std()`, the method `method`, of the
    /// array of `element`s at `there`, none of them missing, into `place`, whose type is
    /// `result`.
    fn elements_reduced(
        &mut self,
        place: Place,
        method: &str,
        (there, element, result): (&Place, Type<'db>, Type<'db>),
        node: NodeId,
    ) {
        let gathered = self.array_of(element);
        if method == "sum" {
            return self.sum_of(place, (there, gathered, result), node);
        }
        if matches!(method, "any" | "all") {
            return self.truth_of(place, method == "all", (there, gathered), node);
        }
        // The mean and the spread are those of the elements gathered, NaN when there are
        // none, as they are of an empty array.
        let (_, keywords) = self.call_arguments(node);
        let ddof = keywords
            .iter()
            .find(|(keyword, _)| *keyword == "ddof")
            .map(|&(_, value)| value);
        self.statistic_of(place, method, (there, gathered), ddof, node);
    }

    /// The elements of the column `column`, stored at `from`, that the library function
    /// `kernel.0` chooses with `kernel.1`: `masked` with a mask, or `taken` with positions.
    /// The caller owns the new column. `None` after a report.
    ///
    /// A column of `str` goes through `text_masked` or `text_taken`. A column that may hold
    /// `None` has its values chosen as any array's are, and its validity bitmap rebuilt for
    /// the rows chosen by `masked_bits` or `taken_bits`, so a `None` stays with its row.
    pub(crate) fn chosen_column(
        &mut self,
        from: Place,
        column: &Column<'db>,
        (function, by): (&str, &Place),
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let stored = erase(self.db, column.array(self.db));
        let chosen = match column.element.kind(self.db) {
            TypeKind::Str => {
                let name = format!("text_{function}");
                self.frame_call(&name, Vec::new(), vec![from, by.clone()], stored, node)?
            }
            TypeKind::Struct(_) if self.is_object(stored) => {
                self.object_call((function, stored), vec![from, by.clone()], stored, node)?
            }
            &TypeKind::Optional(element) => {
                let values = from.clone().project(Projection::Field(VALUES));
                let bits = from.project(Projection::Field(VALIDITY));
                let arguments = vec![values, by.clone()];
                let values = self.values_call(function, element, arguments, node)?;
                let bits = self.chosen_bitmap(function, bits, by.clone(), node)?;
                let parts = vec![
                    Operand::Move(Place::from(values)),
                    Operand::Move(Place::from(bits)),
                ];
                let whole = self.temporary(stored, node);
                self.assign(Place::from(whole), Rvalue::Aggregate(stored, parts), node);
                whole
            }
            _ if function == "masked" => {
                self.chosen_values(column.element, from, by.clone(), node)?
            }
            _ => {
                let types = vec![column.element];
                self.frame_call(function, types, vec![from, by.clone()], stored, node)?
            }
        };
        Some(Operand::Move(Place::from(chosen)))
    }

    /// The row positions `order` split by the validity bitmap of the column stored at
    /// `column`, which may hold `None`: those of the rows that have a value, then those of
    /// the rows that hold `None`, each in the order `order` has them. `sort_values` sorts the
    /// first and puts the second after it. Both are dropped when the statement ends. `None`
    /// after a report. Cost: two passes over `order` and two arrays of positions.
    pub(crate) fn split_missing(
        &mut self,
        column: &Place,
        order: Local,
        node: NodeId,
    ) -> Option<(Local, Local)> {
        let boolean = self.boolean_type();
        let positions = self.positions_type();
        let bits = column.clone().project(Projection::Field(VALIDITY));
        let mut halves = Vec::with_capacity(2);
        for wanted in [true, false] {
            let wanted = Constant {
                ty: boolean,
                value: ConstantValue::Bool(wanted),
            };
            let wanted = Place::from(self.held(boolean, Operand::Constant(wanted), node));
            let arguments = vec![bits.clone(), Place::from(order), wanted];
            let half =
                self.frame_call("valid_positions", Vec::new(), arguments, positions, node)?;
            self.drop_later(half);
            halves.push(half);
        }
        Some((halves[0], halves[1]))
    }

    /// `df.fillna(value)` on the frame `frame`, with `value` the one argument, into `place`:
    /// a new frame with the value in place of each `None` and NaN. One value, computed once,
    /// fills every column that may hold `None` and every column of floats a number suits; a
    /// dict fills the columns its keys name. Every other column is copied.
    pub(crate) fn frame_fillna(
        &mut self,
        place: Place,
        frame: NodeId,
        value: NodeId,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let stored = match self.ty(frame).kind(self.db) {
            TypeKind::Tuple(stored) => stored.as_slice(),
            _ => &[],
        };
        let (Some(columns), Some(results)) = (self.frame_columns(frame), self.frame_columns(node))
        else {
            return;
        };
        let value = self.keyword_value(value);
        let table = self.tree.kind(value) == SyntaxKind::Dictionary;
        // A text or a `bool` leaves a column of floats alone, as the checker has it.
        let fills_floats = !table
            && !matches!(
                self.ty(value).kind(self.db),
                TypeKind::Str | TypeKind::Primitive(Primitive::Bool)
            );
        let fills = fills_floats || columns.iter().zip(results).any(|(old, new)| old != new);
        // One value is computed once, before any column is read, and converted for each
        // column it fills.
        let single = (!table && fills).then(|| {
            let found = self.ty(value);
            let operand = self.borrowed_fill(value, found);
            (self.held(found, operand, value), found)
        });
        let source = self.borrow(frame);
        let mut filled = Vec::with_capacity(columns.len());
        for (((position, column), result), &array) in
            (0_u32..).zip(columns).zip(results).zip(stored)
        {
            let from = source.clone().project(Projection::Field(position));
            let floats = self.floats_at(&from, column.element);
            let element = match (column.element.kind(self.db), &floats) {
                (&TypeKind::Optional(element), _) if column != result => element,
                (TypeKind::Optional(_), _) | (_, None) => {
                    filled.push(self.column_copy(from, array, node));
                    continue;
                }
                (_, Some(_))
                    if !fills_floats
                        && (!table || self.fill_entry(value, &column.name).is_none()) =>
                {
                    filled.push(self.column_copy(from, array, node));
                    continue;
                }
                (_, Some(floats)) => floats.element,
            };
            let operand = match single {
                Some((held, found)) => {
                    self.convert(Operand::Copy(Place::from(held)), found, element, node)
                }
                None => match self.fill_entry(value, &column.name) {
                    Some(given) => self.borrowed_fill(given, element),
                    None => return self.unsupported(node, "this `fillna` of a `DataFrame`"),
                },
            };
            let column = match floats {
                Some(floats) => self.numbers_filled(&floats, operand, node),
                None => self.none_filled(&from, element, operand, node),
            };
            let Some(column) = column else {
                return;
            };
            filled.push(column);
        }
        self.assign(place, Rvalue::Aggregate(ty, filled), node);
    }

    /// The value the dict `table`, the argument of `fillna`, gives for the column `name`:
    /// that of the last entry whose key is the string literal `name`, as Python keeps the
    /// last of two equal keys.
    fn fill_entry(&self, table: NodeId, name: &str) -> Option<NodeId> {
        self.tree
            .children_with(table, Role::Item)
            .filter(|&entry| {
                self.tree.child(entry, Role::Key).is_some_and(|key| {
                    let text = self.text_of(key);
                    text.len() >= 2 && text.get(1..text.len() - 1) == Some(name)
                })
            })
            .filter_map(|entry| self.tree.child(entry, Role::Value))
            .last()
    }
}
