//! Arrays in a GPU's memory (decisions 0093 and 0099): making one, copying one and giving its
//! memory back, each a call of the runtime, which talks to the GPU's driver. The `device_loop`
//! module runs loops over them.
//!
//! A `DeviceArray[T, rank]` value is the layout [`types::layout`] gives it, all 64-bit words: the
//! runtime's handle of the memory, the memory's address on the device, then each dimension's
//! length and stride in elements, as an `Array` has. In LLVM that is
//! `{ ptr, i64, [rank x i64], [rank x i64] }`. It is always whole and row-major.
//!
//! Each call can fail and raises the way a compiled function does (the `call` module): its last
//! parameter is the address of the error edge's local, a `Raises[None, DeviceError]`, and it
//! returns an `i1` that is true when it failed.
//!
//! | Built-in | Runtime calls |
//! | --- | --- |
//! | [`Open`](DeviceMethod::Open) | `baryon_rt_gpu_device(name, length, out, error)` |
//! | [`Zeros`](DeviceMethod::Zeros) | `baryon_rt_gpu_allocate`, or `_allocate_like` beside another array |
//! | [`Copy`](DeviceMethod::Copy) | `baryon_rt_gpu_write`, `_read` or `_copy`, by which side is on the host |
//! | a drop | `baryon_rt_gpu_free(handle)` |

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::panic::Failure;
use mir::{Argument, BlockId, ConstantValue, DeviceMethod, ErrorEdge, Operand, Place};
use types::{Declared, Float, Primitive, Type, TypeKind};

/// Which field of a `DeviceArray` holds the lengths; the strides follow.
pub(crate) const LENGTHS: u32 = 2;

/// Where a runtime call that can fail goes next: where to when it succeeds, and its error edge.
type Next<'e> = (BlockId, &'e ErrorEdge);

impl<'db> Function<'_, '_, 'db> {
    /// Writes a call of the operation `method` on device memory, its result at `destination`,
    /// going to `target`, or to the error edge's block with the `DeviceError` in its local.
    pub(crate) fn device_call(
        &mut self,
        method: DeviceMethod,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
        error: Option<&ErrorEdge>,
    ) -> Result<(), Unsupported> {
        let wrong = || Unsupported::new(format!("`{}` with these arguments", method.name()));
        let next = (target, error.ok_or_else(wrong)?);
        match (method, arguments) {
            (DeviceMethod::Open, [name]) => {
                let (name, length) = self.device_name(name)?;
                let (out, _) = self.place(destination)?;
                self.device_fallible(
                    "baryon_rt_gpu_device",
                    &format!("ptr {name}, i64 {length}, ptr {out}"),
                    next,
                )
            }
            (DeviceMethod::Zeros, [device, lengths @ ..]) => {
                self.device_zeros(device, lengths, destination, next)
            }
            (DeviceMethod::Copy, [Argument::InOut(to), Argument::Borrow(from)]) => {
                self.device_copy(to, from, next)
            }
            _ => Err(wrong()),
        }
    }

    /// The bytes and length of a device's name, a null pointer for the constant `None`, which
    /// asks for the best device.
    fn device_name(&mut self, name: &Argument<'db>) -> Result<(String, String), Unsupported> {
        match name {
            Argument::Owned(Operand::Constant(constant))
                if constant.value == ConstantValue::None =>
            {
                Ok(("null".to_owned(), "0".to_owned()))
            }
            _ => self.text_argument(name),
        }
    }

    /// Writes a call of the runtime function `symbol` with `arguments`, written `ptr %1, i64 8`,
    /// and the address of its error last, and the branch on whether it failed.
    fn device_fallible(
        &mut self,
        symbol: &str,
        arguments: &str,
        (target, edge): Next<'_>,
    ) -> Result<(), Unsupported> {
        let (raised, _) = self.place(&edge.error.into())?;
        let mut parameters: Vec<&str> = arguments
            .split(", ")
            .map(|argument| argument.rsplit_once(' ').map_or(argument, |(ty, _)| ty))
            .collect();
        parameters.push("ptr");
        self.declare(
            symbol,
            &format!(
                "declare zeroext i1 @{symbol}({}) nounwind",
                parameters.join(", ")
            ),
        );
        let failed = self.emit(&format!(
            "call zeroext i1 @{symbol}({arguments}, ptr {raised})"
        ));
        self.line(&format!(
            "br i1 {failed}, label %{}, label %{}",
            block_label(edge.target),
            block_label(target)
        ));
        Ok(())
    }

