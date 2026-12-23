//! The values Vulkan's functions take and give, laid out as the Vulkan specification, version
//! 1.2, declares them. Each has only what this backend sets or reads; the tests check the sizes.
//!
//! A structure starts with a number that says which it is, `kind` here and `sType` in the
//! specification, and most hold a pointer to the next structure of a chain that extends them.

pub(super) use super::commands::{Barrier, CommandsRequest, Plain, Span, Submission};
pub(super) use super::kind;
use std::ffi::{c_char, c_void};

/// The version of Vulkan asked for, 1.2, as Vulkan packs it.
pub(super) const VERSION: u32 = 1 << 22 | 2 << 12;

/// `VkApplicationInfo`: the version of Vulkan a program uses.
#[repr(C)]
pub(super) struct Application {
    /// [`kind::APPLICATION`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// The program's name, which it does not give.
    pub(super) name: *const c_char,
    /// The program's version.
    pub(super) version: u32,
    /// The engine's name, which it does not give.
    pub(super) engine: *const c_char,
    /// The engine's version.
    pub(super) engine_version: u32,
    /// [`VERSION`].
    pub(super) vulkan: u32,
}

/// `VkInstanceCreateInfo`.
#[repr(C)]
pub(super) struct InstanceRequest {
    /// [`kind::INSTANCE`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// The program.
    pub(super) application: *const Application,
    /// How many layers are asked for.
    pub(super) layer_count: u32,
    /// Their names.
    pub(super) layers: *const c_void,
    /// How many extensions are asked for.
    pub(super) extension_count: u32,
    /// Their names.
    pub(super) extensions: *const c_void,
}

/// `VkQueueFamilyProperties`: a kind of queue a device has.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct QueueFamily {
    /// What its queues do; [`COMPUTE`](Self::COMPUTE) is one of them.
    pub(super) flags: u32,
    /// How many there are.
    pub(super) count: u32,
    /// How precise its clock is.
    pub(super) timestamp_bits: u32,
    /// The smallest part of an image it copies.
    pub(super) granularity: [u32; 3],
}

impl QueueFamily {
    /// The flag of a queue that runs kernels. Every such queue copies memory too.
    pub(super) const COMPUTE: u32 = 2;
}

/// `VkDeviceQueueCreateInfo`.
#[repr(C)]
pub(super) struct QueueRequest {
    /// [`kind::QUEUE`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// The kind of queue.
    pub(super) family: u32,
    /// How many.
    pub(super) count: u32,
    /// How urgent each is, from 0 to 1.
    pub(super) priorities: *const f32,
}

/// `VkDeviceCreateInfo`.
#[repr(C)]
pub(super) struct DeviceRequest {
    /// [`kind::DEVICE`].
    pub(super) kind: u32,
    /// The [`Features`] to turn on.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// How many kinds of queue.
    pub(super) queue_count: u32,
    /// The queues.
    pub(super) queues: *const QueueRequest,
    /// How many layers.
    pub(super) layer_count: u32,
    /// Their names.
    pub(super) layers: *const c_void,
    /// How many extensions.
    pub(super) extension_count: u32,
    /// Their names.
    pub(super) extensions: *const c_void,
    /// Features in the old form, which [`next`](Self::next) replaces.
    pub(super) features: *const c_void,
}

/// `VkPhysicalDeviceFeatures2`: what a device can do, each 1 or 0.
#[repr(C)]
pub(super) struct Features {
    /// [`kind::FEATURES`].
    pub(super) kind: u32,
    /// The [`Features11`].
    pub(super) next: *mut c_void,
    /// Features this backend does not use.
    pub(super) before: [u32; 39],
    /// `shaderFloat64`: computing in `f64`.
    pub(super) float64: u32,
    /// `shaderInt64`: computing in 64-bit integers.
    pub(super) int64: u32,
    /// `shaderInt16`: computing in 16-bit integers.
    pub(super) int16: u32,
    /// Features this backend does not use.
    pub(super) after: [u32; 13],
}

