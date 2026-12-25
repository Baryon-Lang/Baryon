//! The standard `gpu` module (decisions 0093 and 0099): arrays in a GPU's memory, and the
//! visible copies between them and the host's.
//!
//! | Written | Gives |
//! | --- | --- |
//! | `gpu.device()`, `gpu.device(name)` | the machine's best GPU, or the one with that name |
//! | `gpu.to_device(a, device=)` | a new `DeviceArray` holding a copy of the array `a` |
//! | `gpu.zeros(shape, dtype=, device=)` | a new `DeviceArray` of zeros |
//! | `gpu.zeros_like(d)` | one of `d`'s shape, on `d`'s device |
//! | `gpu.copy_into(to, a)` | nothing: `to` now holds what `a` holds, neither made anew |
//! | `d.to_host()`, `d.copy()` | a new `Array`, or a new `DeviceArray` on the same device |
//!
//! Each can fail, so its type is `Raises[..., DeviceError]`. The compiler builds them in, since
//! they work for every element type and rank, so they are checked here rather than against
//! declared signatures. A `DeviceArray` has `shape`, `size` and `len(d)`, which stay on the
//! host. Its elements are read and written only in a `prange` loop, which then runs on the GPU
//! (the `device_loops` module): a single element read from the host would be a copy across the
//! bus that nobody can see in the source.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::parallel::Kind;
use super::relations;
use syntax::{NodeId, SyntaxKind};
use types::{Call, Callee, Float, Integer, Key, Mode, Primitive, Type, TypeKind};

/// The library file and module name of everything here.
pub(super) const MODULE: &str = "gpu";

/// What to do instead of using a whole `DeviceArray` on the host.
const WHOLE: &str = "write the work as a `prange` loop, which runs on the GPU, or copy the array \
                     back with `to_host()`";

