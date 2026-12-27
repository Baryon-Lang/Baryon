//! Finding the driver: the loader library, opened when it is first needed, and the functions
//! asked of it by name.

#![allow(unsafe_code, reason = "opens the Vulkan loader and calls into it")]

use super::structures as vk;
use super::{Fault, FaultKind};
use crate::system_library::{SystemLibrary, functions};
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null;

/// The loader's file name, as the Vulkan loader for Linux installs it.
const LIBRARY: &CStr = c"libvulkan.so.1";

/// One of Vulkan's objects: an address the driver chose and only the driver uses.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Handle(usize);

impl Handle {
    /// No object.
    pub(super) const NONE: Self = Self(0);
}

/// What a function of Vulkan answers: 0 when it worked, below 0 when it failed.
pub(super) type Answer = i32;

/// Allocation callbacks, which this backend never passes: always null.
type Callbacks = *const c_void;

/// The fault of a driver without a function every Vulkan 1.2 driver has.
fn missing(symbol: &CStr) -> Fault {
    Fault::new(
        FaultKind::NoDevice,
        format!(
            "no GPU: the Vulkan driver has no `{}`; it is older than Vulkan 1.2",
            symbol.to_string_lossy()
        ),
    )
}

functions! {
    /// The function that needs no instance.
    Loader {
        /// Connects to the drivers.
        create_instance: c"vkCreateInstance" =>
            unsafe extern "C" fn(*const vk::InstanceRequest, Callbacks, *mut Handle) -> Answer,
    }
}

functions! {
    /// The functions that take an instance or a device not opened yet.
    InstanceCalls {
        /// Lists the devices.
        devices: c"vkEnumeratePhysicalDevices" =>
            unsafe extern "C" fn(Handle, *mut u32, *mut Handle) -> Answer,
        /// What a device is.
        properties: c"vkGetPhysicalDeviceProperties2" =>
            unsafe extern "C" fn(Handle, *mut vk::Properties),
        /// What a device can do.
        features: c"vkGetPhysicalDeviceFeatures2" =>
            unsafe extern "C" fn(Handle, *mut vk::Features),
        /// The kinds of memory a device has.
        memory: c"vkGetPhysicalDeviceMemoryProperties" =>
            unsafe extern "C" fn(Handle, *mut vk::MemoryKinds),
        /// The kinds of queue a device has.
        queues: c"vkGetPhysicalDeviceQueueFamilyProperties" =>
            unsafe extern "C" fn(Handle, *mut u32, *mut vk::QueueFamily),
        /// Opens a device.
        create_device: c"vkCreateDevice" =>
            unsafe extern "C" fn(
                Handle, *const vk::DeviceRequest, Callbacks, *mut Handle,
            ) -> Answer,
        /// Closes a device, on which nothing may be left.
        destroy_device: c"vkDestroyDevice" => unsafe extern "C" fn(Handle, Callbacks),
        /// Finds a function of an open device.
        device_function: c"vkGetDeviceProcAddr" =>
            unsafe extern "C" fn(Handle, *const c_char) -> *const c_void,
    }
}

