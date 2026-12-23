//! What an array of complex numbers has beyond the operators: `abs(z)` (roadmap 1.9.2165), and
//! `NumPy`'s `z.real`, `z.imag`, `z.conjugate()`, `z.sum()` and `z.mean()` (roadmap 3.10.14).
//!
//! Each is a function of `<std>/arrays_complex.byn`, and its call is recorded at the node that
//! asks for it, so lowering builds it as any call. `abs`, the parts and the conjugate are
//! `@elementwise` functions: they join the whole-array expression they stand in, as `expit(a)`
//! does (decision 0073), and no array is built for `z.real` in `2.0 * z.real`.
//!
//! In `NumPy` `z.real` of an array is a view, so `z.real = x` changes `z`. Here it is a new array,
//! computed on every read as a struct's property is, and assigning to it is an error, as it is
//! for one complex number.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Complex, Item, Key, Type, TypeKind};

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
    /// of rank 1 or 2, a complex number. `None` for any other name, and for an array of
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
                    ("sum", TypeKind::Array { rank: 1, .. }) => "total",
                    ("sum", TypeKind::Array { rank: 2, .. }) => "matrix_total",
                    (_, TypeKind::Array { rank: 1, .. }) => "average",
                    (_, TypeKind::Array { rank: 2, .. }) => "matrix_average",
                    _ => {
                        let message = format!("`{name}` of `{}` is not built yet", self.show(base));
                        return Some(self.lowerer.error(
                            node,
                            &message,
                            "complex numbers",
                            Some("it is built for an `Array` of rank 1 or 2"),
                        ));
                    }
                };
                self.complex_call(node, library, value, element);
                Some(element)
            }
            ("real" | "imag", _) => Some(self.property_called(node, name, arguments)),
            ("sum" | "mean", true) => {
                self.untyped(arguments);
                let message = format!(
                    "`{name}` with arguments is not built yet for `{}`",
                    self.show(base)
                );
                let hint = format!(
                    "take it of each part: `z.real.{name}(axis=0)` and `z.imag.{name}(axis=0)`"
                );
                Some(
                    self.lowerer
                        .error(node, &message, "complex numbers", Some(&hint)),
                )
            }
            _ => None,
        }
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
        self.complex_call(node, function, argument, self.element_of(array));
        self.applied(node, written, element, &[array], true)
    }

    /// Records at `node` a call with `argument` of the function `name` of
    /// `<std>/arrays_complex.byn`, whose elements are `element`s; the functions of `complex64`
    /// end in `64`. A missing function is an error at `node`.
    fn complex_call(&mut self, node: NodeId, name: &str, argument: NodeId, element: Type<'db>) {
        let name = match self.complex(element) {
            Some(Complex::C64) => format!("{name}64"),
            _ => name.to_owned(),
        };
        let Some((file, function)) = self.library_function("arrays_complex", &name) else {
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
                arguments: vec![Some(Key(argument))],
            },
        );
    }

    /// Whether `node` is `value.real` or `value.imag` of an array of complex numbers.
    pub(in crate::body) fn is_complex_array_part_read(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self.is_property_read(node)
            && self.tree.child(node, Role::Value).is_some_and(|value| {
                self.type_before(value)
                    .is_some_and(|ty| self.complex_element(ty).is_some())
            })
    }

    /// Reports a change of `node` when it is, or is a part of, `z.real` or `z.imag` of an array
    /// of complex numbers, such as `z.real[0] = 1.0`, and returns whether it did: the change
    /// would be made to the new array the read gives and lost, where `NumPy` changes `z`.
    pub(in crate::body) fn complex_array_part_changed(&mut self, node: NodeId) -> bool {
        let mut place = node;
        while !self.is_complex_array_part_read(place) {
            let kind = self.tree.kind(place);
            let inner = self.tree.child(place, Role::Value);
            match inner.filter(|_| matches!(kind, SyntaxKind::Attribute | SyntaxKind::Subscript)) {
                Some(value) => place = value,
                None => return false,
            }
        }
        let name = self
            .tree
            .child(place, Role::Attribute)
            .map_or("real", |name| self.tree.text(name, self.text));
        let message = format!("`{name}` of an array of complex numbers cannot be changed");
        self.lowerer.error(
            node,
            &message,
            "a new array on every read",
            Some("change the complex numbers themselves: `z[i] = complex(x, z[i].imag)`"),
        );
        true
    }
}
