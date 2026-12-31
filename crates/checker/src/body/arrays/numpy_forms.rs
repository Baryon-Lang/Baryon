//! `NumPy`'s functions on arrays whose library function depends on the form of an argument beside
//! the array (roadmap 1.14.64): `Array.diff` with `n` or `axis`, `Array.roll` along two axes,
//! `Array.repeat` with a count for each element or along an axis, `Array.tile` with a pair of
//! counts and `Array.pad`; and those that count, find, compare, add or leave out elements (roadmap
//! 1.14.65): `Array.count_nonzero`, `Array.flatnonzero`, `Array.argwhere`, `Array.array_equal`,
//! `Array.append`, `Array.insert` and `Array.delete`; and those that cut an array into parts
//! (roadmap 1.14.66): `Array.split`, `Array.array_split`, `Array.hsplit` and `Array.vsplit`.
//!
//! The library's generic functions are not overloaded, so each form is a function of its own,
//! whose name says which it is: `_matrix` and `_stack` for the rank of the array, `_counts` for an
//! array of counts, `_pair` and `_pairs` for a tuple and a tuple of tuples, `_axis` and `_axes` for
//! an axis, `_one` for one number or one position, and `_mask` for an array of `bool`s,
//! `_at` and `_listed` for places in an array and in a list.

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

    /// The library file and function for the call of `Array.name` with `arguments`, for the functions
    /// that count, find, compare, add or leave out elements, or `None` for any other `name`.
    pub(super) fn elements_function(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<(&'static str, String)> {
        let (array, other, place) = match name {
            "count_nonzero" | "flatnonzero" | "argwhere" => ("a", "axis", 1),
            "array_equal" => ("a1", "a2", 1),
            "append" => ("arr", "values", 1),
            "insert" => ("arr", "values", 2),
            "delete" => ("arr", "obj", 1),
            _ => return None,
        };
        let first = arguments.positional.first().copied();
        let first = first.or_else(|| self.keyword_value(arguments, array));
        let found = first.and_then(|value| self.trial_type(value));
        let shape = match found.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { rank: 2, .. }) => "_matrix",
            _ => "",
        };
        let second = arguments.positional.get(place).copied();
        let second = second.or_else(|| self.keyword_value(arguments, other));
        if matches!(name, "append" | "insert" | "delete") {
            let form = second.and_then(|value| self.trial_type(value));
            let form = match form.map(|ty| ty.kind(self.db)) {
                Some(TypeKind::Primitive(_)) => "_one",
                Some(TypeKind::List(_)) => "_listed",
                _ => "",
            };
            let shape = if name == "delete" { shape } else { "" };
            return Some(("arrays_edits", format!("{name}{shape}{form}")));
        }
        let along = second.is_some_and(|value| self.tree.kind(value) != SyntaxKind::None);
        let shape = if name == "count_nonzero" && along {
            "_axis"
        } else {
            shape
        };
        let mask = found.is_some_and(|ty| self.holds_bools(ty));
        let mask = if mask { "_mask" } else { "" };
        Some(("arrays_nonzero", format!("{name}{shape}{mask}")))
    }

    /// The library file and function for the call of `Array.name` with `arguments`, for the functions
    /// that cut an array into parts, or `None` for any other `name`. Cut at given places, `split`
    /// and `array_split` do the same; `hsplit` cuts a line along its one axis, and `vsplit` takes a
    /// matrix alone.
    pub(super) fn parts_function(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<(&'static str, String)> {
        if !matches!(name, "split" | "array_split" | "hsplit" | "vsplit") {
            return None;
        }
        let first = arguments.positional.first().copied();
        let first = first.or_else(|| self.keyword_value(arguments, "ary"));
        let array = first.and_then(|value| self.trial_type(value));
        let shape = match array.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { rank: 2, .. }) => "_matrix",
            _ if name == "vsplit" => "_matrix",
            _ => "",
        };
        let places = arguments.positional.get(1).copied();
        let places = places.or_else(|| self.keyword_value(arguments, "indices_or_sections"));
        // NumPy takes the places as a tuple too, `(3, 4)`: it is read as the list of them.
        if let Some(places) = places {
            self.list_tuples(places);
        }
        let form = places.and_then(|value| self.trial_type(value));
        let cut = match form.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { .. }) => "_at",
            Some(TypeKind::List(_)) => "_listed",
            _ => "",
        };
        let name = match (name, shape, cut) {
            ("array_split", _, "_at" | "_listed") | ("hsplit", "", _) => "split",
            _ => name,
        };
        Some(("arrays_splits", format!("{name}{shape}{cut}")))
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
