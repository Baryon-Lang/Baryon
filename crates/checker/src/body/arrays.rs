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
//! - `x in a`, whether any element equals `x`, is in `contains`.

mod contains;
mod from_list;
mod joining;
mod numpy_methods;
mod order;
mod ranges;
mod views;

use super::builtin_keywords::creation_dtype;
use super::calls::Arguments;
use super::{Body, relations};
use crate::forms::is_copy;
use syntax::{Flags, NodeId, Role, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The methods version 0 defines on a `Fixed` array, for messages.
const FIXED_METHODS: &str = concat!(
    "`copy`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, `reshape` ",
    "and `fill`"
);

/// The methods version 0 defines on an `Array`, for messages.
const ARRAY_METHODS: &str = concat!(
    "`copy`, `astype`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, ",
    "`clip`, `reshape`, `fill`, `tofile`, `tobytes` and, for one dimension, `argsort`, `unique`, ",
    "`nunique`, `argmax`, `argmin`, `cumsum`, `cumprod` and `nonzero`"
);

impl<'db> Body<'db> {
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
            "concatenate" | "stack" => return self.array_joined(node, name, arguments),
            "interp" | "arange" | "linspace" | "diff" => {
                return self.array_library(node, name, arguments);
            }
            _ => {}
        }
        if !matches!(name, "zeros" | "ones" | "fill") {
            self.untyped(arguments);
            let message = format!("`Array` has no function `{name}`");
            return self.lowerer.error(
                node,
                &message,
                "not defined",
                Some("arrays are created with `Array.zeros`, `Array.ones`, `Array.fill`, `Array(values)`, `Array.fromfile`, `Array.loadtxt` or `Array.load`"),
            );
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

    /// `Array[f64, 1].zeros(n)`, `Array[f64].zeros((n,))`, or the same with `ones` or `fill`:
    /// the element type written on the class instead of as `dtype`. `class` is the subscript.
    /// The array is the one `Array.zeros(n, dtype=f64)` makes, so lowering builds it the same
    /// way; a rank written on the class must match the shape's.
    pub(super) fn typed_array_function(
        &mut self,
        node: NodeId,
        class: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let written = self.lowerer.arguments(class);
        let written = match written.as_slice() {
            &[element] => {
                let element = self.lowerer.lower(element);
                Type::new(self.db, TypeKind::Array { element, rank: 1 })
            }
            _ => self.lowerer.lower(class),
        };
        let &TypeKind::Array {
            element,
            rank: written_rank,
        } = written.kind(self.db)
        else {
            self.untyped(arguments);
            return written;
        };
        if let Some(refused) = self.other_dtype(name, arguments, element) {
            return refused;
        }
        let ty = self.array_function(node, name, arguments, Some(written));
        let ranked = self.lowerer.arguments(class).len() == 2;
        match ty.kind(self.db) {
            &TypeKind::Array { rank, .. } if ranked && rank != written_rank => {
                let message = format!(
                    "the shape gives {rank} dimension(s), but the class says {written_rank}"
                );
                self.lowerer.error(node, &message, "ranks differ", None)
            }
            _ => ty,
        }
    }

    /// The rank a shape argument gives: the length of a tuple written out, or 1 for a single
    /// integer. Reports a shape that is neither, and an entry that is not an integer.
    fn shape(&mut self, shape: NodeId) -> Option<u32> {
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
            let is_integer = matches!(
                found.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_))
            );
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
        match (name, arguments.positional.as_slice()) {
            ("zeros" | "ones", []) if arguments.keywords.is_empty() => fixed,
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
    /// Types the call of the list method `name` on `base`, a `list` of `item`s, with
    /// `arguments`: `append`, `pop` and `copy`. `pop` with an index is not built yet (roadmap
    /// 1.9.427).
    fn list_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        item: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let nothing = Type::new(self.db, TypeKind::None);
        match (name, arguments.positional.as_slice()) {
            ("append", [value]) => {
                let found = self.expression(*value, Some(item));
                self.consume(*value, found);
                self.expect(*value, item, found, "the list holds");
                nothing
            }
            ("pop", []) => item,
            ("pop", [_]) => {
                self.untyped(arguments);
                self.lowerer.error(
                    node,
                    "`pop` with an index is not built yet",
                    "not built yet",
                    Some("`xs.pop()` takes the last element (roadmap 1.9.427)"),
                );
                item
            }
            ("copy", []) => base,
            _ => {
                self.untyped(arguments);
                let message = format!("`{}` has no method `{name}`", self.show(base));
                self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some("a list has `append`, `pop` and `copy`, and works with `len`, indexing, slicing, `in` and loops"),
                )
            }
        }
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
        let is_array = matches!(base.kind(self.db), TypeKind::Array { .. });
        if is_array
            && let Some(found) = self.array_only_method(node, name, (base, element), arguments)
        {
            return Some(found);
        }
        if matches!(name, "mean" | "var" | "std" | "any" | "all") {
            return Some(self.summary(node, (base, element), name, arguments));
        }
        let reduced = if matches!(name, "sum" | "prod") {
            self.summed(element)
        } else {
            element
        };
        Some(match (name, arguments.positional.as_slice()) {
            ("copy" | "round", []) => base,
            ("reshape", _) => self.reshape(node, (base, element), arguments),
            ("sum" | "prod" | "min" | "max", []) if arguments.keywords.is_empty() => reduced,
            ("sum" | "prod" | "min" | "max", _) => {
                self.axis_or_whole(node, (base, reduced), name, arguments)
            }
            ("argsort" | "unique" | "nunique" | "argmax" | "argmin" | "cumsum" | "cumprod", [])
                if is_array && rank_one && arguments.keywords.is_empty() =>
            {
                self.walked(node, name, base, element)
            }
            ("dot", [other]) => {
                let found = self.expression(*other, Some(base));
                self.expect(*other, base, found, "the dot product needs");
                if !rank_one {
                    let message = format!("`dot` needs a vector, found `{}`", self.show(base));
                    return Some(self.lowerer.error(
                        node,
                        &message,
                        "not rank 1",
                        Some("for a matrix product, use `@`"),
                    ));
                }
                element
            }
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
                let hint = format!("version 0 defines {methods}");
                self.lowerer
                    .error(node, &message, "not defined", Some(&hint))
            }
        })
    }

    /// A method only an `Array` has, `tofile`, `tobytes`, `astype`, `decode`, `clip`,
    /// `nonzero` or `round` with places, or `None` for any other name.
    fn array_only_method(
        &mut self,
        node: NodeId,
        name: &str,
        (base, element): (Type<'db>, Type<'db>),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let given = !arguments.positional.is_empty() || !arguments.keywords.is_empty();
        Some(match name {
            "tofile" | "tobytes" | "astype" => self.array_only(node, name, base, arguments),
            "decode" => self.decode(node, base, arguments),
            "clip" | "nonzero" => self.numpy_method(node, name, (base, element), arguments),
            "round" if given => self.numpy_method(node, name, (base, element), arguments),
            _ => return None,
        })
    }

    /// `a.shape` or `a.size` on an array, or `None` when `base` is not an array.
    pub(super) fn array_attribute(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let rank = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank as usize,
            TypeKind::Fixed { shape, .. } => shape.rank(),
            _ => return None,
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        Some(match name {
            "shape" => Type::new(self.db, TypeKind::Tuple(vec![int; rank])),
            "size" => int,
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
                self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some("an array has `shape`, `size` and, at rank 2, `T`"),
                )
            }
        })
    }
}
