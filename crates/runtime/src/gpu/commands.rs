//! The values that record and submit commands, laid out as `structures` says. They are
//! used from there, as every other value of Vulkan's is.

use super::library::Handle;
use std::ffi::c_void;
use std::ptr::null;

/// The structures that hold only flags and at most one more thing: `VkCommandPoolCreateInfo`,
/// `VkCommandBufferBeginInfo` and `VkFenceCreateInfo`.
#[repr(C)]
pub(super) struct Plain {
    /// Which one it is.
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// What to do.
    pub(super) flags: u32,
    /// A command pool's kind of queue; nothing in the others.
    pub(super) family: u32,
    /// Nothing.
    pub(super) rest: *const c_void,
}

impl Plain {
    /// The structure `kind` with `flags`, and `family` for a command pool.
    pub(super) fn new(kind: u32, flags: u32, family: u32) -> Self {
        Self {
            kind,
            next: null(),
            flags,
            family,
            rest: null(),
        }
    }
}

/// `VkCommandBufferAllocateInfo`.
#[repr(C)]
pub(super) struct CommandsRequest {
    /// [`super::kind::COMMANDS`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// The command pool.
    pub(super) pool: u64,
    /// 0: commands a queue takes.
    pub(super) level: u32,
    /// How many.
    pub(super) count: u32,
}

/// `VkMemoryBarrier`: what one command writes, a later one sees.
#[repr(C)]
pub(super) struct Barrier {
    /// [`super::kind::BARRIER`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// [`WRITES`](Self::WRITES).
    pub(super) from: u32,
    /// [`READS_AND_WRITES`](Self::READS_AND_WRITES).
    pub(super) to: u32,
}

impl Barrier {
    /// Any write, by a kernel, a copy or the host.
    pub(super) const WRITES: u32 = 0x1_0000 | 0x4000;
    /// Any read or write.
    pub(super) const READS_AND_WRITES: u32 = 0x8000 | 0x1_0000 | 0x2000 | 0x4000;
    /// Every stage there is, `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT`, and the host.
    pub(super) const EVERYWHERE: u32 = 0x1_0000 | 0x4000;
}

/// `VkBufferCopy`.
#[repr(C)]
pub(super) struct Span {
    /// Where to read, in bytes.
    pub(super) from: u64,
    /// Where to write, in bytes.
    pub(super) to: u64,
    /// How many bytes.
    pub(super) size: u64,
}

/// `VkSubmitInfo`.
#[repr(C)]
pub(super) struct Submission {
    /// [`super::kind::SUBMISSION`].
    pub(super) kind: u32,
    /// Nothing.
    pub(super) next: *const c_void,
    /// How many signals to wait for.
    pub(super) wait_count: u32,
    /// The signals.
    pub(super) waits: *const c_void,
    /// The stages that wait.
    pub(super) stages: *const c_void,
    /// How many lists of commands.
    pub(super) count: u32,
    /// The lists.
    pub(super) commands: *const Handle,
    /// How many signals to give.
    pub(super) signal_count: u32,
    /// The signals.
    pub(super) signals: *const c_void,
}
