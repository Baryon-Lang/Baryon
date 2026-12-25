//! Stacking frames (decision 0045, roadmap 3.13.9): `concat([first, second])`, a new frame
//! holding the rows of the first frame, then those of the second, and so on.
//!
//! The checker has made sure the frames have one schema, so each column of the result is the
//! frames' columns of that name end to end, which the standard library's `joined` builds,
//! or `text_joined` for a column of `str` (`<std>/frame_joins.byn`, decision 0038). A column
//! that may hold `None` has its values and its validity bitmap put end to end apart, by
//! `stacked`, or `text_joined` for text, and `stacked_bits` (`<std>/frame_missing.byn`). Every
//! frame is borrowed.
//!
//! A frame that lacks a column of the result, or whose column cannot hold the `None` of
//! another's, gives a column made for the purpose (`frame_beside.rs`), as `axis=1` has. Cost: the
//! result's columns are copied once for each frame after the first, so stacking many frames in one
//! call copies the early ones several times.

use crate::builder::Builder;
use crate::frames::erase;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Integer, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node`, `concat(list)` with `list` the frames written out, into `place`.
    pub(crate) fn frame_concat(&mut self, place: Place, list: NodeId, node: NodeId) {
        if self.tree.kind(list) != SyntaxKind::List {
            return self.frames_of_list(place, list, node);
        }
        let ty = self.ty(node);
        let frames: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        let Some(columns) = self.frame_columns(node) else {
            return self.unsupported(node, "this `concat`");
        };
        let sources: Vec<Place> = frames.iter().map(|&frame| self.borrow(frame)).collect();
        if self
            .keyword_of(node, "axis")
            .is_some_and(|axis| self.text_of(axis) == "1")
        {
            return self.frames_beside(place, &frames, &sources, node);
        }
        let mut made = Vec::with_capacity(columns.len());
        for column in columns {
            let Some(parts) = self.stacked_parts(column, &frames, &sources, node) else {
                return self.unsupported(node, "this `concat`");
            };
            let parts = parts
                .into_iter()
                .map(|part| (part, column.element))
                .collect();
            let Some(whole) = self.columns_stacked(parts, column, node) else {
                return;
            };
            made.push(whole);
        }
        self.assign(place, Rvalue::Aggregate(ty, made), node);
    }

    /// The columns `parts`, each its place and the type of its elements, end to end as the new
    /// column `column`: numbers are converted to its type first, and a part with no `None` may
    /// stand in a column that may hold it. The caller owns the result. `None` after a report.
    pub(crate) fn columns_stacked(
        &mut self,
        parts: Vec<(Place, Type<'db>)>,
        column: &Column<'db>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let element = column.element;
        let array = erase(self.db, column.array(self.db));
        if let [(only, from)] = parts.as_slice()
            && *from == element
        {
            return Some(self.column_copy(only.clone(), array, node));
        }
        if let &TypeKind::Optional(inner) = element.kind(self.db) {
            let mut pairs = Vec::with_capacity(parts.len());
            for (part, from) in parts {
                pairs.push(self.optional_pair(part, from, inner, node)?);
            }
            return self.optional_stacked(inner, pairs, node);
        }
        let mut places = parts.iter().map(|(part, _)| part.clone());
        if self.is_object(element) {
            let first = places.next()?;
            return self.object_stacked(array, first, places.collect(), node);
        }
        if matches!(element.kind(self.db), TypeKind::Str) {
            let first = places.next()?;
            return self.text_stacked(first, places.collect(), node);
        }
        if self.dated(element).is_some() {
            let whole = self.dates_joined(places.collect(), element, node)?;
            return Some(Operand::Move(Place::from(whole)));
        }
        // `joined` takes numbers, so a `bool` column is stacked as the integers 0 and 1.
        let flag = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let through = if flag { self.int_type() } else { element };
        let stacked = self.array_of(through);
        let mut parts = parts.into_iter();
        let (first, from) = parts.next()?;
        let mut whole = self.converted(first, from, through, node);
        let mut newest = None;
        for (part, from) in parts {
            let part = self.converted(part, from, through, node);
            let arguments = vec![whole, part];
            let next = self.frame_call("joined", vec![through], arguments, stacked, node)?;
            // Every array but the last is only a step on the way.
            if let Some(step) = newest.replace(next) {
                self.drop_later(step);
            }
            whole = Place::from(next);
        }
        let mut result = newest?;
        if flag {
            self.drop_later(result);
            result = self.converted_new(&Place::from(result), element, node);
        }
        Some(Operand::Move(Place::from(result)))
    }

    /// The values and the validity bitmap of the column `part`, whose elements are of type
    /// `from`, for a column that may hold `None` and whose values are `element`s: a column with
    /// no `None` gets a bitmap of ones, and numbers are converted. `None` after a report.
    fn optional_pair(
        &mut self,
        part: Place,
        from: Type<'db>,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<(Place, Place)> {
        if let &TypeKind::Optional(inner) = from.kind(self.db) {
            let values = part.clone().project(Projection::Field(VALUES));
            let values = self.converted(values, inner, element, node);
            return Some((values, part.project(Projection::Field(VALIDITY))));
        }
        let length = self.column_length(part.clone(), Some(self.values_type(from)), node);
        let count = self.held(self.int_type(), length, node);
        let arguments = vec![Place::from(count)];
        let bitmap = self.bitmap_type();
        let bits = self.frame_call("every_there", Vec::new(), arguments, bitmap, node)?;
        self.drop_later(bits);
        let values = self.converted(part, from, element, node);
        Some((values, Place::from(bits)))
    }

    /// The column of times `first`, stored as `stored`, with each column of `rest`, which is not
    /// empty, after it, in its scale. The steps on the way are dropped when the statement ends.
    /// `None` after a report.
    fn object_stacked(
        &mut self,
        stored: Type<'db>,
        first: Place,
        rest: Vec<Place>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let mut whole = first;
        let mut newest = None;
        for part in rest {
            let next = self.object_call(("joined", stored), vec![whole, part], stored, node)?;
            if let Some(step) = newest.replace(next) {
                self.drop_later(step);
            }
            whole = Place::from(next);
        }
        Some(Operand::Move(Place::from(newest?)))
    }

    /// The columns `parts`, each its values, which are `element`s, and its validity bitmap, end
    /// to end as a new column that may hold `None`: for each part after the first, of which
    /// there is at least one, one call of the library's `stacked`, or `text_joined` for text, for the
    /// values and one of
    /// `stacked_bits` for the validity bitmaps. The steps on the way are dropped when the
    /// statement ends. `None` after a report.
    fn optional_stacked(
        &mut self,
        element: Type<'db>,
        parts: Vec<(Place, Place)>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let int = self.int_type();
        let text = matches!(element.kind(self.db), TypeKind::Str);
        let plain = self.values_type(element);
        let bytes = self.array_of(Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        ));
        let stored = Type::new(self.db, TypeKind::Tuple(vec![plain, bytes]));
        // Text is stacked by `text_joined`, which needs no filler.
        let filler = if text {
            None
        } else {
            let filler = Operand::Constant(self.filler(element)?);
            Some(Place::from(self.held(element, filler, node)))
        };
        let mut parts = parts.into_iter();
        let (mut values, mut bits) = parts.next()?;
        let mut newest: Option<(Local, Local)> = None;
        for (more, more_bits) in parts {
            let mut counts = Vec::with_capacity(2);
            for side in [&values, &more] {
                let length = self.column_length(side.clone(), Some(plain), node);
                counts.push(Place::from(self.held(int, length, node)));
            }
            let arguments = vec![bits, counts[0].clone(), more_bits, counts[1].clone()];
            let next_bits = self.frame_call("stacked_bits", Vec::new(), arguments, bytes, node)?;
            let next = if let Some(filler) = &filler {
                let arguments = vec![values, more, filler.clone()];
                self.frame_call("stacked", vec![element], arguments, plain, node)?
            } else {
                let arguments = vec![values, more];
                self.frame_call("text_joined", Vec::new(), arguments, plain, node)?
            };
            // Every pair of arrays but the last is only a step on the way.
            if let Some((step, step_bits)) = newest.replace((next, next_bits)) {
                self.drop_later(step);
                self.drop_later(step_bits);
            }
            values = Place::from(next);
            bits = Place::from(next_bits);
        }
        let (values, bits) = newest?;
        let parts = vec![
            Operand::Move(Place::from(values)),
            Operand::Move(Place::from(bits)),
        ];
        let whole = self.temporary(stored, node);
        self.assign(Place::from(whole), Rvalue::Aggregate(stored, parts), node);
        Some(Operand::Move(Place::from(whole)))
    }

    /// The text column `first` with each column of `rest` after it, in order, as a new text
    /// array: one call of the library's `text_joined` for each column of `rest`, which is
    /// not empty. `None` after an error.
    fn text_stacked(
        &mut self,
        first: Place,
        rest: Vec<Place>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let text = erase(self.db, Type::new(self.db, TypeKind::TextArray));
        let mut whole = first;
        let mut newest = None;
        for part in rest {
            let next = self.frame_call("text_joined", Vec::new(), vec![whole, part], text, node)?;
            // Every array but the last is only a step on the way.
            if let Some(step) = newest.replace(next) {
                self.drop_later(step);
            }
            whole = Place::from(next);
        }
        newest.map(|result| Operand::Move(Place::from(result)))
    }
}
