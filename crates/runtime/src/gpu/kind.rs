//! The numbers that say which structure of Vulkan one is, `VkStructureType` in the specification.

#[cfg(doc)]
use super::structures as vk;

/// [`Application`](vk::Application).
pub(super) const APPLICATION: u32 = 0;
/// [`InstanceRequest`](vk::InstanceRequest).
pub(super) const INSTANCE: u32 = 1;
/// [`QueueRequest`](vk::QueueRequest).
pub(super) const QUEUE: u32 = 2;
/// [`DeviceRequest`](vk::DeviceRequest).
pub(super) const DEVICE: u32 = 3;
/// [`Submission`](vk::Submission).
pub(super) const SUBMISSION: u32 = 4;
/// [`MemoryRequest`](vk::MemoryRequest).
pub(super) const MEMORY: u32 = 5;
/// A fence's [`Plain`](vk::Plain).
pub(super) const FENCE: u32 = 8;
/// [`BufferRequest`](vk::BufferRequest).
pub(super) const BUFFER: u32 = 12;
/// [`ModuleRequest`](vk::ModuleRequest).
pub(super) const MODULE: u32 = 16;
/// [`Stage`](vk::Stage).
pub(super) const STAGE: u32 = 18;
/// [`PipelineRequest`](vk::PipelineRequest).
pub(super) const PIPELINE: u32 = 29;
/// [`LayoutRequest`](vk::LayoutRequest).
pub(super) const LAYOUT: u32 = 30;
/// A command pool's [`Plain`](vk::Plain).
pub(super) const COMMAND_POOL: u32 = 39;
/// [`CommandsRequest`](vk::CommandsRequest).
pub(super) const COMMANDS: u32 = 40;
/// The [`Plain`](vk::Plain) that starts recording commands.
pub(super) const BEGIN: u32 = 42;
/// [`Barrier`](vk::Barrier).
pub(super) const BARRIER: u32 = 46;
/// [`Features11`](vk::Features11).
pub(super) const FEATURES_11: u32 = 49;
/// [`Features12`](vk::Features12).
pub(super) const FEATURES_12: u32 = 51;
/// [`Properties12`](vk::Properties12).
pub(super) const PROPERTIES_12: u32 = 52;
/// [`Features`](vk::Features).
pub(super) const FEATURES: u32 = 1_000_059_000;
/// [`Properties`](vk::Properties).
pub(super) const PROPERTIES: u32 = 1_000_059_001;
/// [`MemoryFlags`](vk::MemoryFlags).
pub(super) const MEMORY_FLAGS: u32 = 1_000_060_000;
/// [`MemoryLimits`](vk::MemoryLimits).
pub(super) const MEMORY_LIMITS: u32 = 1_000_168_000;
/// [`AddressRequest`](vk::AddressRequest).
pub(super) const ADDRESS: u32 = 1_000_244_001;
