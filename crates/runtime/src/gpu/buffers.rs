//! Memory on a device, and copies between it and the host.
//!
//! Every copy goes through one piece of memory that both the host and the device reach, a part
//! at a time, whatever the device: a card with its own memory and one that shares the host's run
//! the same code, so what CI tests is what every machine runs.

#![allow(
    unsafe_code,
    reason = "allocates and copies device memory through Vulkan"
)]

use super::open::Device;
use super::stretches::Part;
use super::structures as vk;
use super::work::{Recorder, Work};
use super::{Fault, FaultKind};
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::null;

/// How many bytes one step of a copy moves: large enough that starting a step costs little,
/// small enough to keep.
const STEP: usize = 16 << 20;

/// A piece of memory of a device, with no owner: whoever made it frees it.
#[derive(Debug)]
pub(super) struct Block {
    /// The buffer that covers it, for copies.
    pub(super) buffer: u64,
    /// The memory.
    memory: u64,
    /// Where it is, for a kernel.
    pub(super) address: u64,
    /// How many bytes it has: a multiple of 8.
    pub(super) size: u64,
    /// Where it is for the host, or 0 when the host cannot reach it. A number, since the memory
    /// belongs to the device and any thread that holds its [`Work`] may use it.
    host: usize,
}

impl Block {
    /// Allocates at least `size` bytes on `device`, in memory the host reaches too if `host`.
    ///
    /// # Errors
    ///
    /// [`FaultKind::OutOfMemory`] when the device has not got them.
    pub(super) fn new(device: &Device, size: u64, host: bool) -> Result<Self, Fault> {
        let full = || {
            Fault::new(
                FaultKind::OutOfMemory,
                format!("GPU `{}` has no room for {size} bytes", device.name()),
            )
        };
        // Copies and fills work in words, and an empty array has an address too.
        let rounded = size.max(8).checked_next_multiple_of(8).ok_or_else(full)?;
        if rounded > device.largest {
            return Err(full());
        }
        let request = vk::BufferRequest {
            kind: vk::kind::BUFFER,
            next: null(),
            flags: 0,
            size: rounded,
            usage: vk::BufferRequest::USES,
            shared: 0,
            family_count: 0,
            families: null(),
        };
        let mut block = Self {
            buffer: 0,
            memory: 0,
            address: 0,
            size: rounded,
            host: 0,
        };
        let calls = &device.calls;
        // SAFETY: the request lives through the call.
        let answer = unsafe {
            (calls.create_buffer)(
                device.handle,
                &raw const request,
                null(),
                &raw mut block.buffer,
            )
        };
        device.check(answer, "make an array").map_err(|_| full())?;
        match block.fill_in(device, host, full) {
            Ok(()) => Ok(block),
            Err(fault) => {
                // SAFETY: nothing uses the block: it was never given out.
                unsafe { block.free(device) };
                Err(fault)
            }
        }
    }

    /// Finds memory for the block's buffer, and its address; `full` gives the fault of there
    /// being none.
    fn fill_in(
        &mut self,
        device: &Device,
        host: bool,
        full: impl Fn() -> Fault,
    ) -> Result<(), Fault> {
        let calls = &device.calls;
        let mut needs = vk::MemoryNeeds::default();
        // SAFETY: the buffer was just made.
        unsafe { (calls.buffer_needs)(device.handle, self.buffer, &raw mut needs) };
        let flags = vk::MemoryFlags {
            kind: vk::kind::MEMORY_FLAGS,
            next: null(),
            flags: vk::MemoryFlags::ADDRESSED,
            devices: 0,
        };
        let request = vk::MemoryRequest {
            kind: vk::kind::MEMORY,
            next: &raw const flags,
            size: needs.size,
            memory: memory_kind(&device.memory, needs.kinds, host).ok_or_else(&full)?,
        };
        // SAFETY: the request and its flags live through the call.
        let answer = unsafe {
            (calls.allocate)(
                device.handle,
                &raw const request,
                null(),
                &raw mut self.memory,
            )
        };
        if answer != 0 {
            return Err(full());
        }
        // SAFETY: the memory was allocated for this buffer, which has none yet.
        let answer = unsafe { (calls.bind)(device.handle, self.buffer, self.memory, 0) };
        device.check(answer, "make an array")?;
        if host {
            let mut pointer: *mut c_void = std::ptr::null_mut();
            // SAFETY: the kind of memory chosen is one the host reaches, and it is not mapped.
            let answer = unsafe {
                (calls.map)(device.handle, self.memory, 0, u64::MAX, 0, &raw mut pointer)
            };
            device.check(answer, "share memory with the host")?;
            self.host = pointer.expose_provenance();
        }
        let request = vk::AddressRequest {
            kind: vk::kind::ADDRESS,
            next: null(),
            buffer: self.buffer,
        };
        // SAFETY: the buffer has its memory, made to be reached by address.
        self.address = unsafe { (calls.address)(device.handle, &raw const request) };
        Ok(())
    }