    /// A new `DeviceArray` of zeros at `destination`, with one of `lengths` per dimension, on
    /// `device`: a name, `None` for the best, or another array for the device that one is on.
    ///
    /// The whole header but the memory is written first, since the runtime's own write of the
    /// memory ends the block. Nothing reads the destination when the call fails.
    fn device_zeros(
        &mut self,
        device: &Argument<'db>,
        lengths: &[Argument<'db>],
        destination: &Place,
        next: Next<'_>,
    ) -> Result<(), Unsupported> {
        let (address, ty) = self.place(destination)?;
        let &TypeKind::DeviceArray { element, .. } = ty.kind(self.types.db) else {
            return Err(self.types.unsupported(ty));
        };
        let mut values = Vec::with_capacity(lengths.len());
        for length in lengths {
            let Argument::Owned(length) = length else {
                return Err(Unsupported::new("a device array of this length"));
            };
            let (length, _) = self.value(length)?;
            let whole = self.emit(&format!("icmp sge i64 {length}, 0"));
            let failure = Failure::Message("array length is negative".to_owned());
            self.check(&whole, &failure);
            values.push(length);
        }
        let (strides, count) = self.row_major(&values);
        let header = self.types.value(ty)?;
        for (part, values) in [(LENGTHS, &values), (LENGTHS + 1, &strides)] {
            for (dimension, value) in values.iter().enumerate() {
                let field = self.emit(&format!(
                    "getelementptr inbounds {header}, ptr {address}, i32 0, i32 {part}, \
                     i32 {dimension}"
                ));
                self.line(&format!("store i64 {value}, ptr {field}"));
            }
        }
        let size = self.element_size(element)?;
        if let Argument::Borrow(place) = device
            && let (like, ty) = self.place(place)?
            && matches!(ty.kind(self.types.db), TypeKind::DeviceArray { .. })
        {
            let like = self.emit(&format!("load ptr, ptr {like}"));
            return self.device_fallible(
                "baryon_rt_gpu_allocate_like",
                &format!("ptr {like}, i64 {count}, i64 {size}, ptr {address}"),
                next,
            );
        }
        let (name, length) = self.device_name(device)?;
        let float64 = u8::from(self.holds_f64(element));
        self.device_fallible(
            "baryon_rt_gpu_allocate",
            &format!(
                "ptr {name}, i64 {length}, i64 {count}, i64 {size}, i1 zeroext {float64}, \
                 ptr {address}"
            ),
            next,
        )
    }

    /// Copies the elements of the array at `from` into the array at `to`, one of them on a
    /// device at least. Lowering checked that their shapes match.
    fn device_copy(&mut self, to: &Place, from: &Place, next: Next<'_>) -> Result<(), Unsupported> {
        let ((to, to_type), (from, from_type)) = (self.place(to)?, self.place(from)?);
        let on_device = |ty: Type<'db>| match *ty.kind(self.types.db) {
            TypeKind::DeviceArray { element, rank } => Some((element, rank)),
            _ => None,
        };
        let (device, host, symbol) = match (on_device(to_type), on_device(from_type)) {
            (Some((element, rank)), Some(_)) => {
                let mut bytes = self.element_size(element)?.to_string();
                let header = self.types.value(to_type)?;
                for dimension in 0..rank {
                    let field = self.emit(&format!(
                        "getelementptr inbounds {header}, ptr {to}, i32 0, i32 {LENGTHS}, \
                         i32 {dimension}"
                    ));
                    let length = self.emit(&format!("load i64, ptr {field}"));
                    bytes = self.emit(&format!("mul i64 {bytes}, {length}"));
                }
                let [to, from] = [to, from].map(|at| self.emit(&format!("load ptr, ptr {at}")));
                return self.device_fallible(
                    "baryon_rt_gpu_copy",
                    &format!("ptr {to}, ptr {from}, i64 {bytes}"),
                    next,
                );
            }
            (Some(device), None) => ((to, device), from, "baryon_rt_gpu_write"),
            (None, Some(device)) => ((from, device), to, "baryon_rt_gpu_read"),
            (None, None) => return Err(self.types.unsupported(to_type)),
        };
        let (device, (element, rank)) = device;
        let size = self.element_size(element)?;
        let handle = self.emit(&format!("load ptr, ptr {device}"));
        self.device_fallible(
            symbol,
            &format!("ptr {handle}, ptr {host}, i64 {rank}, i64 {size}"),
            next,
        )
    }

    /// Gives the memory of the `DeviceArray` at `address` back to its device.
    pub(crate) fn free_device_array(&mut self, address: &str) {
        self.declare(
            "baryon_rt_gpu_free",
            "declare void @baryon_rt_gpu_free(ptr) nounwind",
        );
        let handle = self.emit(&format!("load ptr, ptr {address}"));
        self.line(&format!("call void @baryon_rt_gpu_free(ptr {handle})"));
    }

    /// The size of an array's `element` in bytes.
    fn element_size(&self, element: Type<'db>) -> Result<u64, Unsupported> {
        types::layout(self.types.db, element, self.types.declared)
            .map(types::Layout::size)
            .map_err(|_| self.types.unsupported(element))
    }

    /// Whether an array's element, `ty`, holds an `f64`, which not every device computes with.
    fn holds_f64(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.types.db) {
            TypeKind::Primitive(primitive) => *primitive == Primitive::Float(Float::F64),
            TypeKind::Fixed { element, .. } => self.holds_f64(*element),
            TypeKind::Tuple(items) => items.iter().any(|&item| self.holds_f64(item)),
            TypeKind::Struct(nominal) => match (self.types.declared)(nominal) {
                Declared::Struct(fields) => fields.iter().any(|&field| self.holds_f64(field)),
                Declared::Enum { .. } => false,
            },
            _ => false,
        }
    }
}