/// `VkPhysicalDeviceVulkan11Features`.
#[repr(C)]
pub(super) struct Features11 {
    /// [`kind::FEATURES_11`].
    pub(super) kind: u32,
    /// The [`Features12`].
    pub(super) next: *mut c_void,
    /// `storageBuffer16BitAccess`: reading and writing 16-bit numbers.
    pub(super) storage16: u32,
    /// Features this backend does not use.
    pub(super) after: [u32; 11],
}

/// `VkPhysicalDeviceVulkan12Features`.
#[repr(C)]
pub(super) struct Features12 {
    /// [`kind::FEATURES_12`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *mut c_void,
    /// Features this backend does not use.
    pub(super) before: [u32; 2],
    /// `storageBuffer8BitAccess`: reading and writing bytes.
    pub(super) storage8: u32,
    /// Features this backend does not use.
    pub(super) between: [u32; 5],
    /// `shaderInt8`: computing in 8-bit integers.
    pub(super) int8: u32,
    /// Features this backend does not use.
    pub(super) then: [u32; 29],
    /// `bufferDeviceAddress`: reaching memory by address.
    pub(super) addresses: u32,
    /// Features this backend does not use.
    pub(super) after: [u32; 8],
}

/// `VkPhysicalDeviceProperties2`: what a device is and its limits.
#[repr(C)]
pub(super) struct Properties {
    /// [`kind::PROPERTIES`].
    pub(super) kind: u32,
    /// The [`Properties12`].
    pub(super) next: *mut c_void,
    /// The newest version of Vulkan it supports.
    pub(super) vulkan: u32,
    /// The driver's version, the maker and the model.
    pub(super) numbers: [u32; 3],
    /// Whether it is a card, part of the processor, or software.
    pub(super) class: u32,
    /// Its name, ended by a zero byte.
    pub(super) name: [u8; 256],
    /// Something this backend does not use.
    pub(super) cache: [u8; 16],
    /// Limits this backend does not use.
    pub(super) before: [u32; 59],
    /// `maxComputeWorkGroupInvocations`: how many threads a group may have.
    pub(super) group_threads: u32,
    /// `maxComputeWorkGroupSize`: how many along each side.
    pub(super) group_size: [u32; 3],
    /// Limits this backend does not use.
    pub(super) after: [u32; 70],
}

/// `VkPhysicalDeviceVulkan12Properties`.
#[repr(C)]
pub(super) struct Properties12 {
    /// [`kind::PROPERTIES_12`].
    pub(super) kind: u32,
    /// The [`MemoryLimits`].
    pub(super) next: *mut c_void,
    /// The driver's name and more.
    pub(super) before: [u32; 133],
    /// `shaderSignedZeroInfNanPreserveFloat32` and `64`: whether a kernel can ask for floats
    /// whose zeros keep their sign and whose infinities and NaNs are kept.
    pub(super) preserves: [u32; 2],
    /// Something this backend does not use.
    pub(super) between: [u32; 7],
    /// `shaderRoundingModeRTEFloat32` and `64`: whether a kernel can ask for rounding to the
    /// nearest, ties to even.
    pub(super) rounds: [u32; 2],
    /// Something this backend does not use.
    pub(super) after: [u32; 36],
}

/// `VkPhysicalDeviceMaintenance3Properties`.
#[repr(C)]
pub(super) struct MemoryLimits {
    /// [`kind::MEMORY_LIMITS`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *mut c_void,
    /// Something this backend does not use.
    pub(super) descriptors: u32,
    /// `maxMemoryAllocationSize`: the largest piece of memory, in bytes.
    pub(super) largest: u64,
}

/// `VkPhysicalDeviceMemoryProperties`: the kinds of memory a device has.
#[repr(C)]
pub(super) struct MemoryKinds {
    /// How many kinds there are.
    pub(super) count: u32,
    /// Each kind's flags and the number of the memory it is part of.
    pub(super) kinds: [[u32; 2]; 32],
    /// The memories themselves.
    pub(super) heaps: [u64; 32],
}

/// The flags of a kind of memory.
pub(super) mod memory {
    /// Memory close to the device.
    pub(in crate::gpu) const DEVICE: u32 = 1;
    /// Memory the host can write, and that needs no call for the device to see it.
    pub(in crate::gpu) const HOST: u32 = 2 | 4;
    /// Memory the host reads fast.
    pub(in crate::gpu) const CACHED: u32 = 8;
}

