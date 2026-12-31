//! What an array of complex numbers has beyond the operators: `abs(z)` (roadmap 1.9.2165), and
//! `NumPy`'s `z.real`, `z.imag`, `z.conjugate()`, `z.sum()` and `z.mean()` (roadmap 3.10.14), the
//! last two along an axis as well (roadmap 1.14.69).
//!
//! Each is a function of `<std>/arrays_complex.byn` or `<std>/arrays_complex_axes.byn`, and its call
//! is recorded at the node that asks for it, so lowering builds it as any call. `abs`, the parts and
//! the conjugate are `@elementwise` functions: they join the whole-array expression they stand in, as `expit(a)`
//! does (decision 0073), and no array is built for `z.real` in `2.0 * z.real`.
//!
//! In `NumPy` `z.real` of an array is a view, so `z.real = x` changes `z`. Here it is a new array,
//! computed on every read as a struct's property is, and changing it is the error `properties` gives
//! for one.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Complex, Item, Key, Type, TypeKind};

/// The library file with the functions of each element and of a whole line or matrix.
const WHOLE: &str = "arrays_complex";

/// The library file with the sums along one axis, and of an array of rank 3.
const ALONG: &str = "arrays_complex_axes";

impl<'db> Body<'db> {
    /// The complex type of the elements of `array`, if it is an `Array` or `Fixed` array of
    /// complex numbers.
    pub(in crate::body) fn complex_element(&self, array: Type<'db>) -> Option<Complex> {
        if self.is_any_array(array) {
            self.complex(self.element_of(array))
        } else {
            None
        }
    }

    /// Whether `name` is an attribute of `base` that is a new array on every read: `real` or
    /// `imag` of an array of complex numbers.
    pub(in crate::body) fn is_complex_array_part(&self, base: Type<'db>, name: &str) -> bool {
        matches!(name, "real" | "imag") && self.complex_element(base).is_some()
    }

    /// `base.name` at `node`, `real` or `imag` of an array of complex numbers: an array of
    /// floats of its shape. `None` for any other array or name.
    pub(in crate::body) fn complex_array_part(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let complex = self.complex_element(base)?;
        let function = match name {
            "real" => "real_part",
            "imag" => "imaginary_part",
            _ => return None,
        };
        let value = self.tree.child(node, Role::Value)?;
        let part = self.part(complex);
        Some(self.complex_elements(node, (name, function), (value, base), part))
    }

