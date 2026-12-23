//! The functions compiled code calls for GPUs (roadmap 4.5.2, decisions 0089 and 0093): choosing
//! a device, the memory of a `DeviceArray`, copies, and running a `prange` loop on a device.
//!
//! Each function that can fail follows the convention of the file functions (the `files`
//! module): its last parameter is the address of the caller's `Raises[None, DeviceError]`, and
//! it returns `true` with the error written there when it fails. No Vulkan type and no driver
//! object appears here: an array's memory is an address only this module reads.
//!
//! A program names a device by its name, a `str`, so nothing it holds points into the driver.
//!
//! # Example
//!
//! What `d = gpu.zeros(4)` then `d.to_host()` calls, on a machine that may have no GPU:
//!
//! ```
//! use runtime::{
//!     ArrayHeader, DeviceMemory, RaisedDeviceError, baryon_rt_gpu_allocate, baryon_rt_gpu_free,
//!     baryon_rt_gpu_read,
//! };
//! use std::mem::MaybeUninit;
//! use std::ptr::null;
//!
//! let mut error = MaybeUninit::<RaisedDeviceError>::uninit();
//! /// `d`, as compiled code lays it out.
//! #[repr(C)]
//! struct Header { memory: DeviceMemory, length: i64, stride: i64 }
//! let mut d = Header { memory: DeviceMemory::NONE, length: 4, stride: 1 };
//! let mut host = [1.0_f64; 4];
//! let array = ArrayHeader { data: host.as_mut_ptr().cast(), length: 4, stride: 1 };
//! // SAFETY: every pointer is to a variable above, the memory is freed once, and the text of a
//! // reported error is left to the end of the program.
//! unsafe {
//!     let error = error.as_mut_ptr();
//!     if !baryon_rt_gpu_allocate(null(), 0, 4, 8, true, &mut d.memory, error) {
//!         let (from, to) = ((&raw const d).cast(), (&raw const array).cast());
//!         assert!(!baryon_rt_gpu_read(from, to, 1, 8, error));
//!         assert_eq!(host, [0.0; 4]);
//!         baryon_rt_gpu_free(d.memory.handle);
//!     }
//! }
//! ```

use super::strings::text;
use super::text::{OwnedText, owned};
use crate::gpu::{
    self, Buffer, Device, Elements, Fault, FaultKind, Kernel, Outcome, Section, Stretches,
};

/// A `DeviceError` as compiled code lays it out: `class DeviceError(Exception)` in
/// `crates/driver/library/gpu.byn`, its fields in declaration order with C alignment.
#[repr(C)]
#[derive(Debug)]
pub struct DeviceError {
    /// `kind`, the position of a `gpu.DeviceErrorKind` member.
    pub kind: u8,
    /// `message`, an owned `str`.
    pub message: OwnedText,
}

/// The error value a call on a device writes: `Raises[None, DeviceError]`, a tag that says
/// which error type it holds, always 0, then the error.
#[repr(C)]
#[derive(Debug)]
pub struct RaisedDeviceError {
    /// Which of the error types it is: 0, `DeviceError`.
    pub tag: u8,
    /// The error.
    pub error: DeviceError,
}

/// The first two words of a `DeviceArray`: its memory.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DeviceMemory {
    /// The memory, for the functions of this module. Null for none, as a moved array has.
    pub handle: *mut DeviceBuffer,
    /// Where the first element is on the device, for a kernel.
    pub address: u64,
}

impl DeviceMemory {
    /// No memory.
    pub const NONE: Self = Self {
        handle: std::ptr::null_mut(),
        address: 0,
    };
}

/// The memory of a device array.
pub struct DeviceBuffer(Buffer);

/// A kernel as compiled code writes it, a constant of the program.
#[repr(C)]
#[derive(Debug)]
pub struct DeviceKernel {
    /// The words of the SPIR-V module.
    pub words: *const u32,
    /// How many there are.
    pub length: u64,
    /// How many iterations a group of threads runs.
    pub group: u32,
    /// How many reductions the loop has.
    pub reductions: u32,
}

/// A check that failed in a loop on a device.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FailedDeviceCheck {
    /// Which of the kernel's checks it was.
    pub check: u64,
    /// The numbers its message shows.
    pub values: [u64; 3],
}

/// Writes the value of `result` with `write`, or its fault to `error`, and returns whether it
/// failed.
///
/// # Safety
///
/// `error` points to a writable [`RaisedDeviceError`], and `write` may be called once.
#[allow(unsafe_code, reason = "writes an error compiled code owns")]
unsafe fn finish<T>(
    result: Result<T, Fault>,
    write: impl FnOnce(T),
    error: *mut RaisedDeviceError,
) -> bool {
    let fault = match result {
        Ok(value) => {
            write(value);
            return false;
        }
        Err(fault) => fault,
    };
    let value = RaisedDeviceError {
        tag: 0,
        error: DeviceError {
            kind: fault.kind as u8,
            message: owned(&fault.message),
        },
    };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { error.write(value) };
    true
}

