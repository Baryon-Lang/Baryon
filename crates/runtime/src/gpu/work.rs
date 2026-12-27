//! Running commands on an open device, and what that takes: a queue, a list of commands, a signal
//! that they finished, and the memory and kernels kept from one use to the next.

#![allow(unsafe_code, reason = "records and submits Vulkan commands")]

use super::Fault;
use super::buffers::Block;
use super::kernels::Built;
use super::library::{Answer, DeviceCalls, Handle};
use super::open::Device;
use super::structures as vk;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::ptr::null;

/// What a device needs to run commands, and what was built on it.
pub(super) struct Work {
    /// Where commands go.
    pub(super) queue: Handle,
    /// The one list of commands, written anew each time.
    pub(super) commands: Handle,
    /// The signal that they finished.
    pub(super) fence: u64,
    /// Memory both the host and the device reach, which every copy goes through.
    pub(super) staging: Option<Block>,
    /// Device memory for a loop's arguments and what it reports.
    pub(super) arguments: Option<Block>,
    /// Device memory for the results of a loop's blocks of iterations.
    pub(super) results: Option<Block>,
    /// The layout every kernel shares: three numbers, and no bound buffers.
    pub(super) layout: u64,
    /// The kernels built so far, by the address of their constant words.
    pub(super) kernels: BTreeMap<usize, Built>,
}

impl Work {
    /// Makes what the device `handle` needs to run commands on its queue of kind `family`.
    ///
    /// # Errors
    ///
    /// What the driver answered, when it could not. Nothing made here is left on the device then.
    pub(super) fn new(calls: &DeviceCalls, handle: Handle, family: u32) -> Result<Self, Answer> {
        let mut work = Self {
            queue: Handle::NONE,
            commands: Handle::NONE,
            fence: 0,
            staging: None,
            arguments: None,
            results: None,
            layout: 0,
            kernels: BTreeMap::new(),
        };
        let mut pool = 0;
        let made = work.make(calls, handle, family, &mut pool);
        if made.is_err() {
            // SAFETY: the layout is 0, which Vulkan ignores, or was just made and never used.
            unsafe { (calls.destroy_layout)(handle, work.layout, null()) };
            // SAFETY: the same holds for the fence.
            unsafe { (calls.destroy_fence)(handle, work.fence, null()) };
            // SAFETY: the same holds for the pool, which takes its list of commands with it.
            unsafe { (calls.destroy_pool)(handle, pool, null()) };
        }
        made.map(|()| work)
    }

    /// Makes the objects of [`new`](Self::new) one after another, each kept in `self` or `pool`,
    /// up to the first the driver refuses.
    fn make(
        &mut self,
        calls: &DeviceCalls,
        handle: Handle,
        family: u32,
        pool: &mut u64,
    ) -> Result<(), Answer> {
        // SAFETY: the device was opened with one queue of this kind.
        unsafe { (calls.queue)(handle, family, 0, &raw mut self.queue) };
        // The flag lets the list of commands be written anew.
        let request = vk::Plain::new(vk::kind::COMMAND_POOL, 2, family);
        // SAFETY: the request lives through the call.
        let create = |new| unsafe { (calls.create_pool)(handle, &raw const request, null(), new) };
        *pool = created(0, create)?;
        let request = vk::CommandsRequest {
            kind: vk::kind::COMMANDS,
            next: null(),
            pool: *pool,
            level: 0,
            count: 1,
        };
        // SAFETY: the pool was just made, and there is room for the one list asked for.
        let create = |new| unsafe { (calls.allocate_commands)(handle, &raw const request, new) };
        self.commands = created(Handle::NONE, create)?;
        let request = vk::Plain::new(vk::kind::FENCE, 0, 0);
        // SAFETY: the request lives through the call.
        let create = |new| unsafe { (calls.create_fence)(handle, &raw const request, null(), new) };
        self.fence = created(0, create)?;
        let range = vk::PushRange {
            stages: vk::COMPUTE_STAGE,
            offset: 0,
            size: 24,
        };
        let request = vk::LayoutRequest {
            kind: vk::kind::LAYOUT,
            next: null(),
            flags: 0,
            set_count: 0,
            sets: null(),
            range_count: 1,
            ranges: &raw const range,
        };
        // SAFETY: the request and its range live through the call.
        let create =
            |new| unsafe { (calls.create_layout)(handle, &raw const request, null(), new) };
        self.layout = created(0, create)?;
        Ok(())
    }

