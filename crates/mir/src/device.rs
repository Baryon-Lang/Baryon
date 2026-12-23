//! The operations on arrays in a GPU's memory (decision 0093), which a [`Call`] makes by
//! [`Builtin::Device`]. A loop that runs on a GPU is a [`ParallelFor`] with an error edge.
//!
//! [`Call`]: crate::TerminatorKind::Call
//! [`Builtin::Device`]: crate::Builtin::Device
//! [`ParallelFor`]: crate::TerminatorKind::ParallelFor

/// An operation of the `gpu` module, called by [`Builtin::Device`](crate::Builtin::Device).
///
/// Each can fail, so the call has an error edge whose local is a `Raises[None, DeviceError]`,
/// with `DeviceError` the class of the standard library's own source. What a program writes as
/// `gpu.to_device(a)` or `d.to_host()` is an allocation and a [`Copy`](Self::Copy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub enum DeviceMethod {
    /// `gpu.device(name)`: one argument, the device's name, a `str` passed `Borrow`, or `Owned`
    /// for a literal, or the constant `None` passed `Owned` for the best device of the machine.
    /// The destination is a new `Device`, the struct of the library's own source, which holds the
    /// name. The first call opens the machine's GPU driver.
    Open,
    /// `gpu.zeros(shape, device)`: the device, then the length of each dimension, an `i64`
    /// passed `Owned`. The device is given by name as [`Open`](Self::Open) takes it, or as a
    /// `DeviceArray` passed `Borrow`, for an array on the same device as that one. The
    /// destination is a new `DeviceArray` whose elements are all zero bytes. A negative length
    /// panics.
    Zeros,
    /// Copies every element of one array to another: the target passed `InOut` and the source
    /// passed `Borrow`, each an `Array` or a `DeviceArray` of one element type and rank, and at
    /// least one of them a `DeviceArray`. Lowering has checked that their shapes match, and the
    /// target's elements need not hold values yet. The destination has type `None`. It costs one
    /// pass over the elements at the speed of the bus between the host and the device, about
    /// 25 GB/s for a card on `PCIe` 4.0 x16.
    Copy,
}

impl DeviceMethod {
    /// The name the source calls it by, or what it does for a step no source names.
    ///
    /// ```
    /// assert_eq!(mir::DeviceMethod::Zeros.name(), "gpu.zeros");
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "gpu.device",
            Self::Zeros => "gpu.zeros",
            Self::Copy => "copy to or from a GPU",
        }
    }
}