/// The memory `handle` names.
///
/// # Safety
///
/// `handle` came from [`baryon_rt_gpu_allocate`] and has not been freed.
#[allow(unsafe_code, reason = "reads a handle compiled code owns")]
unsafe fn buffer<'a>(handle: *const DeviceBuffer) -> &'a Buffer {
    // SAFETY: the caller guarantees the memory is live.
    &unsafe { &*handle }.0
}

/// The device whose name is the `length` bytes at `name`, or the best one for a null `name`.
///
/// # Safety
///
/// `name` is null or points to `length` readable bytes of UTF-8.
#[allow(unsafe_code, reason = "reads text compiled code points to")]
unsafe fn device(name: *const u8, length: usize) -> Result<&'static Device, Fault> {
    if name.is_null() {
        return gpu::device(None);
    }
    // SAFETY: the caller guarantees `length` readable bytes of UTF-8 at `name`.
    gpu::device(Some(unsafe { text(name, length) }))
}

/// `gpu.device(name)`: finds the device whose name is the `length` bytes at `name`, or for a
/// null `name` the best one the machine has, and writes its name to `*out` as a new owned
/// `str`. The first call opens the driver, which takes tens of milliseconds.
///
/// # Safety
///
/// `name` is null or points to `length` readable bytes of UTF-8, `out` to a writable
/// [`OwnedText`] and `error` to a writable [`RaisedDeviceError`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_device(
    name: *const u8,
    length: usize,
    out: *mut OwnedText,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `name`, passed on.
    let result = unsafe { device(name, length) };
    // SAFETY: the caller guarantees `out` is writable.
    let write = |device: &Device| unsafe { out.write(owned(device.name())) };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, write, error) }
}

/// Allocates `count` elements of `element_size` zero bytes each on the device whose name is the
/// `length` bytes at `name`, or on the best one for a null `name`, and writes the memory to
/// `*out`. `float64` says that the elements hold `f64`s, which a device that cannot compute with
/// them refuses.
///
/// # Safety
///
/// As for [`baryon_rt_gpu_device`], with `out` pointing to a writable [`DeviceMemory`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_allocate(
    name: *const u8,
    length: usize,
    count: u64,
    element_size: u64,
    float64: bool,
    out: *mut DeviceMemory,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `name`, passed on.
    let device = unsafe { device(name, length) };
    let result = device.and_then(|device| allocate(device, count, element_size, float64));
    // SAFETY: the caller's promises about `out` and `error`, passed on.
    unsafe { give(result, out, error) }
}

/// Allocates as [`baryon_rt_gpu_allocate`] does, on the device the array `like` names is on.
///
/// # Safety
///
/// `like` came from [`baryon_rt_gpu_allocate`] and has not been freed, `out` points to a
/// writable [`DeviceMemory`] and `error` to a writable [`RaisedDeviceError`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_allocate_like(
    like: *const DeviceBuffer,
    count: u64,
    element_size: u64,
    out: *mut DeviceMemory,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `like`, passed on.
    let device = unsafe { buffer(like) }.device();
    let result = allocate(device, count, element_size, false);
    // SAFETY: the caller's promises about `out` and `error`, passed on.
    unsafe { give(result, out, error) }
}

/// Allocates `count` elements of `element_size` zero bytes on `device`, which must compute in
/// `f64` if `float64`.
fn allocate(
    device: &'static Device,
    count: u64,
    element_size: u64,
    float64: bool,
) -> Result<Buffer, Fault> {
    if float64 {
        device.require_float64()?;
    }
    let Some(size) = count.checked_mul(element_size) else {
        return Err(Fault::new(
            FaultKind::OutOfMemory,
            format!("GPU `{}` has no room for {count} elements", device.name()),
        ));
    };
    let buffer = Buffer::new(device, size)?;
    buffer.clear()?;
    Ok(buffer)
}

/// Writes the new memory in `result` to `*out`, or its fault to `error`, and returns whether it
/// failed.
///
/// # Safety
///
/// `out` points to a writable [`DeviceMemory`] and `error` to a writable [`RaisedDeviceError`].
#[allow(unsafe_code, reason = "writes results compiled code owns")]
unsafe fn give(
    result: Result<Buffer, Fault>,
    out: *mut DeviceMemory,
    error: *mut RaisedDeviceError,
) -> bool {
    let write = |buffer: Buffer| {
        let address = buffer.address();
        let handle = Box::into_raw(Box::new(DeviceBuffer(buffer)));
        // SAFETY: the caller guarantees `out` is writable.
        unsafe { out.write(DeviceMemory { handle, address }) };
    };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, write, error) }
}

