//! Arrays (language reference, "Arrays"): creating them, their methods and attributes, and
//! the list methods.
//!
//! - `Array.zeros(shape)`, `Array.ones(shape)` and `Array.fill(shape, value)` create an `Array`
//!   whose rank is the length of the `shape` tuple. Its element type is the one the context
//!   needs, else the `dtype` argument, else `f64` (for `fill`, the value's type).
//! - `Array(values)`, from a list or from nested list displays, is in `from_list`.
//! - `fromfile` and `tofile` are in `array_files`; `frombuffer` and `tobytes` in `array_bytes`.
//! - `Vec3.zeros()`, `Vec3.ones()` and `Vec3.fill(value)` create a `Fixed` array an alias
//!   names, and `Mat3((1.0, 0.0), (0.0, 1.0))` builds one from nested tuples of its elements.
//! - Arithmetic on arrays and the matrix product are in the `elementwise` module.
//! - `a.sum(axis=k)`, `a.min(axis=k)` and `a.max(axis=k)` are in the `axes` module.
//! - `a.mean()`, `a.var()` and `a.std()` are in the `statistics` module.
//! - `a.T` and `a.reshape(shape)`, views of the array, are in `views`.
//! - `Array.sort`, `Array.flip`, `Array.searchsorted`, `Array.unique` and `a.sort()` are in
//!   `ordering`.
//! - `x in a`, whether any element equals `x`, is in `contains`.

mod choosing;
mod complex_arrays;
mod contains;
mod from_list;
mod joining;
mod numpy_forms;
mod numpy_functions;
mod numpy_methods;
mod order;
mod ordering;
mod ranges;
mod typed;
mod views;

use super::builtin_keywords::creation_dtype;
use super::calls::Arguments;
use super::{Body, numpy_names, pandas_names, relations};
use crate::forms::is_copy;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The methods version 0 defines on a `Fixed` array, for messages.
const FIXED_METHODS: &str = concat!(
    "`copy`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, `reshape`, ",
    "`transpose` and `fill`"
);

/// The methods version 0 defines on an `Array`, for messages.
const ARRAY_METHODS: &str = concat!(
    "`copy`, `astype`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, ",
    "`clip`, `reshape`, `transpose`, `flatten`, `fill`, `argmax`, `argmin`, `cumsum`, `cumprod`, ",
    "`nonzero`, `tofile`, `tobytes` and, for one dimension, `argsort`, `unique`, `nunique`, ",
    "`sort`, for floats `isna`, `notna`, `dropna` and `fillna`, and for numbers `rolling`, ",
    "`shift`, `diff`, `pct_change`, `rank`, `median`, `quantile`, `cummax`, `cummin`, ",
    "`between`, `ffill`, `bfill`, `interpolate`, `abs` and `tolist`"
);

/// What the errors for the smallest and the largest of complex numbers say to do.
const MODULI: &str = "complex numbers have no order; compare the moduli, `abs(z)` of each element";

impl<'db> Body<'db> {
    /// Reports `Array.name(...)`, a function `Array` does not have, with what to write instead.
    fn no_array_function(&mut self, node: NodeId, name: &str, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`Array` has no function `{name}`");
        let known = numpy_names::function_note(name)
            .or_else(|| pandas_names::converter_note(name).map(str::to_owned));
        let hint = known.unwrap_or_else(|| {
            "arrays are created with `Array.zeros`, `Array.ones`, `Array.fill`, \
             `Array(values)`, `Array.fromfile`, `Array.loadtxt` or `Array.load`"
                .to_owned()
        });
        self.lowerer
            .error(node, &message, "not defined", Some(&hint))
    }

