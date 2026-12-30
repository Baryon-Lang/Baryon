//! Tests of a driver that runs out of memory while a device is opened or a kernel is built, with
//! a driver of the test's own that counts what it made.

#![allow(unsafe_code, reason = "plays the part of a Vulkan driver")]

use super::*;
use crate::gpu::kernels::Kernel;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::ffi::{CStr, c_char, c_void};

/// Any pointer a call passes that the test's driver does not read.
type Ignored = *const c_void;

thread_local! {
    /// The objects made and not destroyed. The device is one of them.
    static LIVE: RefCell<BTreeSet<u64>> = const { RefCell::new(BTreeSet::new()) };
    /// How many more objects the driver makes before it says it has no memory left.
    static LEFT: Cell<u32> = const { Cell::new(0) };
    /// The number of the last object made.
    static LAST: Cell<u64> = const { Cell::new(0) };
}

/// Makes an object at `new`, or leaves an address there that means nothing and fails.
extern "C" fn create(_: Handle, _: Ignored, _: Ignored, new: *mut u64) -> Answer {
    let left = LEFT.get();
    let (value, answer) = if left == 0 {
        (0xdead, -2)
    } else {
        LEFT.set(left - 1);
        LAST.set(LAST.get() + 1);
        LIVE.with_borrow_mut(|live| live.insert(LAST.get()));
        (LAST.get(), 0)
    };
    // SAFETY: every caller passes the address of one object, 64 bits wide.
    unsafe { new.write(value) };
    answer
}

/// Makes a list of commands. It goes with its pool, so it is not counted.
extern "C" fn allocate_commands(_: Handle, _: Ignored, _: *mut Handle) -> Answer {
    let left = LEFT.get();
    LEFT.set(left.saturating_sub(1));
    if left == 0 { -1 } else { 0 }
}

/// Makes one pipeline, with no object where it fails, as Vulkan says.
extern "C" fn create_pipeline(
    device: Handle,
    _: u64,
    _: u32,
    request: Ignored,
    callbacks: Ignored,
    new: *mut u64,
) -> Answer {
    let answer = create(device, request, callbacks, new);
    if answer != 0 {
        // SAFETY: as in `create`.
        unsafe { new.write(0) };
    }
    answer
}

/// Destroys the object `old`, or nothing when it is 0.
extern "C" fn destroy(_: Handle, old: u64, _: Ignored) {
    let known = LIVE.with_borrow_mut(|live| live.remove(&old));
    assert!(known || old == 0, "destroyed {old}, which is not there");
}

/// Closes the device, which must be all that is left.
extern "C" fn destroy_device(_: Handle, _: Ignored) {
    LIVE.with_borrow_mut(|live| {
        assert_eq!(live.len(), 1, "the device is closed last");
        live.clear();
    });
}

/// Any function the test does not mean to call, or that has nothing to do.
extern "C" fn nothing() {}

/// The function `name` of an open device.
///
/// # Safety
///
/// `name` ends in a zero byte.
unsafe extern "C" fn device_function(_: Handle, name: *const c_char) -> *const c_void {
    // SAFETY: the caller guarantees it.
    function(unsafe { CStr::from_ptr(name) })
}

/// The driver's function `name`.
fn function(name: &CStr) -> *const c_void {
    match name.to_bytes() {
        b"vkGetDeviceProcAddr" => device_function as *const c_void,
        b"vkAllocateCommandBuffers" => allocate_commands as *const c_void,
        b"vkCreateComputePipelines" => create_pipeline as *const c_void,
        b"vkDestroyDevice" => destroy_device as *const c_void,
        name if name.starts_with(b"vkCreate") => create as *const c_void,
        name if name.starts_with(b"vkDestroy") => destroy as *const c_void,
        _ => nothing as *const c_void,
    }
}

/// Opens a device whose driver has memory for `objects` objects, and gives what came of it.
fn open(objects: u32) -> Result<Device, Fault> {
    LIVE.with_borrow_mut(BTreeSet::clear);
    LEFT.set(objects);
    // SAFETY: each function takes what its name's type says, or takes nothing and does nothing,
    // and every pointer and handle is as wide as the one declared.
    let calls = unsafe { InstanceCalls::find(function) }.unwrap();
    let candidate = Candidate {
        physical: Handle::NONE,
        name: "Test".to_owned(),
        rank: 0,
        able: Abilities {
            group_threads: 256,
            ..Abilities::default()
        },
        largest: 0,
        family: 0,
        opened: OnceLock::new(),
    };
    Device::open(&calls, &candidate)
}

/// How many objects are on the device, itself included.
fn live() -> usize {
    LIVE.with_borrow(BTreeSet::len)
}

/// A device that runs out of memory while it is opened is closed again, with everything made on
/// it destroyed first, whichever object is the one that fails.
#[test]
fn a_device_that_does_not_open_is_closed() {
    for objects in 0..5 {
        let fault = open(objects).err().map(|fault| fault.kind);
        assert_eq!(fault, Some(FaultKind::OutOfMemory), "after {objects}");
        assert_eq!(live(), 0, "after {objects}");
    }
    assert!(open(5).is_ok());
    assert_eq!(live(), 4, "the device, its pool, its signal and its layout");
}

/// A kernel whose second part does not build leaves neither its first part nor its module.
#[test]
fn a_kernel_that_does_not_build_leaves_nothing() {
    let kernel = Kernel {
        words: &[0; 5],
        group: 256,
        reductions: 1,
    };
    let device = open(5).unwrap();
    let mut work = device.work().unwrap();
    let opened = live();
    for objects in 0..3 {
        LEFT.set(objects);
        let fault = work.built(&device, &kernel).err().map(|fault| fault.kind);
        assert_eq!(fault, Some(FaultKind::OutOfMemory), "after {objects}");
        assert_eq!(live(), opened, "after {objects}");
    }
    LEFT.set(3);
    assert!(work.built(&device, &kernel).is_ok());
    assert_eq!(live(), opened + 2, "the two parts, without the module");
}