/// Gives the memory `handle` names back to its device; does nothing for null.
///
/// # Safety
///
/// `handle` is null, or came from [`baryon_rt_gpu_allocate`], has not been freed, and nothing
/// uses it any more.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_free(handle: *mut DeviceBuffer) {
    if !handle.is_null() {
        // SAFETY: the caller guarantees this module made it and nothing else frees it.
        drop(unsafe { Box::from_raw(handle) });
    }
}

/// How the elements of an array of rank `rank` lie, whose lengths and then strides are at
/// `shape`.
///
/// # Safety
///
/// `shape` points to `rank` lengths and `rank` strides, all readable.
#[allow(
    unsafe_code,
    reason = "reads the header of an array compiled code owns"
)]
unsafe fn stretches(shape: *const i64, rank: usize, element_size: usize) -> Stretches {
    // SAFETY: the caller guarantees the lengths.
    let lengths = unsafe { std::slice::from_raw_parts(shape, rank) };
    // SAFETY: and the strides, which follow them.
    let strides = unsafe { std::slice::from_raw_parts(shape.wrapping_add(rank), rank) };
    Stretches::new(lengths, strides, element_size)
}

/// The elements of an array on the host.
///
/// # Safety
///
/// `array` points to the header of an `Array` of rank `rank`: a pointer, `rank` lengths and
/// `rank` strides, all readable.
#[allow(
    unsafe_code,
    reason = "reads the header of an array compiled code owns"
)]
unsafe fn elements(array: *const i64, rank: usize, element_size: usize) -> Elements {
    Elements {
        // SAFETY: the caller guarantees the header, whose first word is the pointer.
        data: unsafe { array.cast::<*mut u8>().read() },
        // SAFETY: the header's lengths and strides follow the pointer.
        stretches: unsafe { stretches(array.wrapping_add(1), rank, element_size) },
    }
}

/// The elements of an array on a device.
///
/// # Safety
///
/// `array` points to the header of a `DeviceArray` of rank `rank` or of a view of one: a
/// [`DeviceMemory`], then `rank` lengths and `rank` strides, all readable. The memory's handle
/// came from [`baryon_rt_gpu_allocate`] and has not been freed.
#[allow(
    unsafe_code,
    reason = "reads the header of an array compiled code owns"
)]
unsafe fn section<'a>(array: *const i64, rank: usize, element_size: usize) -> Section<'a> {
    // SAFETY: the caller guarantees the header, which starts with the memory.
    let memory = unsafe { array.cast::<DeviceMemory>().read() };
    // SAFETY: the caller guarantees the memory is live.
    let buffer = unsafe { buffer(memory.handle) };
    // SAFETY: the lengths and strides follow the memory's two words.
    let stretches = unsafe { stretches(array.wrapping_add(2), rank, element_size) };
    Section::new(buffer, memory.address, stretches)
}

/// Copies the elements of the array on the host whose header `from` points to, of rank `rank`,
/// to those of the device array whose header `to` points to, in row-major order. Either may be a
/// view. Moves about 25 GB/s to a card on `PCIe` 4.0 x16; an array on the host that skips
/// elements, such as `a[::2]`, costs a pass over them besides, and one on the device a list of
/// where each goes, 24 bytes for each.
///
/// # Panics
///
/// Panics when the device array has more elements, which compiled code checks first.
///
/// # Safety
///
/// `to` points to the header of a `DeviceArray` whose memory came from
/// [`baryon_rt_gpu_allocate`] and has not been freed, or of a view of one. `from` points to a
/// header whose every element is `element_size` readable bytes, and `error` to a writable
/// [`RaisedDeviceError`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_write(
    to: *const i64,
    from: *const i64,
    rank: usize,
    element_size: usize,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `to`, passed on.
    let to = unsafe { section(to, rank, element_size) };
    // SAFETY: the caller's promise about `from`, passed on.
    let from = unsafe { elements(from, rank, element_size) };
    let result = to.write(|part| {
        // SAFETY: the caller guarantees every element is readable.
        unsafe { from.gather(part) }
    });
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, |()| {}, error) }
}

/// Copies the elements of the device array whose header `from` points to, to those of the array
/// on the host whose header `to` points to, in row-major order: [`baryon_rt_gpu_write`] the
/// other way. The elements need not hold values yet.
///
/// # Panics
///
/// As for [`baryon_rt_gpu_write`].
///
/// # Safety
///
/// As for [`baryon_rt_gpu_write`], with every element of `to` writable and used by nothing else
/// during the call.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_read(
    from: *const i64,
    to: *const i64,
    rank: usize,
    element_size: usize,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `from`, passed on.
    let from = unsafe { section(from, rank, element_size) };
    // SAFETY: the caller's promise about `to`, passed on.
    let to = unsafe { elements(to, rank, element_size) };
    let result = from.read(|part| {
        // SAFETY: the caller guarantees every element is writable.
        unsafe { to.scatter(part) }
    });
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(result, |()| {}, error) }
}