    /// The call `base.name(arguments)` at `node` on an array of complex numbers: `conjugate()` or
    /// its short name `conj()`, an array of the same type, and `sum()` and `mean()` of an `Array`
    /// of rank 1 to 3, a complex number. `None` for any other name, and for an array of
    /// anything else.
    pub(in crate::body) fn complex_array_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        self.complex_element(base)?;
        let element = self.element_of(base);
        let function = self.tree.child(node, Role::Function)?;
        let value = self.tree.child(function, Role::Value)?;
        let given = !arguments.positional.is_empty() || !arguments.keywords.is_empty();
        match (name, given) {
            ("conjugate" | "conj", false) => {
                let names = (name, "conjugate");
                Some(self.complex_elements(node, names, (value, base), element))
            }
            ("conjugate" | "conj", true) => {
                self.untyped(arguments);
                let message = format!("`{name}` takes no arguments");
                Some(self.lowerer.error(node, &message, "arguments given", None))
            }
            ("sum" | "mean", false) => {
                let library = match (name, base.kind(self.db)) {
                    ("sum", TypeKind::Array { rank: 1, .. }) => (WHOLE, "total"),
                    ("sum", TypeKind::Array { rank: 2, .. }) => (WHOLE, "matrix_total"),
                    ("sum", TypeKind::Array { rank: 3, .. }) => (ALONG, "cube_total"),
                    (_, TypeKind::Array { rank: 1, .. }) => (WHOLE, "average"),
                    (_, TypeKind::Array { rank: 2, .. }) => (WHOLE, "matrix_average"),
                    (_, TypeKind::Array { rank: 3, .. }) => (ALONG, "cube_average"),
                    _ => {
                        let message = format!("`{name}` of `{}` is not built yet", self.show(base));
                        return Some(self.lowerer.error(
                            node,
                            &message,
                            "complex numbers",
                            Some("it is built for an `Array` of rank 1, 2 or 3"),
                        ));
                    }
                };
                self.complex_call(node, library, &[value], element);
                Some(element)
            }
            ("real" | "imag", _) => Some(self.property_called(node, name, arguments)),
            ("sum" | "mean", true) => {
                Some(self.complex_along(node, (value, base), name, arguments))
            }
            _ => None,
        }
    }

    /// `z.sum(axis=k)` or `z.mean(axis=k)`, `name`, at `node` of the array `value` of the type
    /// `base`, of complex numbers: an array of rank one less. One axis of an `Array` of rank 2 or
    /// 3 is built, and of a line, whose one axis is all of it.
    fn complex_along(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let element = self.element_of(base);
        let axis = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[axis], []) => Some(axis),
            ([], &[(keyword, axis)]) if self.tree.text(keyword, self.text) == "axis" => Some(axis),
            _ => None,
        };
        let axis = axis.filter(|&axis| self.tree.kind(axis) != SyntaxKind::Tuple);
        let library = match (name, base.kind(self.db)) {
            ("sum", TypeKind::Array { rank: 1, .. }) => Some((WHOLE, "total")),
            ("sum", TypeKind::Array { rank: 2, .. }) => Some((ALONG, "line_totals")),
            ("sum", TypeKind::Array { rank: 3, .. }) => Some((ALONG, "cube_line_totals")),
            (_, TypeKind::Array { rank: 1, .. }) => Some((WHOLE, "average")),
            (_, TypeKind::Array { rank: 2, .. }) => Some((ALONG, "line_averages")),
            (_, TypeKind::Array { rank: 3, .. }) => Some((ALONG, "cube_line_averages")),
            _ => None,
        };
        let (Some(axis), Some(library)) = (axis, library) else {
            self.untyped(arguments);
            let message = format!(
                "`{name}` with these arguments is not built yet for `{}`",
                self.show(base)
            );
            let hint = format!(
                "one axis of an `Array` of rank 2 or 3 is, `z.{name}(axis=0)`; for anything else take \
                 it of each part, `z.real.{name}(...)` and `z.imag.{name}(...)`"
            );
            return self
                .lowerer
                .error(node, &message, "complex numbers", Some(&hint));
        };
        let reduced = self.axis_reduction(node, (base, element), name, Some(axis), arguments);
        let given: &[NodeId] = if library.0 == ALONG {
            &[value, axis]
        } else {
            &[value]
        };
        self.complex_call(node, library, given, element);
        reduced
    }

    /// `sum(z)` at `node`, the built-in's call of the line `values` of complex `element`s: what
    /// `z.sum()` gives, as `sum` of an array of floats gives what its method does.
    pub(in crate::body) fn complex_line_sum(
        &mut self,
        node: NodeId,
        values: NodeId,
        element: Type<'db>,
    ) -> Type<'db> {
        self.complex_call(node, (WHOLE, "total"), &[values], element);
        element
    }

    /// The type of `written`, such as `abs`, applied at `node` to each element of the array
    /// `argument`, a node and its type, whose elements are complex numbers: an array of its
    /// shape with elements of type `element`. It is recorded as a call of the `@elementwise`
    /// library function `function`.
    pub(in crate::body) fn complex_elements(
        &mut self,
        node: NodeId,
        (written, function): (&str, &str),
        (argument, array): (NodeId, Type<'db>),
        element: Type<'db>,
    ) -> Type<'db> {
        let element_given = self.element_of(array);
        self.complex_call(node, (WHOLE, function), &[argument], element_given);
        self.applied(node, written, element, &[array], true)
    }

    /// Records at `node` a call with `arguments` of the function `name` of the library file
    /// `file`, [`WHOLE`] or [`ALONG`], whose elements are `element`s; the functions of `complex64`
    /// end in `64`. A missing function is an error at `node`.
    fn complex_call(
        &mut self,
        node: NodeId,
        (file, name): (&'static str, &str),
        arguments: &[NodeId],
        element: Type<'db>,
    ) {
        let name = match self.complex(element) {
            Some(Complex::C64) => format!("{name}64"),
            _ => name.to_owned(),
        };
        let Some((file, function)) = self.library_function(file, &name) else {
            let message = format!("`{name}` is missing from the standard library");
            self.lowerer.error(
                node,
                &message,
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
            return;
        };
        let item = Item::new(self.db, self.lowerer.package, file, function);
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Function(item),
                type_arguments: Vec::new(),
                arguments: arguments.iter().map(|&given| Some(Key(given))).collect(),
            },
        );
    }
}
