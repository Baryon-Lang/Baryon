//! Arrays in a GPU's memory (decisions 0093 and 0099): the calls of the `gpu` module and the
//! methods of a `DeviceArray`, as calls of [`Builtin::Device`], each of which can fail with
//! `DeviceError`.
//!
//! What a program writes as one call is up to two here, an allocation and a copy:
//!
//! | Source | Steps |
//! | --- | --- |
//! | `gpu.device(name)` | [`Open`](DeviceMethod::Open) |
//! | `gpu.zeros(shape, device=)`, `gpu.zeros_like(d)` | [`Zeros`](DeviceMethod::Zeros) |
//! | `gpu.to_device(a, device=)`, `d.copy()` | `Zeros`, then [`Copy`](DeviceMethod::Copy) |
//! | `d.to_host()` | a new `Array`, then `Copy` |
//! | `gpu.copy_into(to, a)` | a check that the shapes match, then `Copy` |
//!
//! A new array stays a temporary of the statement until its copy is done, so a copy that fails
//! frees it, and then moves to where the call's value goes.

use crate::builder::Builder;
use mir::{
    Argument, Builtin, Constant, ConstantValue, DeviceMethod, Local, Operand, Place, Projection,
    Rvalue,
};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of the built-in `name`, `gpu.zeros` or `DeviceArray.to_host` say, into
    /// `place`, with `given` as the checker recorded the arguments: `None` for one left out.
    pub(crate) fn device_call(
        &mut self,
        place: Place,
        name: &str,
        given: &[Option<NodeId>],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        match (name, given) {
            ("gpu.device", &[device]) => {
                let device = match device {
                    Some(name) => self.text_argument(name),
                    None => self.any_device(),
                };
                self.raising_call(
                    Builtin::Device(DeviceMethod::Open),
                    vec![device],
                    place,
                    node,
                );
            }
            ("gpu.zeros", &[Some(shape), device]) => {
                let lengths = self.shape_lengths(shape);
                let device = self.device_name(device);
                self.device_zeros(device, lengths, place, node);
            }
            ("gpu.zeros_like", &[Some(model)]) => {
                let model = self.borrow(model);
                let lengths = self.all_lengths(&model, ty, node);
                self.device_zeros(Argument::Borrow(model), lengths, place, node);
            }
            ("gpu.to_device", &[Some(array), device]) => {
                let source = self.borrow(array);
                let device = self.device_name(device);
                self.device_copy_of(device, &source, ty, place, node);
            }
            ("DeviceArray.copy", &[Some(array)]) => {
                let source = self.borrow(array);
                self.device_copy_of(Argument::Borrow(source.clone()), &source, ty, place, node);
            }
            ("DeviceArray.to_host", &[Some(array)]) => {
                let source = self.borrow(array);
                let lengths = self.all_lengths(&source, ty, node);
                let made = self.temporary(ty, node);
                self.assign(Place::from(made), Rvalue::NewArray(ty, lengths), node);
                self.device_filled(made, &source, place, node);
            }
            ("gpu.copy_into", &[Some(to), Some(from)]) => {
                let target_type = self.ty(to);
                let target = self.borrow(to);
                let source = self.borrow(from);
                for dimension in 0..self.rank(target_type) {
                    let expected = self.length(&target, target_type, dimension, node);
                    let found = self.length(&source, target_type, dimension, node);
                    self.same_length(dimension, expected, found, node);
                }
                self.device_copy(target, source, place, node);
            }
            _ => self.unsupported(node, "this call of the `gpu` module"),
        }
    }

    /// A new `DeviceArray` of type `ty` on `device`, holding what the array at `source` holds,
    /// into `place`.
    fn device_copy_of(
        &mut self,
        device: Argument<'db>,
        source: &Place,
        ty: Type<'db>,
        place: Place,
        node: NodeId,
    ) {
        let lengths = self.all_lengths(source, ty, node);
        let made = self.temporary(ty, node);
        self.device_zeros(device, lengths, Place::from(made), node);
        self.device_filled(made, source, place, node);
    }

    /// Copies the array at `source` into the new array `made`, which goes away if that fails,
    /// and then moves it to `place`.
    fn device_filled(&mut self, made: Local, source: &Place, place: Place, node: NodeId) {
        self.drop_later(made);
        let nothing = Type::new(self.db, TypeKind::None);
        let done = self.temporary(nothing, node);
        self.device_copy(Place::from(made), source.clone(), Place::from(done), node);
        self.forget_temporary(made);
        self.assign(place, Rvalue::Use(Operand::Move(Place::from(made))), node);
    }

    /// The call that makes a `DeviceArray` of zeros with `lengths` on `device`, into `place`.
    fn device_zeros(
        &mut self,
        device: Argument<'db>,
        lengths: Vec<Operand<'db>>,
        place: Place,
        node: NodeId,
    ) {
        let arguments = std::iter::once(device)
            .chain(lengths.into_iter().map(Argument::Owned))
            .collect();
        self.raising_call(Builtin::Device(DeviceMethod::Zeros), arguments, place, node);
    }

    /// The call that copies the elements of `from` into `to`, whose `None` goes into `place`.
    fn device_copy(&mut self, to: Place, from: Place, place: Place, node: NodeId) {
        let arguments = vec![Argument::InOut(to), Argument::Borrow(from)];
        self.raising_call(Builtin::Device(DeviceMethod::Copy), arguments, place, node);
    }

    /// The name of the `Device` that `device`, a `device=`, gives, or the best one's `None`.
    fn device_name(&mut self, device: Option<NodeId>) -> Argument<'db> {
        match device {
            Some(device) => Argument::Borrow(self.borrow(device).project(Projection::Field(0))),
            None => self.any_device(),
        }
    }

    /// The constant `None`, which asks for the best device of the machine.
    fn any_device(&self) -> Argument<'db> {
        Argument::Owned(Operand::Constant(Constant {
            ty: Type::new(self.db, TypeKind::None),
            value: ConstantValue::None,
        }))
    }

    /// The length of every dimension of the array at `array`, which has the rank of `ty`.
    fn all_lengths(&mut self, array: &Place, ty: Type<'db>, node: NodeId) -> Vec<Operand<'db>> {
        (0..self.rank(ty))
            .map(|dimension| self.length(array, ty, dimension, node))
            .collect()
    }
}