    /// `Array.zeros(shape)`, `Array.ones(shape)`, `Array.fill(shape, value)`, each with an
    /// optional `dtype`. `expected` is the type the context needs.
    pub(super) fn array_function(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        match name {
            "fromfile" => return self.array_fromfile(node, arguments, expected),
            "frombuffer" => return self.array_frombuffer(node, arguments, expected),
            "loadtxt" => return self.array_loadtxt(node, arguments, expected),
            "savetxt" => return self.array_savetxt(node, arguments),
            "load" => return self.array_load(node, arguments, expected),
            "save" => return self.array_save(node, arguments),
            "savez" | "savez_compressed" => return self.array_savez(node, name, arguments),
            "concatenate" | "stack" | "vstack" | "hstack" | "column_stack" => {
                return self.array_joined(node, name, arguments);
            }
            "arange" | "linspace" | "logspace" => {
                return self.array_library(node, "arrays", name, arguments);
            }
            "indices" | "meshgrid" | "interp" | "geomspace" => {
                return self.array_library(node, "arrays_grids", name, arguments);
            }
            "sort" | "flip" | "searchsorted" | "unique" => {
                return self.array_ordered(node, name, arguments);
            }
            "where" => return self.array_where(node, arguments),
            "unravel_index" | "ravel_multi_index" => {
                return self.array_library(node, "arrays_positions", name, arguments);
            }
            _ => {}
        }
        if !matches!(name, "zeros" | "ones" | "fill") {
            return self
                .numpy_function(node, name, arguments)
                .unwrap_or_else(|| self.no_array_function(node, name, arguments));
        }
        if let Some(refused) = self.creation_keyword(name, arguments) {
            return refused;
        }
        let mut positional = arguments.positional.iter().copied();
        let Some(shape) = positional.next() else {
            let message = format!("`Array.{name}` needs a shape, such as `(nx, ny)`");
            return self.lowerer.error(node, &message, "no shape", None);
        };
        let rank = self.shape(shape);
        let fill_value = positional.next().filter(|_| name == "fill");
        let dtype = creation_dtype(name, arguments).map(|dtype| self.lowerer.lower(dtype));
        let context = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { element, .. }) => Some(*element),
            _ => None,
        };
        // A `dtype` decides, so that one the context disagrees with is a mismatch there (#1900).
        let element = match (fill_value, dtype.or(context)) {
            (Some(value), wanted) => {
                let found = self.expression(value, wanted);
                if let Some(wanted) = wanted {
                    self.expect(value, wanted, found, "the array's elements are");
                    wanted
                } else {
                    found
                }
            }
            (None, Some(wanted)) => wanted,
            (None, None) => Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64))),
        };
        if name == "fill" && fill_value.is_none() {
            return self.lowerer.error(
                node,
                "`Array.fill` needs a shape and a value",
                "no value",
                Some("for example `Array.fill((n,), 1.0)`"),
            );
        }
        if fill_value.is_none()
            && let Some(error) = self.union_has_no_zero(node, name, element, rank)
        {
            return error;
        }
        if matches!(element.kind(self.db), TypeKind::Str) {
            let message = format!("`Array.{name}` cannot make an array of `str` yet");
            return self.lowerer.error(
                fill_value.unwrap_or(node),
                &message,
                "an array of `str`",
                Some("make one from a list of strings: `Array(words)`"),
            );
        }
        if !is_copy(self.db, element) {
            let message = format!(
                "an array's elements must be a copy type, found `{}`",
                self.show(element)
            );
            return self.lowerer.error(
                fill_value.unwrap_or(node),
                &message,
                "not a copy type",
                Some("a copy type is a number, `bool`, a `Fixed` array, an enum, or a struct declared `Copy`; use a `list` for other values"),
            );
        }
        match rank {
            Some(rank) => Type::new(self.db, TypeKind::Array { element, rank }),
            None => self.lowerer.unknown(),
        }
    }

    /// The rank a shape argument gives: the length of a tuple, written out or held in a value as
    /// `a.shape` is (roadmap 1.7.48), or 1 for a single integer. Reports a shape that is
    /// neither, and an entry that is not an integer.
    pub(super) fn shape(&mut self, shape: NodeId) -> Option<u32> {
        let entries: Vec<NodeId> = if self.tree.kind(shape) == SyntaxKind::Tuple {
            self.tree.children_with(shape, Role::Item).collect()
        } else {
            vec![shape]
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        for &entry in &entries {
            let found = self.expression(entry, Some(int));
            let integer = |ty: Type<'db>| {
                matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)))
            };
            let is_integer = match found.kind(self.db) {
                TypeKind::Tuple(lengths) if entry == shape && !lengths.is_empty() => {
                    if lengths.iter().all(|&length| integer(length)) {
                        return u32::try_from(lengths.len()).ok();
                    }
                    false
                }
                _ => integer(found),
            };
            if !is_integer && !relations::is_unknown(self.db, found) {
                let message = format!(
                    "a shape's lengths are integers, found `{}`",
                    self.show(found)
                );
                self.lowerer.error(
                    entry,
                    &message,
                    "not an integer",
                    Some("a shape is a tuple of integers written out, such as `(nx, ny)`"),
                );
                return None;
            }
        }
        let rank = u32::try_from(entries.len()).ok().filter(|&rank| rank >= 1);
        if rank.is_none() {
            self.lowerer.error(
                shape,
                "a shape needs at least one length",
                "empty shape",
                Some("a shape is a tuple of integers written out, such as `(nx, ny)`"),
            );
        }
        rank
    }

    /// `Vec3.zeros()`, `Vec3.ones()`, `Vec3.fill(value)` on a `Fixed` type.
    pub(super) fn fixed_function(
        &mut self,
        node: NodeId,
        fixed: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let TypeKind::Fixed { element, .. } = fixed.kind(self.db) else {
            return self.untyped(arguments);
        };
        let element = *element;
        if matches!(name, "zeros" | "ones" | "fill")
            && let Some(refused) = self.no_keywords(&format!("Fixed.{name}"), arguments)
        {
            return refused;
        }
        match (name, arguments.positional.as_slice()) {
            ("zeros" | "ones", []) => fixed,
            ("fill", [value]) => {
                let found = self.expression(*value, Some(element));
                self.expect(*value, element, found, "the array's elements are");
                fixed
            }
            _ => {
                self.untyped(arguments);
                let message = format!(
                    "`{}` has no function `{name}` taking these arguments",
                    self.show(fixed)
                );
                self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some("a `Fixed` array is created with `zeros()`, `ones()`, `fill(value)`, or by calling its type with its elements"),
                )
            }
        }
    }

    /// Checks the elements of `Mat3((1.0, 0.0), (0.0, 1.0))` against a `Fixed` array's
    /// shape: `items` are the values of the outermost dimension, `lengths` the remaining shape.
    /// Returns whether the count of every dimension matched; an element of the wrong type is
    /// reported where it is.
    pub(super) fn fixed_elements(
        &mut self,
        items: &[NodeId],
        element: Type<'db>,
        lengths: &[u64],
    ) -> bool {
        let Some((&length, inner)) = lengths.split_first() else {
            return true;
        };
        if u64::try_from(items.len()).ok() != Some(length) {
            for &item in items {
                self.expression(item, None);
            }
            return false;
        }
        let mut matched = true;
        for &item in items {
            if inner.is_empty() {
                let found = self.expression(item, Some(element));
                self.expect(item, element, found, "each element is");
            } else if self.tree.kind(item) == SyntaxKind::Tuple
                && self.tree.node(item).flags().contains(Flags::PARENTHESIZED)
            {
                let row: Vec<NodeId> = self.tree.children_with(item, Role::Item).collect();
                matched &= self.fixed_elements(&row, element, inner);
            } else {
                self.expression(item, None);
                matched = false;
            }
        }
        matched
    }

    /// The error for `min` or `max`, `name`, at `node` on an array of complex numbers.
    fn complex_order(&mut self, node: NodeId, name: &str, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`{name}` is not defined on complex numbers");
        self.lowerer
            .error(node, &message, "a complex array", Some(MODULI))
    }

    /// The error for `min` or `max`, `name`, of the complex numbers at `node`.
    pub(super) fn complex_without_order(&mut self, node: NodeId, name: &str) -> Type<'db> {
        let message = format!("`{name}` is not defined on complex numbers");
        self.lowerer
            .unbuilt(node, &message, "complex numbers", Some(MODULI))
    }

    /// A method call on an array or a list, `a.dot(b)` or `values.append(x)`, or `None` when
    /// `base` is neither.
    pub(super) fn container_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if let Some(mask) = self.array_isin(node, base, name, arguments) {
            return Some(mask);
        }
        if let Some(array) = self.array_replace(node, base, name, arguments) {
            return Some(array);
        }
        if let Some(array) = self.array_map(node, base, name, arguments) {
            return Some(array);
        }
        let nothing = Type::new(self.db, TypeKind::None);
        let (element, rank_one) = match base.kind(self.db) {
            TypeKind::Array { element, rank } => (*element, *rank == 1),
            TypeKind::Fixed { element, shape } => (*element, shape.rank() == 1),
            TypeKind::DataFrame { .. } => {
                return Some(self.frame_method(node, base, name, arguments));
            }
            TypeKind::TextArray => {
                return Some(self.text_array_method(node, base, name, arguments));
            }
            TypeKind::OptionalArray(_) => {
                return Some(self.optional_array_method(node, base, name, arguments));
            }
            TypeKind::List(item) => {
                return Some(self.list_method(node, base, *item, name, arguments));
            }
            _ => return None,
        };
        if let Some(refused) = self.dated_method_refused(node, name, (base, element), arguments) {
            return Some(refused);
        }
        if let Some(refused) = self.method_of_numbers(node, name, (base, element), arguments) {
            return Some(refused);
        }
        let is_array = matches!(base.kind(self.db), TypeKind::Array { .. });
        if is_array
            && let Some(found) = self.array_only_method(node, name, (base, element), arguments)
        {
            return Some(found);
        }
        if let Some(found) = self.complex_array_method(node, base, name, arguments) {
            return Some(found);
        }
        if matches!(name, "mean" | "var" | "std" | "any" | "all") {
            return Some(self.summary(node, (base, element), name, arguments));
        }
        let class = if is_array { "Array" } else { "Fixed" };
        if matches!(name, "copy" | "round" | "dot" | "fill")
            && let Some(refused) = self.no_keywords(&format!("{class}.{name}"), arguments)
        {
            return Some(refused);
        }
        if matches!(name, "min" | "max") && self.complex(element).is_some() {
            return Some(self.complex_order(node, name, arguments));
        }
        let reduced = if matches!(name, "sum" | "prod") {
            self.summed(element)
        } else {
            element
        };
        Some(match (name, arguments.positional.as_slice()) {
            ("copy" | "round", []) => base,
            ("reshape", _) => self.reshape(node, (base, element), arguments),
            ("transpose", _) => self.transpose_call(node, base, arguments),
            ("sum" | "prod" | "min" | "max", []) if arguments.keywords.is_empty() => reduced,
            ("sum" | "prod" | "min" | "max", _) => {
                self.axis_or_whole(node, (base, reduced), name, arguments)
            }
            ("argsort" | "unique" | "nunique" | "cumsum" | "cumprod", [])
                if is_array && rank_one && arguments.keywords.is_empty() =>
            {
                self.walked(node, name, base, element)
            }
            ("dot", &[other]) => self.dot_product(node, base, element, other),
            ("fill", [value]) => {
                let found = self.expression(*value, Some(element));
                self.expect(*value, element, found, "the array's elements are");
                nothing
            }
            _ => {
                self.untyped(arguments);
                let message = format!(
                    "`{}` has no method `{name}` taking these arguments",
                    self.show(base)
                );
                let methods = if is_array {
                    ARRAY_METHODS
                } else {
                    FIXED_METHODS
                };
                let hint = numpy_names::method_note(name)
                    .unwrap_or_else(|| format!("version 0 defines {methods}"));
                self.lowerer
                    .error(node, &message, "not defined", Some(&hint))
            }
        })
    }

    /// A method only an `Array` has, `tofile`, `tobytes`, `astype`, `decode`, `clip`,
    /// `flatten`, `sort`, `nonzero`, `round` with places, `argmax`, `argmin`, `cumsum` or
    /// `cumprod` of a matrix or with an axis, for a line of floats a method for missing values, or
    /// one of pandas's for a column ([`Body::column_walk`]). `None` for any other name.
    fn array_only_method(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let given = !arguments.positional.is_empty() || !arguments.keywords.is_empty();
        let rank_one = matches!(base.kind(self.db), TypeKind::Array { rank: 1, .. });
        if let Some(walked) = self.column_walk(node, base, name, arguments) {
            return Some(walked);
        }
        Some(match name {
            "tofile" | "tobytes" | "astype" => self.array_only(node, name, base, arguments),
            "decode" => self.decode(node, base, arguments),
            "clip" | "nonzero" => self.numpy_method(node, name, (base, element), arguments),
            "flatten" => self.flattened(node, element, arguments),
            "sort" => self.sorted_in_place(node, base, arguments),
            "argmax" | "argmin" => self.extreme_position(node, name, (base, element), arguments),
            "cumsum" | "cumprod" if given || !rank_one => {
                self.walked_along(node, name, (base, element), arguments)
            }
            "round" if given => self.numpy_method(node, name, (base, element), arguments),
            "isna" | "notna" | "dropna" | "fillna" => {
                return self.float_array_missing(node, base, name, arguments);
            }
            _ => return None,
        })
    }

    /// `a.shape`, `a.size`, `a.ndim` or `a.T` on an array, or `None` when `base` is not an array.
    pub(super) fn array_attribute(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let rank = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank as usize,
            TypeKind::Fixed { shape, .. } => shape.rank(),
            TypeKind::TextArray | TypeKind::OptionalArray(_) => 1,
            _ => return None,
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        if let Some(part) = self.complex_array_part(node, base, name) {
            return Some(part);
        }
        Some(match name {
            "shape" => Type::new(self.db, TypeKind::Tuple(vec![int; rank])),
            "size" | "ndim" => int,
            "T" => self.transpose(node, base),
            // `a.unchecked[i]` inside `with unsafe:` reads like `a[i]`, with no bounds check, so
            // outside one it is an error (decision 0010; roadmap 1.9.1002, Neon's issue #1372).
            "unchecked" if self.unsafe_blocks > 0 => base,
            "unchecked" => self.lowerer.error(
                node,
                "`unchecked` skips the bounds check, so it needs `with unsafe:`",
                "outside `with unsafe:`",
                Some("put the access inside `with unsafe:`, or index the array itself: `a[i]`"),
            ),
            _ => {
                let message = format!("`{}` has no attribute `{name}`", self.show(base));
                let hint = numpy_names::attribute_note(name).unwrap_or_else(|| {
                    "an array has `shape`, `size`, `ndim` and, at rank 2, `T`".to_owned()
                });
                self.lowerer
                    .error(node, &message, "not defined", Some(&hint))
            }
        })
    }
}