    /// Runs the commands `write` records on `device`, and waits until they finish.
    ///
    /// Everything earlier commands or the host wrote is visible to the first command, and
    /// everything these write is visible to the host afterwards.
    ///
    /// # Errors
    ///
    /// The fault of a device that stopped working or has no memory for the commands.
    ///
    /// # Safety
    ///
    /// `write` records only commands Vulkan allows, on memory that lives until they finish.
    pub(super) unsafe fn submit(
        &self,
        device: &Device,
        write: impl FnOnce(&Recorder),
    ) -> Result<(), Fault> {
        let calls = &device.calls;
        let recorder = Recorder {
            calls,
            commands: self.commands,
            layout: self.layout,
        };
        // The flag says the commands run once.
        let begin = vk::Plain::new(vk::kind::BEGIN, 1, 0);
        // SAFETY: no commands are running: this thread holds the device's work, and whoever held
        // it last waited for theirs.
        let answer = unsafe { (calls.begin)(self.commands, &raw const begin) };
        device.check(answer, "record commands")?;
        recorder.barrier();
        write(&recorder);
        recorder.barrier();
        // SAFETY: the list of commands was begun above.
        let answer = unsafe { (calls.end)(self.commands) };
        device.check(answer, "record commands")?;
        let submission = vk::Submission {
            kind: vk::kind::SUBMISSION,
            next: null(),
            wait_count: 0,
            waits: null(),
            stages: null(),
            count: 1,
            commands: &raw const self.commands,
            signal_count: 0,
            signals: null(),
        };
        // SAFETY: the list is complete, and the caller vouches for what is in it.
        let answer = unsafe { (calls.submit)(self.queue, 1, &raw const submission, self.fence) };
        device.check(answer, "run commands")?;
        // SAFETY: the commands were submitted with the fence.
        let answer = unsafe { (calls.wait)(device.handle, 1, &raw const self.fence, 1, u64::MAX) };
        if answer != 0 {
            // The commands may still run, so nothing can be done with the device any more.
            return Err(device.lose());
        }
        // SAFETY: the fence was given, and nothing waits for it.
        let answer = unsafe { (calls.reset)(device.handle, 1, &raw const self.fence) };
        // The commands ran, so a failure here must not read as if nothing had.
        (answer == 0).then_some(()).ok_or_else(|| device.lose())
    }
}

/// What `create` writes to the address it is given, which holds `none` before.
///
/// A driver that fails may leave anything there, so nothing is read then.
///
/// # Errors
///
/// What the driver answered, when it could not.
fn created<T>(none: T, create: impl FnOnce(*mut T) -> Answer) -> Result<T, Answer> {
    let mut new = none;
    match create(&raw mut new) {
        0 => Ok(new),
        answer => Err(answer),
    }
}

/// Writes commands into the device's list of commands.
pub(super) struct Recorder<'a> {
    /// The device's functions.
    pub(super) calls: &'a DeviceCalls,
    /// The list.
    pub(super) commands: Handle,
    /// The layout every kernel shares.
    pub(super) layout: u64,
}

impl Recorder<'_> {
    /// Lets later commands, and the host once they finish, see what earlier ones wrote.
    pub(super) fn barrier(&self) {
        let barrier = vk::Barrier {
            kind: vk::kind::BARRIER,
            next: null(),
            from: vk::Barrier::WRITES,
            to: vk::Barrier::READS_AND_WRITES,
        };
        let everywhere = vk::Barrier::EVERYWHERE;
        let none: *const c_void = null();
        // SAFETY: the list of commands is being recorded, and the barrier lives through the
        // call.
        unsafe {
            (self.calls.barrier)(
                self.commands,
                everywhere,
                everywhere,
                0,
                1,
                &raw const barrier,
                0,
                none,
                0,
                none,
            );
        }
    }

    /// Copies `size` bytes from one buffer to another, each given with the byte to start at.
    pub(super) fn copy(&self, from: (u64, u64), to: (u64, u64), size: u64) {
        let span = vk::Span {
            from: from.1,
            to: to.1,
            size,
        };
        self.copy_spans(from.0, to.0, &[span]);
    }

    /// Copies `spans` of bytes from the buffer `from` to the buffer `to`. There is at least one
    /// span, and none is empty.
    pub(super) fn copy_spans(&self, from: u64, to: u64, spans: &[vk::Span]) {
        let count = u32::try_from(spans.len()).unwrap_or(u32::MAX);
        // SAFETY: the list of commands is being recorded, and whoever submits it vouches that
        // both buffers hold the bytes and live until it finishes.
        unsafe {
            (self.calls.copy)(self.commands, from, to, count, spans.as_ptr());
        }
    }
}