impl<'db> Body<'db> {
    /// The call `node`, `gpu.member(arguments)`. `expected` is the type the context needs,
    /// which gives `gpu.zeros` its element type.
    pub(super) fn gpu_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        match member {
            "device" => self.gpu_device(node, arguments),
            "to_device" => self.copied_to_device(node, arguments),
            "zeros" => self.device_zeros(node, arguments, expected),
            "zeros_like" => self.device_zeros_like(node, arguments),
            "copy_into" => self.copy_into(node, arguments),
            _ => {
                self.untyped(arguments);
                let message = format!("`gpu.{member}` is not in Baryon yet");
                self.lowerer.error(
                    node,
                    &message,
                    "not built",
                    Some(
                        "`gpu` has `device`, `to_device`, `zeros`, `zeros_like`, `copy_into`, \
                         `DeviceArray`, `Device`, `DeviceError` and `DeviceErrorKind`",
                    ),
                )
            }
        }
    }

    /// `gpu.device()` or `gpu.device(name)`: a `Device`.
    fn gpu_device(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let Some(slots) = self.device_slots(node, "gpu.device", &["name"], 0, arguments) else {
            return self.lowerer.unknown();
        };
        let text = Type::new(self.db, TypeKind::Str);
        let name = slots[0].filter(|&name| self.tree.kind(name) != SyntaxKind::None);
        if let Some(name) = name {
            let found = self.expression(name, Some(text));
            self.expect(name, text, found, "a device's name is");
        }
        let Some(device) = self.library_class_in(MODULE, "Device") else {
            return self.lowerer.unknown();
        };
        self.record_device_call(node, "gpu.device", vec![name]);
        self.raises_device_error(device)
    }

    /// `gpu.to_device(a, device=)`: a `DeviceArray` of `a`'s element type and rank.
    fn copied_to_device(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let names = ["a", "device"];
        let Some(slots) = self.device_slots(node, "gpu.to_device", &names, 1, arguments) else {
            return self.lowerer.unknown();
        };
        let Some(array) = slots[0] else {
            return self.lowerer.unknown();
        };
        let found = self.expression(array, None);
        let device = self.device_argument(slots[1]);
        let &TypeKind::Array { element, rank } = found.kind(self.db) else {
            if relations::is_unknown(self.db, found) {
                return found;
            }
            let message = format!(
                "`gpu.to_device` takes an `Array`, found `{}`",
                self.show(found)
            );
            let hint = match found.kind(self.db) {
                TypeKind::DeviceArray { .. } => {
                    "it is on a GPU already; `d.copy()` makes a second one there"
                }
                TypeKind::Quantity { value, .. }
                    if matches!(value.kind(self.db), TypeKind::Array { .. }) =>
                {
                    "copy its numbers, `gpu.to_device(a.value)`, and give each one its unit in \
                     the loop, `d[i] * u.km`"
                }
                TypeKind::Fixed { .. }
                | TypeKind::Primitive(_)
                | TypeKind::Quantity { .. }
                | TypeKind::Struct(_) => {
                    "a loop on the GPU reads a value like this one as it is: only an `Array` \
                     needs a copy first"
                }
                _ => "a list of numbers becomes one with `Array(values)`",
            };
            return self
                .lowerer
                .error(array, &message, "not an `Array`", Some(hint));
        };
        if !self.device_element(array, element) {
            return self.lowerer.unknown();
        }
        self.record_device_call(node, "gpu.to_device", vec![Some(array), device]);
        let made = Type::new(self.db, TypeKind::DeviceArray { element, rank });
        self.raises_device_error(made)
    }

    /// `gpu.zeros(shape, dtype=, device=)`: a `DeviceArray` of `f64` unless `dtype` or the type
    /// the context needs says otherwise, as `Array.zeros` is.
    fn device_zeros(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let names = ["shape", "dtype", "device"];
        let Some(slots) = self.device_slots(node, "gpu.zeros", &names, 1, arguments) else {
            return self.lowerer.unknown();
        };
        let Some(shape) = slots[0] else {
            return self.lowerer.unknown();
        };
        let rank = self.shape(shape);
        let dtype = slots[1].map(|dtype| (dtype, self.lowerer.lower(dtype)));
        let device = self.device_argument(slots[2]);
        let context = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::DeviceArray { element, .. }) => Some(*element),
            _ => None,
        };
        let element = dtype.map(|(_, ty)| ty).or(context).unwrap_or_else(|| {
            Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
        });
        let place = dtype.map_or(node, |(dtype, _)| dtype);
        let (Some(rank), true) = (rank, self.device_element(place, element)) else {
            return self.lowerer.unknown();
        };
        self.record_device_call(node, "gpu.zeros", vec![Some(shape), device]);
        let made = Type::new(self.db, TypeKind::DeviceArray { element, rank });
        self.raises_device_error(made)
    }

    /// `gpu.zeros_like(d)`: a `DeviceArray` of `d`'s type.
    fn device_zeros_like(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let Some(slots) = self.device_slots(node, "gpu.zeros_like", &["d"], 1, arguments) else {
            return self.lowerer.unknown();
        };
        let Some(model) = slots[0] else {
            return self.lowerer.unknown();
        };
        let found = self.expression(model, None);
        if relations::is_unknown(self.db, found) {
            return found;
        }
        if !matches!(found.kind(self.db), TypeKind::DeviceArray { .. }) {
            let message = format!(
                "`gpu.zeros_like` takes a `DeviceArray`, found `{}`",
                self.show(found)
            );
            return self.lowerer.error(
                model,
                &message,
                "not on a GPU",
                Some("`gpu.zeros(a.shape[0])` makes one of an array's length"),
            );
        }
        self.record_device_call(node, "gpu.zeros_like", vec![Some(model)]);
        self.raises_device_error(found)
    }

    /// `gpu.copy_into(to, a)`: at least one of the two is a `DeviceArray`, and both hold one
    /// element type in one number of dimensions. `to` is changed.
    fn copy_into(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let names = ["to", "a"];
        let Some(slots) = self.device_slots(node, "gpu.copy_into", &names, 2, arguments) else {
            return self.lowerer.unknown();
        };
        let (Some(to), Some(from)) = (slots[0], slots[1]) else {
            return self.lowerer.unknown();
        };
        let (target, source) = (self.expression(to, None), self.expression(from, None));
        if relations::is_unknown(self.db, target) || relations::is_unknown(self.db, source) {
            return self.lowerer.unknown();
        }
        let part = |ty: Type<'db>| match *ty.kind(self.db) {
            TypeKind::Array { element, rank } => Some((false, element, rank)),
            TypeKind::DeviceArray { element, rank } => Some((true, element, rank)),
            _ => None,
        };
        let (parts, shown) = (
            part(target).zip(part(source)),
            (self.show(target), self.show(source)),
        );
        let problem = match parts {
            None => Some((
                format!(
                    "`gpu.copy_into` copies between arrays, found `{}` and `{}`",
                    shown.0, shown.1
                ),
                "each is an `Array` or a `DeviceArray`",
            )),
            Some(((false, ..), (false, ..))) => Some((
                "neither array of this `gpu.copy_into` is on a GPU".to_owned(),
                "between two arrays of the host write `to[:] = a`",
            )),
            Some(((_, element, rank), (_, other, other_rank)))
                if element != other || rank != other_rank =>
            {
                Some((
                    format!("a `{}` cannot be copied into a `{}`", shown.1, shown.0),
                    "the copy moves the elements as they are, so both have one element type and \
                     one number of dimensions",
                ))
            }
            Some(_) => None,
        };
        if let Some((message, hint)) = problem {
            return self
                .lowerer
                .error(node, &message, "cannot be copied", Some(hint));
        }
        self.record_device_call(node, "gpu.copy_into", vec![Some(to), Some(from)]);
        self.pass(&[
            Passed {
                node: to,
                mode: Mode::InOut,
                ty: target,
            },
            Passed {
                node: from,
                mode: Mode::Borrow,
                ty: source,
            },
        ]);
        let nothing = Type::new(self.db, TypeKind::None);
        self.raises_device_error(nothing)
    }

    /// `d.to_host()` or `d.copy()`, the call `node` of the method `name` of `value`, a
    /// `DeviceArray` of type `base`. `None` when `base` is another type.
    pub(super) fn device_method(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let &TypeKind::DeviceArray { element, rank } = base.kind(self.db) else {
            return None;
        };
        let (callee, made) = match name {
            "to_host" => ("DeviceArray.to_host", TypeKind::Array { element, rank }),
            "copy" => ("DeviceArray.copy", TypeKind::DeviceArray { element, rank }),
            _ => {
                self.untyped(arguments);
                let message = format!("`{}` has no method `{name}`", self.show(base));
                return Some(self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some(
                        "a `DeviceArray` has `to_host()` and `copy()`; for any other work on it \
                         write a `prange` loop, or bring it back with `to_host()`",
                    ),
                ));
            }
        };
        if self.device_slots(node, callee, &[], 0, arguments).is_none() {
            return Some(self.lowerer.unknown());
        }
        self.record_device_call(node, callee, vec![Some(value)]);
        let made = Type::new(self.db, made);
        Some(self.raises_device_error(made))
    }

    /// `d.shape` or `d.size` on a `DeviceArray` of type `base`, or `None` for another type.
    pub(super) fn device_attribute(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
    ) -> Option<Type<'db>> {
        let &TypeKind::DeviceArray { rank, .. } = base.kind(self.db) else {
            return None;
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        Some(match name {
            "shape" => Type::new(self.db, TypeKind::Tuple(vec![int; rank as usize])),
            "size" => int,
            _ => {
                let message = format!("`{}` has no attribute `{name}`", self.show(base));
                self.lowerer.error(
                    node,
                    &message,
                    "not defined",
                    Some("a `DeviceArray` has `shape` and `size`"),
                )
            }
        })
    }

    /// `d[indices]` on a `DeviceArray` of type `base`: a view of its memory, when an index is a
    /// slice or `None`, or an element, in a `prange` loop, which runs on the GPU for it. `None` when `base` is another type.
    pub(super) fn device_item(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        indices: &[NodeId],
    ) -> Option<Type<'db>> {
        let &TypeKind::DeviceArray { element, rank } = base.kind(self.db) else {
            return None;
        };
        let part = indices
            .iter()
            .any(|&index| matches!(self.tree.kind(index), SyntaxKind::Slice | SyntaxKind::None));
        let on_device = self
            .parallel
            .iter()
            .any(|parallel| parallel.kind == Kind::Parallel);
        if part && on_device {
            return Some(self.lowerer.error(
                node,
                "a loop on a GPU cannot take a slice of a `DeviceArray`",
                "a view in the loop",
                Some(
                    "index one element at a time, or take the slice before the loop, in a call \
                     of a function that holds it",
                ),
            ));
        }
        if part {
            let view = self.array_index(node, base, element, rank as usize, indices);
            return Some(match view.kind(self.db) {
                &TypeKind::Array { element, rank } => {
                    Type::new(self.db, TypeKind::DeviceArray { element, rank })
                }
                _ => view,
            });
        }
        if !on_device {
            return Some(self.lowerer.error(
                node,
                "an element of a `DeviceArray` is only in reach of a `prange` loop",
                "read or written from the host",
                Some(
                    "copy the array back and index that, `host = d.to_host()`, or do the work \
                     in `for i in prange(n):`, which runs on the GPU (decision 0093)",
                ),
            ));
        }
        Some(self.array_index(node, base, element, rank as usize, indices))
    }

    /// Whether `target`, an assignment's target of type `held`, is a slice of a `DeviceArray`,
    /// after reporting it: only a call that can fail copies to a device.
    pub(super) fn device_slice_assigned(&mut self, target: NodeId, held: Type<'db>) -> bool {
        let refused = self.is_device_array(held) && self.is_view(target);
        if refused {
            let place = self.tree.text(target, self.text);
            self.lowerer.error(
                target,
                "a slice of a `DeviceArray` cannot be assigned to",
                "a copy to the GPU, which can fail",
                Some(&format!(
                    "write the copy as a call, `gpu.copy_into({place}, a)`"
                )),
            );
        }
        refused
    }

    /// Whether `argument`, of type `ty` and passed as `InOut`, is a slice of a `DeviceArray`,
    /// after reporting it. A function may give an `InOut` parameter a new array, which a slice,
    /// owning nothing, cannot take. An array of the host is passed as a copy that is written
    /// back; on a device each of those copies could fail, with nothing in the source to say so.
    pub(super) fn device_slice_changed(&mut self, argument: NodeId, ty: Type<'db>) -> bool {
        let refused = self.is_device_array(ty) && self.is_view(argument);
        if refused {
            self.lowerer.error(
                argument,
                "a slice of a `DeviceArray` cannot be passed as `InOut`",
                "a view of memory on the GPU",
                Some(
                    "pass the whole array and the range to change, `fill(d, 1, n)`, or change a \
                     copy and put it back with `gpu.copy_into`",
                ),
            );
        }
        refused
    }

    /// Whether `ty` is a `DeviceArray`.
    pub(super) fn is_device_array(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::DeviceArray { .. })
    }

    /// Reports `what` at `node`, work on a whole `DeviceArray` that only an array of the host
    /// can do.
    pub(super) fn not_on_host(&mut self, node: NodeId, what: &str) -> Type<'db> {
        let message = format!("a `DeviceArray` is on a GPU, so {what} cannot read it here");
        self.lowerer
            .error(node, &message, "needs an array of the host", Some(WHOLE))
    }

    /// Reports `node`, a value of type `ty` that `print`, `str` or an f-string shows, when it is
    /// or holds a `DeviceArray`, whose elements the host cannot reach.
    pub(super) fn shows_no_device_array(&mut self, node: NodeId, ty: Type<'db>) {
        if relations::holds_device_array(self.db, ty) {
            self.lowerer.error(
                node,
                "a `DeviceArray` is on a GPU, so it cannot be shown from here",
                "needs an array of the host",
                Some("copy it back first: `print(d.to_host())`"),
            );
        }
    }

    /// Checks `device=`, a `Device`, when the call gives it, and returns it unless it is a
    /// written `None`, which means what leaving it out means: the best device.
    fn device_argument(&mut self, device: Option<NodeId>) -> Option<NodeId> {
        let device = device.filter(|&device| self.tree.kind(device) != SyntaxKind::None)?;
        let wanted = self.library_class_in(MODULE, "Device")?;
        let found = self.expression(device, Some(wanted));
        self.expect(device, wanted, found, "`device=` is");
        Some(device)
    }

    /// Whether arrays of `element` can be on a GPU, after reporting at `node` one that cannot.
    fn device_element(&mut self, node: NodeId, element: Type<'db>) -> bool {
        let Some(refused) = self.not_on_device(element) else {
            return true;
        };
        let message = format!(
            "a `DeviceArray` cannot hold `{}`: {refused}",
            self.show(element)
        );
        self.lowerer.error(
            node,
            &message,
            "cannot be on a GPU",
            Some(
                "its elements are numbers, `bool`, `Fixed` arrays, enums, or `Copy` structs of \
                 those (decision 0099)",
            ),
        );
        false
    }

    /// `Raises[value, DeviceError]`, or the unknown type when the package has no library.
    fn raises_device_error(&mut self, value: Type<'db>) -> Type<'db> {
        match self.library_class_in(MODULE, "DeviceError") {
            Some(error) => Type::new(
                self.db,
                TypeKind::Fallible {
                    value,
                    errors: vec![error],
                },
            ),
            None => self.lowerer.unknown(),
        }
    }

    /// Records the call `node` of the built-in `name` with `arguments`, for lowering.
    fn record_device_call(&mut self, node: NodeId, name: &str, arguments: Vec<Option<NodeId>>) {
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: arguments
                .into_iter()
                .map(|argument| argument.map(Key))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
    }

    /// The argument given for each of the parameters `names` of the built-in `callee`, by
    /// position or by keyword, of which the first `required` must be there. `None` after
    /// reporting arguments that do not fit, which are typed then.
    fn device_slots(
        &mut self,
        node: NodeId,
        callee: &str,
        names: &[&str],
        required: usize,
        arguments: &Arguments,
    ) -> Option<Vec<Option<NodeId>>> {
        let mut slots = vec![None; names.len()];
        let mut fits = arguments.positional.len() <= names.len();
        for (slot, &argument) in slots.iter_mut().zip(&arguments.positional) {
            *slot = Some(argument);
        }
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            match names.iter().position(|&name| name == written) {
                Some(position) if slots[position].is_none() => slots[position] = Some(value),
                _ => fits = false,
            }
        }
        if fits && slots.iter().take(required).all(Option::is_some) {
            return Some(slots);
        }
        self.untyped(arguments);
        let message = if names.is_empty() {
            format!("`{callee}` takes no arguments")
        } else {
            let shown: Vec<String> = (0..)
                .zip(names)
                .map(|(position, name)| {
                    let optional = if position < required { "" } else { "=" };
                    format!("`{name}{optional}`")
                })
                .collect();
            format!("`{callee}` takes {}", shown.join(", "))
        };
        self.lowerer.error(node, &message, "wrong arguments", None);
        None
    }
}
