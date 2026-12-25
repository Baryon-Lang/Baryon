//! `NumPy`'s functions on arrays whose library function depends on the form of an argument beside
//! the array (roadmap 1.14.64): `Array.diff` with `n` or `axis`, `Array.roll` along two axes,
//! `Array.repeat` with a count for each element or along an axis, `Array.tile` with a pair of
//! counts and `Array.pad`.
//!
//! The library's generic functions are not overloaded, so each form is a function of its own,
//! whose name says which it is: `_matrix` and `_stack` for the rank of the array, `_counts` for an
//! array of counts, `_pair` and `_pairs` for a tuple and a tuple of tuples, `_axis` and `_axes` for
//! an axis.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::SyntaxKind;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The library file and function for the call of `Array.name` with `arguments`, or `None` when
    /// `name` has no such forms or the call is of its plain one.
    pub(super) fn shaped_function(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<(&'static str, String)> {
        let keyword = match name {
            "diff" => "n",
            "roll" => "shift",
            "repeat" => "repeats",
            "tile" => "reps",
            "pad" => "pad_width",
            _ => return None,
        };
        let first = arguments.positional.first().copied();
        let first = first.or_else(|| {
            let array = match name {
                "tile" => "A",
                "pad" => "array",
                _ => "a",
            };
            self.keyword_value(arguments, array)
        });
        let array = first.and_then(|value| self.trial_type(value));
        let rank = match array.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { rank, .. }) => *rank,
            _ => 1,
        };
        let shape = match rank {
            1 => "",
            2 => "_matrix",
            3 if name == "roll" => "_stack",
            // Of more dimensions than there are forms: the last form's error names what it takes.
            _ if name == "diff" => "_stack",
            _ if name == "pad" => "_matrix",
            _ => return None,
        };
        let second = arguments.positional.get(1).copied();
        let second = second.or_else(|| self.keyword_value(arguments, keyword));
        let form = second.and_then(|value| self.trial_type(value));
        let counted = form.is_some_and(|ty| self.is_any_array(ty));
        let paired = form.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Tuple(_)));
        let axis = arguments.positional.get(2).copied();
        let axis = axis.or_else(|| self.keyword_value(arguments, "axis"));
        let along = axis.is_some_and(|value| self.tree.kind(value) != SyntaxKind::None);
        let (file, function) = match name {
            "diff" if rank == 1 && second.is_none() && !along => ("arrays", name.to_owned()),
            "diff" if rank == 1 => ("arrays_differences", "diff_times".to_owned()),
            "diff" => ("arrays_differences", format!("diff{shape}")),
            "roll" if paired && rank > 1 => ("arrays_steps", format!("roll{shape}_axes")),
            "repeat" if rank == 2 || counted => {
                let shape = if rank == 2 && along { "_axis" } else { shape };
                let counts = if counted { "_counts" } else { "" };
                ("arrays_repeats", format!("repeat{shape}{counts}"))
            }
            "tile" if rank == 2 || paired => {
                let pair = if paired { "_pair" } else { "" };
                ("arrays_repeats", format!("tile{shape}{pair}"))
            }
            "pad" => {
                let pairs = match form {
                    Some(ty) if self.holds_tuples(ty) => "_pairs",
                    _ if paired => "_pair",
                    _ => "",
                };
                ("arrays_pads", format!("pad{shape}{pairs}"))
            }
            _ => return None,
        };
        Some((file, function))
    }

    /// Whether `ty` is a tuple whose first element is a tuple.
    fn holds_tuples(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Tuple(elements) => elements
                .first()
                .is_some_and(|first| matches!(first.kind(self.db), TypeKind::Tuple(_))),
            _ => false,
        }
    }
}