/// Copies the elements of the device array whose header `from` points to, to those of the one
/// whose header `to` points to, both of rank `rank`, without passing through the host. Either
/// may be a view, and both must be on one device.
///
/// # Panics
///
/// As for [`baryon_rt_gpu_write`].
///
/// # Safety
///
/// `to` and `from` point to headers as `to` does for [`baryon_rt_gpu_write`], of two different
/// arrays with the same lengths, and `error` points to a writable [`RaisedDeviceError`].
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_copy(
    to: *const i64,
    from: *const i64,
    rank: usize,
    element_size: usize,
    error: *mut RaisedDeviceError,
) -> bool {
    // SAFETY: the caller's promise about `to`, passed on.
    let to = unsafe { section(to, rank, element_size) };
    // SAFETY: the caller's promise about `from`, passed on.
    let from = unsafe { section(from, rank, element_size) };
    // SAFETY: the caller guarantees `error` is writable.
    unsafe { finish(to.copy_from(&from), |()| {}, error) }
}

/// The loop ran every iteration.
const FINISHED: u8 = 0;
/// The loop could not start, or its device stopped working: the error is written.
const RAISED: u8 = 1;
/// A check failed in some iteration.
const FAILED: u8 = 2;

/// Runs iterations 0 to `count` of `kernel`, and waits for them.
///
/// `arguments` is the loop's run of arguments, `argument_words` 64-bit words laid out as the
/// `spirv_backend` crate's `Kernel` says; this function fills in the first ones, up to the
/// loop's own. `handles` are the `handle_count` arrays the loop uses.
///
/// Returns 0 when every iteration ran, with each reduction's result, as the bits of a number of
/// its type, at `results`; 1 when the device failed, with the error at `error`; and 2 when a
/// check failed, a bug in the program, with what failed at `failed`. With no iterations it
/// writes no result.
///
/// # Panics
///
/// Panics when `handle_count` is 0 or `argument_words` too few, which the compiler never passes.
///
/// # Safety
///
/// `kernel` points to a constant of the program with the words of a kernel the compiler wrote
/// for a loop with these arguments. Every device address in `arguments` belongs to one of
/// `handles`, each from [`baryon_rt_gpu_allocate`], not freed, and used by nothing else during
/// the call. `results` has room for one number per reduction, and `failed` and `error` are
/// writable.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_gpu_run(
    kernel: *const DeviceKernel,
    arguments: *mut u64,
    argument_words: usize,
    count: u64,
    handles: *const *const DeviceBuffer,
    handle_count: usize,
    results: *mut u64,
    failed: *mut FailedDeviceCheck,
    error: *mut RaisedDeviceError,
) -> u8 {
    // SAFETY: the caller guarantees the constant is readable.
    let constant = unsafe { &*kernel };
    let length = usize::try_from(constant.length).unwrap_or(usize::MAX);
    let kernel = Kernel {
        // SAFETY: the constant names `length` readable words.
        words: unsafe { std::slice::from_raw_parts(constant.words, length) },
        group: constant.group,
        reductions: constant.reductions as usize,
    };
    // SAFETY: the caller guarantees `argument_words` writable words nothing else uses.
    let arguments = unsafe { std::slice::from_raw_parts_mut(arguments, argument_words) };
    // SAFETY: the caller guarantees `handle_count` readable handles.
    let handles = unsafe { std::slice::from_raw_parts(handles, handle_count) };
    let buffers: Vec<_> = handles
        .iter()
        // SAFETY: the caller guarantees each handle is live.
        .map(|handle| unsafe { buffer(*handle) })
        .collect();
    // SAFETY: the caller's promise about the kernel, its arguments and arrays, passed on.
    let outcome = unsafe { gpu::run(&kernel, arguments, count, &buffers) };
    let mut code = FINISHED;
    let write = |outcome| match outcome {
        Outcome::Finished(sums) => {
            // SAFETY: the caller guarantees room for one number per reduction.
            unsafe { results.copy_from_nonoverlapping(sums.as_ptr(), sums.len()) };
        }
        Outcome::Failed { check, values } => {
            code = FAILED;
            let check = u64::from(check);
            // SAFETY: the caller guarantees `failed` is writable.
            unsafe { failed.write(FailedDeviceCheck { check, values }) };
        }
    };
    // SAFETY: the caller guarantees `error` is writable.
    if unsafe { finish(outcome, write, error) } {
        return RAISED;
    }
    code
}