    /// Gives the memory back. Vulkan ignores the parts that were never made.
    ///
    /// # Safety
    ///
    /// Nothing uses the block, now or later, and no command that does is still running.
    unsafe fn free(&self, device: &Device) {
        let calls = &device.calls;
        // SAFETY: the caller guarantees nothing uses the buffer.
        unsafe { (calls.destroy_buffer)(device.handle, self.buffer, null()) };
        // SAFETY: the caller guarantees nothing uses the memory.
        unsafe { (calls.free)(device.handle, self.memory, null()) };
    }

    /// The bytes from `start` on as the host reaches them.
    ///
    /// # Panics
    ///
    /// Panics when the block is not one the host reaches, or `length` bytes do not fit: a bug
    /// in this module.
    fn host(&self, start: usize, length: usize) -> *mut u8 {
        let fits = start
            .checked_add(length)
            .is_some_and(|end| end as u64 <= self.size);
        assert!(
            self.host != 0 && fits,
            "bytes outside the memory shared with the GPU"
        );
        std::ptr::with_exposed_provenance_mut(self.host + start)
    }

    /// Copies `bytes` to the block, from byte `start` on.
    pub(super) fn store(&self, start: usize, bytes: &[u8]) {
        let to = self.host(start, bytes.len());
        // SAFETY: `host` checked that the bytes fit, and no command runs: only the thread that
        // holds the device's work reaches this memory.
        unsafe { to.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
    }

    /// Copies bytes from the block, from byte `start` on, to fill `bytes`.
    pub(super) fn load(&self, start: usize, bytes: &mut [MaybeUninit<u8>]) {
        let from = self.host(start, bytes.len());
        let to = bytes.as_mut_ptr().cast::<u8>();
        // SAFETY: as for `store`.
        unsafe { to.copy_from_nonoverlapping(from, bytes.len()) };
    }

    /// The `COUNT` 64-bit numbers from byte `start` on.
    pub(super) fn words<const COUNT: usize>(&self, start: usize) -> [u64; COUNT] {
        let mut bytes = [[MaybeUninit::uninit(); 8]; COUNT];
        self.load(start, bytes.as_flattened_mut());
        // SAFETY: `load` filled every byte.
        bytes.map(|word| u64::from_ne_bytes(word.map(|byte| unsafe { byte.assume_init() })))
    }
}

/// The best of the kinds of memory in `kinds`, a set of bits, whose flags are in `flags`: for
/// memory the `host` reaches, one it reads fast, and for the rest, one close to the device.
pub(super) fn memory_kind(flags: &[u32], kinds: u32, host: bool) -> Option<u32> {
    use vk::memory::{CACHED, DEVICE, HOST};
    let wanted: &[u32] = if host {
        &[HOST | CACHED, HOST]
    } else {
        &[DEVICE, 0]
    };
    wanted.iter().find_map(|wanted| {
        let found = flags
            .iter()
            .enumerate()
            .position(|(index, flags)| kinds >> index & 1 == 1 && flags & wanted == *wanted)?;
        u32::try_from(found).ok()
    })
}

/// Makes `place` hold a block of at least `size` bytes, keeping the one it has if that is large
/// enough.
pub(super) fn reserve<'a>(
    place: &'a mut Option<Block>,
    device: &Device,
    size: u64,
    host: bool,
) -> Result<&'a Block, Fault> {
    if place.as_ref().is_none_or(|block| block.size < size) {
        if let Some(old) = place.take() {
            // SAFETY: the block belongs to the device's work, which this thread holds, and
            // whoever ran commands on it waited for them.
            unsafe { old.free(device) };
        }
        *place = Some(Block::new(device, size, host)?);
    }
    place.as_ref().ok_or_else(|| device.lose())
}

impl Work {
    /// The memory every copy goes through.
    pub(super) fn staging(&mut self, device: &Device) -> Result<&Block, Fault> {
        reserve(&mut self.staging, device, STEP as u64, true)
    }
}

/// The memory of a device array: its elements, one after another. Dropping it gives the memory
/// back, on a device that stopped working too.
pub(crate) struct Buffer {
    /// The device it is on.
    pub(super) device: &'static Device,
    /// The memory.
    block: Block,
}

impl Buffer {
    /// Allocates `size` bytes on `device`. What they hold is not known.
    ///
    /// # Errors
    ///
    /// [`FaultKind::OutOfMemory`], or [`FaultKind::DeviceLost`].
    pub(crate) fn new(device: &'static Device, size: u64) -> Result<Self, Fault> {
        // Held so that a device that stopped working says so.
        let _work = device.work()?;
        let block = Block::new(device, size, false)?;
        Ok(Self { device, block })
    }

