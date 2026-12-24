//! Reducing every column of a frame (decision 0045, roadmap 3.13.35): `df.mean()`, `df.sum()`,
//! `df.min()`, `df.max()`, `df.count()`, `df.var()`, `df.std()`, `df.median()` and
//! `df.nunique()`.
//!
//! pandas gives a `Series` whose index names the columns. A frame here has neither, so the
//! result is a frame of one row whose columns have the names of the columns reduced: what
//! `df.groupby(key).mean()` gives when every row is in one group, by the same rules for text,
//! `None`, NaN and units. Only the mean of an `f32` column differs, an `f32` here, as in pandas.

use super::Body;
use super::calls::Arguments;
use super::frame_group_methods::{Mode, Text};
use crate::frames::ColumnClass;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// The reductions a whole frame has. A grouping's `first`, `last` and `size` are `df.head(1)`,
/// `df.tail(1)` and `len(df)` here, as in pandas.
const WHOLE: [&str; 9] = [
    "sum", "min", "max", "count", "mean", "var", "std", "median", "nunique",
];

impl<'db> Body<'db> {
    /// The call `node` of the reduction `callee` on a frame of type `base`: the frame of one
    /// row. A column of text under a reduction text does not have, any argument but
    /// `numeric_only=`, and a frame left with no column are errors. `None`, with nothing
    /// checked, for any other method.
    pub(super) fn whole_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if !WHOLE.contains(&callee) {
            return None;
        }
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let Some(numeric) = self.whole_numeric(node, callee, arguments) else {
            return Some(self.lowerer.unknown());
        };
        let mut result = Vec::new();
        let read = columns.iter().map(|column| (column.name.clone(), node));
        let mode = Mode {
            every: true,
            listed: true,
            text: if numeric {
                Text::Numeric
            } else {
                Text::Reduced
            },
        };
        let unreduced = columns
            .iter()
            .find(|column| self.is_unreduced(column.element));
        if let Some(column) = unreduced {
            let message = format!(
                "`{callee}` of every column cannot reduce `{}`, which holds `{}`",
                column.name,
                self.show(column.element)
            );
            let hint = format!(
                "choose the columns of numbers first, for example `df[[\"a\", \"b\"]].{callee}()`"
            );
            let label = "cannot be reduced";
            return Some(self.lowerer.error(node, &message, label, Some(&hint)));
        }
        if !self.reduce_columns(base, &[], &mut result, callee, read.collect(), mode) {
            return Some(self.lowerer.unknown());
        }
        if result.is_empty() {
            let message = format!("`{}` has no column of numbers", self.show(base));
            return Some(
                self.lowerer
                    .error(node, &message, "nothing to reduce", None),
            );
        }
        Some(self.frame_of_columns(result))
    }

    /// Whether a column of `element`s, or of them and `None`, has no reduction: complex numbers
    /// have no order, and times and positions are not numbers.
    fn is_unreduced(&self, element: Type<'db>) -> bool {
        let element = match element.kind(self.db) {
            TypeKind::Optional(element) => *element,
            _ => element,
        };
        matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Complex(_))
        ) || ColumnClass::of(self.db, element).is_some()
    }

    /// Whether the call `node` of the reduction `how` was written with `numeric_only=True`, its
    /// one argument, which must be `True` or `False` written out. `None` after reporting any
    /// other argument, with `axis=1` answered by what does it here.
    fn whole_numeric(&mut self, node: NodeId, how: &str, arguments: &Arguments) -> Option<bool> {
        let takes = !matches!(how, "count" | "nunique");
        if let ([], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            return Some(false);
        }
        let mut row_wise = !arguments.positional.is_empty();
        if let ([], &[(name, value)]) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            match (
                self.tree.text(name, self.text),
                self.tree.text(value, self.text),
            ) {
                ("numeric_only", "True") if takes => return Some(true),
                ("numeric_only", "False") if takes => return Some(false),
                ("axis", _) => row_wise = true,
                _ => {}
            }
        }
        self.untyped(arguments);
        let what = if takes {
            "`numeric_only=True` or nothing"
        } else {
            "no arguments"
        };
        let message = format!("`{how}` of a `DataFrame` takes {what}");
        let across = format!(
            "it reduces each column; to reduce each row, make a matrix of the columns: \
             `Array.stack([df[\"a\"], df[\"b\"]], axis=1).{how}(axis=1)`"
        );
        let hint = (row_wise && matches!(how, "sum" | "min" | "max" | "mean" | "var" | "std"))
            .then_some(across.as_str());
        self.lowerer.error(node, &message, "wrong arguments", hint);
        None
    }
}
