//! GPUs, through the Vulkan driver of the machine (decisions 0089 and 0093, roadmap 4.5.2).
//!
//! Nothing is linked: the first use of a GPU opens `libvulkan.so.1`, the loader every Vulkan
//! driver on Linux comes with, so a compiled program starts on a machine without one, and asking
//! for a device there is a [`Fault`]. No Vulkan type leaves this module. The rest of the runtime
//! sees a [`Device`], a [`Buffer`] of its memory, and a [`Kernel`] to run on it.
//!
//! The opened driver, and on each device the kernels already built, live until the program ends.
//! They are the second and last piece of shared state decision 0021 allows, after the thread
//! pool: opening a driver takes tens of milliseconds and building a kernel several, so neither
//! can be done per loop.
//!
//! The parts:
//!
//! - `library` finds the driver's functions, and `structures` holds the values they take, each
//!   with its number in `kind`;
//! - `open` lists the devices, chooses one and opens it;
//! - `work` runs commands on an open device;
//! - `buffers` allocates device memory and copies to and from it, and `stretches` takes the
//!   elements of an array or a view of one in order for that;
//! - `kernels` builds a kernel and runs it over a loop's iterations.

mod buffers;
mod commands;
mod kernels;
mod kind;
mod library;
mod open;
mod stretches;
mod structures;
#[cfg(test)]
mod tests;
mod work;

pub(crate) use buffers::{Buffer, Section};
pub(crate) use kernels::{Kernel, Outcome, run};
pub(crate) use open::{Device, device};
pub(crate) use stretches::{Elements, Stretches};

/// What kind of failure a `DeviceError` reports. The numbers are the positions of the members of
/// `gpu.DeviceErrorKind` in `crates/driver/library/gpu.byn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum FaultKind {
    /// The machine has no device, or none by the name asked for.
    NoDevice = 0,
    /// The device, or the host on its behalf, has no memory left.
    OutOfMemory = 1,
    /// The device cannot do what a kernel needs, such as compute in `f64`.
    NotSupported = 2,
    /// The device stopped working: it was reset or removed. Everything on it is gone.
    DeviceLost = 3,
}

/// Why something on a device failed: what a `DeviceError` holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Fault {
    /// Which kind of failure.
    pub(crate) kind: FaultKind,
    /// What happened, for a person.
    pub(crate) message: String,
}

impl Fault {
    /// A failure of kind `kind`.
    pub(crate) fn new(kind: FaultKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The fault of a loop that this one stopped after some of its iterations ran: a lost
    /// device, whose message still names what went wrong, so that nobody looks for a reset.
    fn partway(self) -> Self {
        if self.kind == FaultKind::DeviceLost {
            return self;
        }
        Self::new(
            FaultKind::DeviceLost,
            format!(
                "{}, partway through a loop; every array on it is gone",
                self.message
            ),
        )
    }
}