    /// Where the memory is, for a kernel.
    pub(crate) fn address(&self) -> u64 {
        self.block.address
    }

    /// The device it is on.
    pub(crate) fn device(&self) -> &'static Device {
        self.device
    }

    /// Sets every byte to 0.
    ///
    /// # Errors
    ///
    /// [`FaultKind::DeviceLost`], or [`FaultKind::OutOfMemory`] for the commands.
    pub(crate) fn clear(&self) -> Result<(), Fault> {
        let work = self.device.work()?;
        let write = |recorder: &Recorder<'_>| {
            // SAFETY: the list of commands is being recorded, and the buffer's size is a
            // multiple of 4.
            unsafe {
                (recorder.calls.fill)(recorder.commands, self.block.buffer, 0, self.block.size, 0);
            }
        };
        // SAFETY: the fill stays inside the buffer, which lives until this returns.
        unsafe { work.submit(self.device, write) }
    }

    /// Copies `size` bytes from the host to the start of the array, a part at a time: `fill`
    /// writes each part's bytes to the memory it is given.
    ///
    /// # Errors
    ///
    /// As for [`clear`](Self::clear).
    ///
    /// # Panics
    ///
    /// Panics when `size` is larger than the array: a bug in the compiler.
    pub(crate) fn write(&self, size: usize, fill: impl Fn(Part)) -> Result<(), Fault> {
        self.in_parts(size, |work, start, length| {
            let staging = work.staging(self.device)?;
            let memory = staging.host(0, length);
            fill(Part {
                start,
                length,
                memory,
            });
            let shared = staging.buffer;
            let write = |recorder: &Recorder<'_>| {
                let to = (self.block.buffer, start as u64);
                recorder.copy((shared, 0), to, length as u64);
            };
            // SAFETY: the part is inside both buffers, which live until this returns.
            unsafe { work.submit(self.device, write) }
        })
    }

    /// Copies the first `size` bytes of the array to the host, a part at a time: `take` reads
    /// each part's bytes from the memory it is given.
    ///
    /// # Errors
    ///
    /// As for [`clear`](Self::clear).
    ///
    /// # Panics
    ///
    /// Panics when `size` is larger than the array: a bug in the compiler.
    pub(crate) fn read(&self, size: usize, take: impl Fn(Part)) -> Result<(), Fault> {
        self.in_parts(size, |work, start, length| {
            let shared = work.staging(self.device)?.buffer;
            let write = |recorder: &Recorder<'_>| {
                let from = (self.block.buffer, start as u64);
                recorder.copy(from, (shared, 0), length as u64);
            };
            // SAFETY: the part is inside both buffers, which live until this returns.
            unsafe { work.submit(self.device, write) }?;
            let memory = work.staging(self.device)?.host(0, length);
            take(Part {
                start,
                length,
                memory,
            });
            Ok(())
        })
    }

    /// Calls `copy` with the start and the length of each part of the first `size` bytes, with
    /// the device's work held from the first to the last.
    fn in_parts(
        &self,
        size: usize,
        mut copy: impl FnMut(&mut Work, usize, usize) -> Result<(), Fault>,
    ) -> Result<(), Fault> {
        assert!(
            size as u64 <= self.block.size,
            "a copy larger than the GPU array"
        );
        let mut work = self.device.work()?;
        for start in (0..size).step_by(STEP) {
            copy(&mut work, start, STEP.min(size - start))?;
        }
        Ok(())
    }

    /// Copies the first `size` bytes of `from`, on the same device, to the start of the array.
    ///
    /// # Errors
    ///
    /// As for [`clear`](Self::clear), and [`FaultKind::NotSupported`] when `from` is on another
    /// device.
    ///
    /// # Panics
    ///
    /// Panics when either is smaller than `size` bytes: a bug in the compiler.
    pub(crate) fn copy_from(&self, from: &Self, size: u64) -> Result<(), Fault> {
        assert!(
            size <= self.block.size && size <= from.block.size,
            "a copy larger than the GPU array"
        );
        if !std::ptr::eq(self.device, from.device) {
            return Err(Fault::new(
                FaultKind::NotSupported,
                format!(
                    "a copy from GPU `{}` to GPU `{}` goes through the host: use `to_host()`",
                    from.device.name(),
                    self.device.name()
                ),
            ));
        }
        let work = self.device.work()?;
        if size == 0 {
            return Ok(());
        }
        let write = |recorder: &Recorder<'_>| {
            recorder.copy((from.block.buffer, 0), (self.block.buffer, 0), size);
        };
        // SAFETY: the bytes are inside both buffers, which live until this returns; two arrays
        // never share memory.
        unsafe { work.submit(self.device, write) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: every command that used the buffer was waited for, or its device stopped
        // working, after which Vulkan lets everything be freed.
        unsafe { self.block.free(self.device) };
    }
}