functions! {
    /// The functions that take an open device, or something made on it.
    DeviceCalls {
        /// Gives a queue of the device.
        queue: c"vkGetDeviceQueue" => unsafe extern "C" fn(Handle, u32, u32, *mut Handle),
        /// Makes a buffer, with no memory yet.
        create_buffer: c"vkCreateBuffer" =>
            unsafe extern "C" fn(
                Handle, *const vk::BufferRequest, Callbacks, *mut u64,
            ) -> Answer,
        /// Forgets a buffer.
        destroy_buffer: c"vkDestroyBuffer" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// What memory a buffer needs.
        buffer_needs: c"vkGetBufferMemoryRequirements" =>
            unsafe extern "C" fn(Handle, u64, *mut vk::MemoryNeeds),
        /// Allocates memory.
        allocate: c"vkAllocateMemory" =>
            unsafe extern "C" fn(
                Handle, *const vk::MemoryRequest, Callbacks, *mut u64,
            ) -> Answer,
        /// Gives memory back.
        free: c"vkFreeMemory" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Puts a buffer in memory.
        bind: c"vkBindBufferMemory" => unsafe extern "C" fn(Handle, u64, u64, u64) -> Answer,
        /// Makes memory readable and writable by the host.
        map: c"vkMapMemory" =>
            unsafe extern "C" fn(Handle, u64, u64, u64, u32, *mut *mut c_void) -> Answer,
        /// Where a buffer is, for a kernel.
        address: c"vkGetBufferDeviceAddress" =>
            unsafe extern "C" fn(Handle, *const vk::AddressRequest) -> u64,
        /// Takes a SPIR-V module.
        create_module: c"vkCreateShaderModule" =>
            unsafe extern "C" fn(
                Handle, *const vk::ModuleRequest, Callbacks, *mut u64,
            ) -> Answer,
        /// Forgets a module, once its pipelines are built.
        destroy_module: c"vkDestroyShaderModule" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Says what kernels take.
        create_layout: c"vkCreatePipelineLayout" =>
            unsafe extern "C" fn(
                Handle, *const vk::LayoutRequest, Callbacks, *mut u64,
            ) -> Answer,
        /// Forgets what kernels take.
        destroy_layout: c"vkDestroyPipelineLayout" =>
            unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Compiles kernels for the device.
        create_pipelines: c"vkCreateComputePipelines" =>
            unsafe extern "C" fn(
                Handle, u64, u32, *const vk::PipelineRequest, Callbacks, *mut u64,
            ) -> Answer,
        /// Forgets a compiled kernel.
        destroy_pipeline: c"vkDestroyPipeline" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Makes a place for commands.
        create_pool: c"vkCreateCommandPool" =>
            unsafe extern "C" fn(Handle, *const vk::Plain, Callbacks, *mut u64) -> Answer,
        /// Forgets a place for commands and the lists in it.
        destroy_pool: c"vkDestroyCommandPool" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Makes a list of commands.
        allocate_commands: c"vkAllocateCommandBuffers" =>
            unsafe extern "C" fn(Handle, *const vk::CommandsRequest, *mut Handle) -> Answer,
        /// Makes a signal the host can wait for.
        create_fence: c"vkCreateFence" =>
            unsafe extern "C" fn(Handle, *const vk::Plain, Callbacks, *mut u64) -> Answer,
        /// Forgets a signal.
        destroy_fence: c"vkDestroyFence" => unsafe extern "C" fn(Handle, u64, Callbacks),
        /// Waits for signals.
        wait: c"vkWaitForFences" =>
            unsafe extern "C" fn(Handle, u32, *const u64, u32, u64) -> Answer,
        /// Takes signals back.
        reset: c"vkResetFences" => unsafe extern "C" fn(Handle, u32, *const u64) -> Answer,
        /// Starts writing a list of commands.
        begin: c"vkBeginCommandBuffer" =>
            unsafe extern "C" fn(Handle, *const vk::Plain) -> Answer,
        /// Ends writing it.
        end: c"vkEndCommandBuffer" => unsafe extern "C" fn(Handle) -> Answer,
        /// Sends lists of commands to a queue.
        submit: c"vkQueueSubmit" =>
            unsafe extern "C" fn(Handle, u32, *const vk::Submission, u64) -> Answer,
        /// Commands a copy between buffers.
        copy: c"vkCmdCopyBuffer" =>
            unsafe extern "C" fn(Handle, u64, u64, u32, *const vk::Span),
        /// Commands filling a buffer with one 32-bit word.
        fill: c"vkCmdFillBuffer" => unsafe extern "C" fn(Handle, u64, u64, u64, u32),
        /// Commands that later commands see what earlier ones wrote.
        barrier: c"vkCmdPipelineBarrier" =>
            unsafe extern "C" fn(
                Handle, u32, u32, u32, u32, *const vk::Barrier,
                u32, *const c_void, u32, *const c_void,
            ),
        /// Commands which kernel runs next.
        use_pipeline: c"vkCmdBindPipeline" => unsafe extern "C" fn(Handle, u32, u64),
        /// Commands what the kernel gets.
        push: c"vkCmdPushConstants" =>
            unsafe extern "C" fn(Handle, u64, u32, u32, u32, *const c_void),
        /// Commands running it.
        dispatch: c"vkCmdDispatch" => unsafe extern "C" fn(Handle, u32, u32, u32),
    }
}

/// The type of `vkGetInstanceProcAddr`, which finds every other function.
type FindFunction = unsafe extern "C" fn(Handle, *const c_char) -> *const c_void;

/// Opens the loader and connects to the machine's drivers.
///
/// # Errors
///
/// [`FaultKind::NoDevice`] when there is no loader, no driver, or only old ones.
pub(super) fn connect() -> Result<(Handle, InstanceCalls), Fault> {
    let none = |why: &str| Fault::new(FaultKind::NoDevice, format!("no GPU: {why}"));
    let library = SystemLibrary::open(LIBRARY).ok_or_else(|| {
        none("this machine has no Vulkan driver (`libvulkan.so.1` was not found)")
    })?;
    let find = library.function(c"vkGetInstanceProcAddr");
    if find.is_null() {
        return Err(missing(c"vkGetInstanceProcAddr"));
    }
    // SAFETY: the loader exports this function with this type.
    let find = unsafe { std::mem::transmute::<*const c_void, FindFunction>(find) };
    // SAFETY: a null instance is allowed for the functions that need none.
    let global = |name: &CStr| unsafe { find(Handle::NONE, name.as_ptr()) };
    // SAFETY: `vkGetInstanceProcAddr` gives null or the function named.
    let loader = unsafe { Loader::find(global) }.map_err(missing)?;
    let application = vk::Application {
        kind: vk::kind::APPLICATION,
        next: null(),
        name: null(),
        version: 0,
        engine: null(),
        engine_version: 0,
        vulkan: vk::VERSION,
    };
    let request = vk::InstanceRequest {
        kind: vk::kind::INSTANCE,
        next: null(),
        flags: 0,
        application: &raw const application,
        layer_count: 0,
        layers: null(),
        extension_count: 0,
        extensions: null(),
    };
    let mut instance = Handle::NONE;
    // SAFETY: the request and what it points to live through the call.
    let answer = unsafe { (loader.create_instance)(&raw const request, null(), &raw mut instance) };
    if answer != 0 {
        return Err(none(
            "this machine has the Vulkan loader but no driver that works",
        ));
    }
    // SAFETY: the instance was just made.
    let local = |name: &CStr| unsafe { find(instance, name.as_ptr()) };
    // SAFETY: `vkGetInstanceProcAddr` gives null or the function named.
    let calls = unsafe { InstanceCalls::find(local) }.map_err(missing)?;
    Ok((instance, calls))
}

/// The functions of the open device `device`.
///
/// # Safety
///
/// `device` was opened through `calls` and is still open.
pub(super) unsafe fn device_calls(
    calls: &InstanceCalls,
    device: Handle,
) -> Result<DeviceCalls, Fault> {
    // SAFETY: the caller guarantees the device is open.
    let find = |name: &CStr| unsafe { (calls.device_function)(device, name.as_ptr()) };
    // SAFETY: `vkGetDeviceProcAddr` gives null or the function named.
    unsafe { DeviceCalls::find(find) }.map_err(missing)
}
