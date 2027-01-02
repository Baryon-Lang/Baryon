//! The functions of `stats` that give a value among the samples, such as `median(flux)`, of an
//! array with a unit (roadmap 3.35.23): the result keeps the unit, as `NumPy`'s functions of
//! `AstroPy` quantities do.
//!
//! The library's functions take plain numbers. Here the checker makes the samples those numbers
//! and puts their unit on the result (decision 0078), so lowering knows nothing of it.

use super::super::Body;
use super::super::calls::Arguments;
use super::super::units::Side;
use database::File;
use syntax::NodeId;
use types::{Key, Type, TypeKind};

/// The functions, each with the library file that defines it and the array method whose unit it
/// takes: a total and a spread of magnitudes have another than their middle.
const FUNCTIONS: [(&str, &str, &str); 11] = [
    ("stats", "median", "mean"),
    ("stats", "quantile", "mean"),
    ("stats", "percentile", "mean"),
    ("stats", "average", "mean"),
    ("stats_nan", "nansum", "sum"),
    ("stats_nan", "nanmean", "mean"),
    ("stats_nan", "nanstd", "std"),
    ("stats_nan", "nanmin", "min"),
    ("stats_nan", "nanmax", "max"),
    ("stats_nan", "nanmedian", "mean"),
    ("stats_nan", "nanpercentile", "mean"),
];

impl<'db> Body<'db> {
    /// The type of the call `node`, written as `callee`, of the item `name` of `file` when that is
    /// one of [`FUNCTIONS`] and its samples, the first argument or `a=`, are a quantity. `None`
    /// for any other call, which is checked as usual.
    pub(super) fn quantity_samples(
        &mut self,
        node: NodeId,
        callee: &str,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let tree = self.db.parse(file).tree();
        let defined = tree.text(name, file.source(self.db).text());
        let &(_, function, method) = FUNCTIONS.iter().find(|(module, function, _)| {
            *function == defined && self.library_function(module, function) == Some((file, name))
        })?;
        let (types, failed) = self.given(arguments);
        let values = arguments.positional.iter().copied();
        let values = values.chain(arguments.keywords.iter().map(|&(_, value)| value));
        let (_, (_, first), samples) = types
            .iter()
            .zip(values)
            .enumerate()
            .map(|(position, (argument, value))| (position, argument, value))
            .find(|(position, (keyword, _), _)| {
                keyword.as_ref().map_or(*position == 0, |word| word == "a")
            })?;
        let Side::Quantity(numbers, unit) = self.side(first.ty) else {
            return None;
        };
        if failed {
            return None;
        }
        let kept = if unit.reference().is_some() {
            Self::magnitude_method_unit(method, &unit)
        } else {
            Some(unit.clone())
        };
        let Some(kept) = kept else {
            self.magnitude_refused(node, function, &unit);
            return Some(Type::new(self.db, TypeKind::Unknown));
        };
        self.check_early(samples, None);
        self.typed.expressions.insert(Key(samples), numbers);
        self.checked_early.insert(samples, numbers);
        let result = self.call_item(node, callee, file, name, arguments);
        self.forget_early(&[samples]);
        if matches!(result.kind(self.db), TypeKind::Unknown) {
            return Some(result);
        }
        Some(self.quantity(result, kept))
    }
}
