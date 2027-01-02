//! `NumPy`'s names on arrays that the `arrays` module hands on: the `Array` functions written
//! in Baryon, and `a.astype(dtype)` (roadmap 1.14.7).
//!
//! `Array.interp(x, xp, fp)` (decision 0069), `Array.arange` and `Array.linspace` (roadmap
//! 1.14.7) and `Array.diff(a)` (roadmap 1.14.9), which is generic over the element type, and
//! `Array.unravel_index(indices, shape)` (roadmap 4.2.18.21) are functions of the same names in
//! `<std>/arrays.byn` or `<std>/arrays_positions.byn` (decision 0038), called through `Array` as
//! `numpy.loadtxt` became `Array.loadtxt` (decision 0043). Each call is checked as a call of
//! that function, so its arguments, keywords and defaults are the function's. `arange` and
//! `linspace` are overloaded (decision 0067), one function for whole numbers and one for floats,
//! so `Array.arange(5)` is an `Array[int, 1]` and `Array.arange(0.0, 1.0, 0.25)` an
//! `Array[f64, 1]`, as `NumPy` gives.
//!
//! `a.astype(dtype)` gives a new array of the same shape with every element converted to
//! another number type. Each element converts as the call `dtype(x)` converts one number
//! (decision 0014), so the method takes what that call takes: a `bool`, an integer or a float
//! to any integer, float or complex type, and a complex number to a complex type. A conversion
//! that would lose a value panics, as the call does, where `NumPy` wraps the number or leaves
//! it undefined.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::NodeId;
use types::{Primitive, Type, TypeKind};

/// What `astype` takes, for its messages.
const ASTYPE: &str = "for example `a.astype(f32)` or `a.astype(int)`";

impl<'db> Body<'db> {
    /// `Array.arange(…)`, `Array.interp(…)`, `Array.indices(…)` and the others of `module`, the
    /// function `name`, checked as that library file's function of the name.
    pub(in crate::body) fn array_library(
        &mut self,
        node: NodeId,
        module: &str,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.array_library_in(node, (module, name), &format!("Array.{name}"), arguments)
    }

    /// The call `node` checked as a call of `function` of the library file `<std>/{module}.byn`,
    /// named `callee` in messages.
    pub(super) fn array_library_in(
        &mut self,
        node: NodeId,
        (module, function): (&str, &str),
        callee: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let Some((file, function)) = self.library_function(module, function) else {
            self.untyped(arguments);
            let message = format!("`{callee}` is missing from the standard library");
            return self.lowerer.error(
                node,
                &message,
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
        };
        self.call_item(node, callee, file, function, arguments)
    }

    /// `a.astype(dtype)` on an `Array` of `element`s of the rank `rank`: one type, positional
    /// or as `dtype=`. The result is an `Array` of that type and the same rank.
    pub(in crate::body) fn array_astype(
        &mut self,
        node: NodeId,
        (element, rank): (Type<'db>, u32),
        arguments: &Arguments,
    ) -> Type<'db> {
        let dtype = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[dtype], []) => Some(dtype),
            (&[], &[(keyword, dtype)]) if self.tree.text(keyword, self.text) == "dtype" => {
                Some(dtype)
            }
            _ => None,
        };
        let Some(dtype) = dtype else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`astype` takes one type, the type of the new array's elements",
                "wrong arguments",
                Some(ASTYPE),
            );
        };
        let target = self.lowerer.lower(dtype);
        let from = match element.kind(self.db) {
            TypeKind::Primitive(primitive) => Some(*primitive),
            _ => None,
        };
        let to = match target.kind(self.db) {
            TypeKind::Primitive(primitive) => Some(*primitive),
            _ => None,
        };
        let (message, hint) = match (from, to) {
            (Some(Primitive::Complex(_)), Some(Primitive::Complex(_)))
            | (
                Some(Primitive::Bool | Primitive::Integer(_) | Primitive::Float(_)),
                Some(Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_)),
            ) => {
                return Type::new(
                    self.db,
                    TypeKind::Array {
                        element: target,
                        rank,
                    },
                );
            }
            (Some(Primitive::Complex(_)), Some(Primitive::Integer(_) | Primitive::Float(_))) => (
                "`astype` cannot convert complex numbers to real ones".to_owned(),
                "a complex number has two parts; pick what the real number is in a loop, such as \
                 `z.real` or `abs(z)`",
            ),
            (Some(_), Some(Primitive::Bool)) => (
                "`astype` cannot convert to `bool` yet".to_owned(),
                "compare instead: `a != 0` is an array of `bool`",
            ),
            (None, _) => (
                format!(
                    "`astype` cannot convert elements of type `{}`",
                    self.show(element)
                ),
                "it converts arrays of numbers and of `bool`",
            ),
            (_, None) => (
                format!("`astype` cannot convert to `{}`", self.show(target)),
                "the type is a number type, such as `f32`, `int` or `complex128`",
            ),
        };
        self.lowerer
            .error(node, &message, "not converted", Some(hint))
    }
}
