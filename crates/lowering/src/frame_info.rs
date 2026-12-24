//! `df.info()` (roadmap 3.13.39): the values that are there are counted column by column, and the
//! standard library's `<std>/frame_info.byn` prints the summary (decision 0038). Cost: one pass
//! over each column of floats and each that may hold `None`; the rest have a value in every row.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

impl Builder<'_> {
    /// The call `node`, `frame.info()`, which prints and gives `None`.
    pub(crate) fn frame_info(&mut self, frame: NodeId, node: NodeId) {
        let (Some(columns), Some(checked)) =
            (self.frame_columns(frame), self.checked_columns(frame))
        else {
            return self.unsupported(node, "this `info`");
        };
        let int = self.int_type();
        let text = Type::new(self.db, TypeKind::Str);
        let source = self.borrow(frame);
        let rows = self.counted_rows(frame, &source, node);
        let mut names = Vec::with_capacity(columns.len());
        let mut kinds = Vec::with_capacity(columns.len());
        let mut counts = Vec::with_capacity(columns.len());
        for (position, (column, written)) in (0_u32..).zip(columns.iter().zip(checked)) {
            let word = |word: String| {
                Operand::Constant(Constant {
                    ty: text,
                    value: ConstantValue::Str(word),
                })
            };
            names.push(word(column.name.clone()));
            kinds.push(word(written.element.display(self.db).to_string()));
            let stored = source.clone().project(Projection::Field(position));
            let is_float =
                |ty: Type<'_>| matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)));
            let (function, types, arguments) = match *column.element.kind(self.db) {
                TypeKind::Optional(element) => {
                    let bits = stored.clone().project(Projection::Field(VALIDITY));
                    if is_float(element) {
                        let values = stored.project(Projection::Field(VALUES));
                        ("info_optional", vec![element], vec![values, bits])
                    } else {
                        ("present_count", Vec::new(), vec![bits, Place::from(rows)])
                    }
                }
                _ if is_float(column.element) => {
                    ("info_floats", vec![column.element], vec![stored])
                }
                _ => {
                    counts.push(Operand::Copy(Place::from(rows)));
                    continue;
                }
            };
            let Some(count) = self.frame_call(function, types, arguments, int, node) else {
                return;
            };
            counts.push(Operand::Copy(Place::from(count)));
        }
        let mut read = Vec::with_capacity(4);
        for (item, values) in [(text, names), (text, kinds), (int, counts)] {
            let list = Type::new(self.db, TypeKind::List(item));
            let made = self.temporary(list, node);
            self.drop_later(made);
            self.assign(Place::from(made), Rvalue::Aggregate(list, values), node);
            read.push(Place::from(made));
        }
        read.push(Place::from(rows));
        self.frame_update("info_printed", Vec::new(), (Vec::new(), read), node);
    }
}