/// `VkBufferCreateInfo`.
#[repr(C)]
pub(super) struct BufferRequest {
    /// [`kind::BUFFER`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// Its size in bytes.
    pub(super) size: u64,
    /// What it is for: [`USES`](Self::USES).
    pub(super) usage: u32,
    /// Whether several kinds of queue use it.
    pub(super) shared: u32,
    /// How many kinds do.
    pub(super) family_count: u32,
    /// Which.
    pub(super) families: *const c_void,
}

impl BufferRequest {
    /// Copying from it, copying to it, and reaching it from a kernel by address.
    pub(super) const USES: u32 = 1 | 2 | 0x20 | 0x2_0000;
}

/// `VkMemoryRequirements`.
#[repr(C)]
#[derive(Default)]
pub(super) struct MemoryNeeds {
    /// How many bytes.
    pub(super) size: u64,
    /// Aligned to how many.
    pub(super) alignment: u64,
    /// The kinds of memory it may be in, one bit each.
    pub(super) kinds: u32,
}

/// `VkMemoryAllocateFlagsInfo`.
#[repr(C)]
pub(super) struct MemoryFlags {
    /// [`kind::MEMORY_FLAGS`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// [`ADDRESSED`](Self::ADDRESSED).
    pub(super) flags: u32,
    /// Nothing.
    pub(super) devices: u32,
}

impl MemoryFlags {
    /// Memory a kernel reaches by address.
    pub(super) const ADDRESSED: u32 = 2;
}

/// `VkMemoryAllocateInfo`.
#[repr(C)]
pub(super) struct MemoryRequest {
    /// [`kind::MEMORY`].
    pub(super) kind: u32,
    /// The [`MemoryFlags`].
    pub(super) next: *const MemoryFlags,
    /// How many bytes.
    pub(super) size: u64,
    /// Of which kind.
    pub(super) memory: u32,
}

/// `VkBufferDeviceAddressInfo`.
#[repr(C)]
pub(super) struct AddressRequest {
    /// [`kind::ADDRESS`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// Which buffer.
    pub(super) buffer: u64,
}

/// `VkShaderModuleCreateInfo`.
#[repr(C)]
pub(super) struct ModuleRequest {
    /// [`kind::MODULE`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// The size of the SPIR-V module, in bytes.
    pub(super) size: usize,
    /// Its words.
    pub(super) words: *const u32,
}

/// `VkPushConstantRange`.
#[repr(C)]
pub(super) struct PushRange {
    /// [`COMPUTE_STAGE`].
    pub(super) stages: u32,
    /// Where they start.
    pub(super) offset: u32,
    /// How many bytes.
    pub(super) size: u32,
}

/// The stage of a pipeline that runs kernels, `VK_SHADER_STAGE_COMPUTE_BIT`.
pub(super) const COMPUTE_STAGE: u32 = 0x20;

/// `VkPipelineLayoutCreateInfo`.
#[repr(C)]
pub(super) struct LayoutRequest {
    /// [`kind::LAYOUT`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// How many sets of buffers are bound: none, since kernels use addresses.
    pub(super) set_count: u32,
    /// The sets.
    pub(super) sets: *const c_void,
    /// How many ranges of push constants.
    pub(super) range_count: u32,
    /// The ranges.
    pub(super) ranges: *const PushRange,
}

/// `VkPipelineShaderStageCreateInfo`.
#[repr(C)]
pub(super) struct Stage {
    /// [`kind::STAGE`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// [`COMPUTE_STAGE`].
    pub(super) runs: u32,
    /// The module.
    pub(super) module: u64,
    /// The entry point's name.
    pub(super) name: *const c_char,
    /// Nothing.
    pub(super) constants: *const c_void,
}

/// `VkComputePipelineCreateInfo`.
#[repr(C)]
pub(super) struct PipelineRequest {
    /// [`kind::PIPELINE`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// None.
    pub(super) flags: u32,
    /// The kernel.
    pub(super) stage: Stage,
    /// What it takes.
    pub(super) layout: u64,
    /// Nothing.
    pub(super) base: u64,
    /// Nothing.
    pub(super) index: i32,
}
