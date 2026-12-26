//! Building a kernel on a device and running it over a loop's iterations.
//!
//! The compiler's `spirv_backend` crate writes a kernel and documents what it takes: three
//! numbers pushed with each dispatch, the address of the loop's arguments, the first iteration
//! and a stride; and a run of arguments that starts with the iteration count, the address of a
//! failure record and one address of results per reduction.
//!
//! # Long loops
//!
//! A driver stops a kernel that keeps a card busy for more than a few seconds, and then the
//! device is lost. So a loop runs as several dispatches, each a run of consecutive iterations
//! that takes a fraction of a second, with the next one sized by how long the last one took.
//! Every boundary is a multiple of [`BLOCK`] iterations, the block a reduction sums as one tree,
//! so no block is ever split and the result has the same bits however the loop was cut. Only one
//! iteration, or one block of a reduction, that takes seconds by itself is still stopped.

#![allow(unsafe_code, reason = "builds and runs kernels through Vulkan")]

use super::buffers::{Block, Buffer, reserve};
use super::open::{Abilities, Device};
use super::structures as vk;
use super::work::{Recorder, Work};
use super::{Fault, FaultKind};
use std::ffi::CStr;
use std::ptr::null;
use std::time::{Duration, Instant};

/// How many iterations a reduction sums as one block (decision 0093, point 6), and how many
/// blocks one group of a combining round joins.
const BLOCK: u64 = 256;

/// The size of a failure record: a flag, the position of the check, and three values.
const RECORD: usize = 32;

/// How many iterations the first dispatch of a loop runs.
const FIRST: u64 = 1 << 14;

/// The most groups every device runs in one dispatch, `maxComputeWorkGroupCount`'s least value
/// rounded down to a power of two.
const MOST_GROUPS: u64 = 1 << 15;

/// A dispatch shorter than this makes the next one four times as long.
const SHORT: Duration = Duration::from_millis(50);

/// A dispatch longer than this makes the next one half as long.
const LONG: Duration = Duration::from_millis(400);

/// A compiled loop, as the compiler wrote it into the program.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Kernel<'a> {
    /// The SPIR-V module, a constant of the program: its address names the kernel.
    pub(crate) words: &'a [u32],
    /// How many iterations a group of threads runs.
    pub(crate) group: u32,
    /// How many reductions the loop has.
    pub(crate) reductions: usize,
}

/// How a loop on a device ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Every iteration ran. Holds each reduction's result, the bits of a number of its type.
    Finished(Vec<u64>),
    /// A check failed in some iteration: a bug in the program.
    Failed {
        /// Which of the kernel's checks.
        check: u32,
        /// The numbers its message shows.
        values: [u64; 3],
    },
}

/// A kernel built on a device.
pub(super) struct Built {
    /// The pipeline that runs iterations.
    main: u64,
    /// The pipeline that joins the results of blocks, or 0 for a loop with no reduction.
    combine: u64,
}

/// What the module `words` needs that a device with `able` lacks, as the end of "cannot".
///
/// A module lists the capabilities and the float rules it uses in its first instructions.
pub(super) fn lacks(words: &[u32], able: &Abilities) -> Option<&'static str> {
    /// The instruction that names a capability.
    const CAPABILITY: u32 = 17;
    /// The instruction that sets a rule of an entry point.
    const EXECUTION_MODE: u32 = 16;
    /// The first instruction of a function: nothing after it matters here.
    const FUNCTION: u32 = 54;
    let mut rest = words.get(5..)?;
    while let Some(first) = rest.first() {
        let operand = |index: usize| rest.get(index).copied();
        let missing = match (first & 0xffff, operand(1), operand(2)) {
            (CAPABILITY, Some(10), _) if !able.float64 => Some("compute in `f64`"),
            (CAPABILITY, Some(22), _) if !able.int16 => Some("compute in 16-bit integers"),
            (CAPABILITY, Some(39), _) if !able.int8 => Some("compute in 8-bit integers"),
            (CAPABILITY, Some(4433), _) if !able.storage16 => {
                Some("store 16-bit numbers in an array")
            }
            (CAPABILITY, Some(4448), _) if !able.storage8 => Some("store bytes in an array"),
            (EXECUTION_MODE, _, Some(mode @ (4461 | 4462))) => {
                let wide = usize::from(operand(3) == Some(64));
                let (kept, what) = if mode == 4461 {
                    (able.preserves, "keep signed zeros, infinities and NaNs")
                } else {
                    (able.rounds, "round floats to the nearest")
                };
                (!kept[wide]).then_some(what)
            }
            (FUNCTION, ..) => return None,
            _ => None,
        };
        if missing.is_some() {
            return missing;
        }
        rest = rest.get((first >> 16).max(1) as usize..)?;
    }
    None
}

/// Runs iterations 0 to `count` of `kernel` on the device its arrays are on, and waits for them.
///
/// `block` is the loop's run of arguments, with its first words left for this function to fill
/// in; `buffers` are the arrays the loop uses.
///
/// Cost: some tens of microseconds to start, and 8 bytes of device memory for each 256 iterations
/// of each reduction, kept for the next loop. The kernel's first use on the device adds the time
/// the driver takes to build it: a few milliseconds for a short loop, and a few seconds for one
/// that calls `math.sin` with a driver that computes on the processor.
///
/// # Errors
///
/// - [`FaultKind::NotSupported`] when the arrays are on different devices, or the device cannot
///   do what the kernel needs; no iteration has run.
/// - [`FaultKind::OutOfMemory`] when there is no room to start; no iteration has run.
/// - [`FaultKind::DeviceLost`] when the device stopped working, before or during the loop, or
///   its driver could not run a later part of the loop, for want of memory of its own. The
///   device is not used again.
///
/// # Panics
///
/// Panics when `buffers` is empty or `block` too small: a bug in the compiler.
///
/// # Safety
///
/// `kernel` is what the compiler wrote for a loop that takes `block`, its words live as long as
/// the program, and every device address in `block` is one of `buffers`, which hold what the
/// loop reads and writes and which nothing else uses during the call.
pub(crate) unsafe fn run(
    kernel: &Kernel<'_>,
    block: &mut [u64],
    count: u64,
    buffers: &[&Buffer],
) -> Result<Outcome, Fault> {
    let device = together(buffers)?;
    let mut work = device.work()?;
    let (main, combine) = work.built(device, kernel)?;
    let blocks = count.div_ceil(BLOCK);
    let reductions = kernel.reductions as u64;
    let arguments = size_of_val(block);
    let size = (arguments + RECORD) as u64;
    let own = reserve(&mut work.arguments, device, size, false)?;
    let (target, address) = (own.buffer, own.address);
    let run = blocks
        .checked_mul(8)
        .and_then(|run| Some((run, run.checked_mul(reductions)?)));
    let Some((run, bytes)) = run else {
        return Err(Fault::new(
            FaultKind::OutOfMemory,
            format!("GPU `{}` has no room for the loop's sums", device.name()),
        ));
    };
    let results = reserve(&mut work.results, device, bytes, false)?;
    let (sums, first_sum) = (results.buffer, results.address);
    block[0] = count;
    block[1] = address + arguments as u64;
    for (place, index) in block[2..2 + kernel.reductions].iter_mut().zip(0..) {
        *place = first_sum + index * run;
    }
    let staging = work.staging(device)?;
    let shared = staging.buffer;
    let mut bytes: Vec<u8> = block.iter().flat_map(|word| word.to_ne_bytes()).collect();
    bytes.resize(arguments + RECORD, 0);
    staging.store(0, &bytes);

    let group = u64::from(kernel.group);
    let mut first = 0;
    let mut length = FIRST;
    while first < count {
        let taken = length.min(count - first);
        let groups = u32::try_from(taken.div_ceil(group)).unwrap_or(u32::MAX);
        let started = Instant::now();
        let write = |recorder: &Recorder<'_>| {
            if first == 0 {
                recorder.copy((shared, 0), (target, 0), size);
                recorder.barrier();
            }
            recorder.dispatch(main, [address, first, 0], groups);
            recorder.barrier();
            recorder.copy((target, arguments as u64), (shared, 0), RECORD as u64);
        };
        // SAFETY: the copies stay inside blocks the held work owns, and the caller vouches for
        // the kernel, its arguments and the arrays it reaches.
        let ended = unsafe { work.submit(device, write) };
        // Once some iterations ran, no array is as it was, which only a lost device may mean
        // (decision 0099, point 6).
        ended.map_err(|fault| {
            if first == 0 {
                fault
            } else {
                device.abandon(fault)
            }
        })?;
        if let Some(failed) = failure(work.staging(device)?) {
            return Ok(failed);
        }
        first += taken;
        length = next_length(length, started.elapsed(), group);
    }
    if reductions == 0 || count == 0 {
        return Ok(Outcome::Finished(Vec::new()));
    }
    let write = |recorder: &Recorder<'_>| {
        let mut stride = 1;
        while stride < blocks {
            let joined = BLOCK * stride;
            let mut start = 0;
            while start < blocks {
                let groups = (blocks - start).div_ceil(joined).min(MOST_GROUPS);
                let groups_now = u32::try_from(groups).unwrap_or(u32::MAX);
                recorder.dispatch(combine, [address, start, stride], groups_now);
                start = start.saturating_add(groups.saturating_mul(joined));
            }
            recorder.barrier();
            stride = joined;
        }
        for index in 0..reductions {
            recorder.copy((sums, index * run), (shared, RECORD as u64 + index * 8), 8);
        }
        recorder.copy((target, arguments as u64), (shared, 0), RECORD as u64);
    };
    // SAFETY: as above.
    unsafe { work.submit(device, write) }.map_err(|fault| device.abandon(fault))?;
    let staging = work.staging(device)?;
    if let Some(failed) = failure(staging) {
        return Ok(failed);
    }
    let sums = (0..kernel.reductions).map(|index| {
        let [sum] = staging.words(RECORD + index * 8);
        sum
    });
    Ok(Outcome::Finished(sums.collect()))
}

/// The device all of `buffers` are on.
fn together(buffers: &[&Buffer]) -> Result<&'static Device, Fault> {
    assert!(!buffers.is_empty(), "a GPU loop with no array");
    let device = buffers[0].device;
    let other = buffers
        .iter()
        .find(|buffer| !std::ptr::eq(buffer.device, device));
    match other {
        None => Ok(device),
        Some(other) => Err(Fault::new(
            FaultKind::NotSupported,
            format!(
                "one loop uses arrays on two GPUs, `{}` and `{}`",
                device.name(),
                other.device.name()
            ),
        )),
    }
}

/// The failed check in the record at the start of `staging`, if one failed.
fn failure(staging: &Block) -> Option<Outcome> {
    let [head, values @ ..] = staging.words::<4>(0);
    let [flag, check] = halves(head);
    (flag != 0).then_some(Outcome::Failed { check, values })
}

/// The first and the second 32-bit number in the 8 bytes of `word`.
fn halves(word: u64) -> [u32; 2] {
    let bytes = word.to_ne_bytes();
    let half = |start: usize| std::array::from_fn(|index| bytes[start + index]);
    [half(0), half(4)].map(u32::from_ne_bytes)
}

/// How many iterations to run next, after `length` of them took `time`, in groups of `group`.
pub(super) fn next_length(length: u64, time: Duration, group: u64) -> u64 {
    if time < SHORT {
        (length * 4).min(MOST_GROUPS * group)
    } else if time > LONG {
        (length / 2).max(BLOCK)
    } else {
        length
    }
}

impl Recorder<'_> {
    /// Runs `groups` groups of the kernel `pipeline` with `pushed`.
    fn dispatch(&self, pipeline: u64, pushed: [u64; 3], groups: u32) {
        /// `VK_PIPELINE_BIND_POINT_COMPUTE`.
        const COMPUTE: u32 = 1;
        // SAFETY: the list of commands is being recorded, and the pipeline lives as long as
        // the program.
        unsafe { (self.calls.use_pipeline)(self.commands, COMPUTE, pipeline) };
        let pointer = pushed.as_ptr().cast();
        let size = 24;
        // SAFETY: the layout has these 24 bytes, which are read during the call.
        unsafe {
            (self.calls.push)(
                self.commands,
                self.layout,
                vk::COMPUTE_STAGE,
                0,
                size,
                pointer,
            );
        }
        // SAFETY: whoever submits the commands vouches for what the kernel reaches.
        unsafe { (self.calls.dispatch)(self.commands, groups, 1, 1) };
    }
}

impl Work {
    /// The pipelines of `kernel` on `device`, built now if this is its first use there.
    pub(super) fn built(
        &mut self,
        device: &Device,
        kernel: &Kernel<'_>,
    ) -> Result<(u64, u64), Fault> {
        let key = kernel.words.as_ptr().addr();
        if let Some(built) = self.kernels.get(&key) {
            return Ok((built.main, built.combine));
        }
        if let Some(missing) = lacks(kernel.words, &device.able) {
            return Err(device.unsupported(missing));
        }
        if kernel.group > device.able.group_threads {
            return Err(device.unsupported("run groups of 256 threads, which a reduction needs"));
        }
        let request = vk::ModuleRequest {
            kind: vk::kind::MODULE,
            next: null(),
            flags: 0,
            size: size_of_val(kernel.words),
            words: kernel.words.as_ptr(),
        };
        let mut module = 0;
        // SAFETY: the words are a module the compiler wrote, and live through the call.
        let answer = unsafe {
            (device.calls.create_module)(device.handle, &raw const request, null(), &raw mut module)
        };
        device.check(answer, "build a kernel")?;
        let built = self.pipelines(device, module, kernel.reductions > 0);
        // SAFETY: a pipeline does not need its module once it is made.
        unsafe { (device.calls.destroy_module)(device.handle, module, null()) };
        let built = built?;
        let pipelines = (built.main, built.combine);
        self.kernels.insert(key, built);
        Ok(pipelines)
    }

    /// Compiles `module`'s entry points for `device`, `combine` too when the loop `reduces`.
    fn pipelines(&self, device: &Device, module: u64, reduces: bool) -> Result<Built, Fault> {
        let main = self.pipeline(device, module, c"main")?;
        if !reduces {
            return Ok(Built { main, combine: 0 });
        }
        let combine = self.pipeline(device, module, c"combine");
        if combine.is_err() {
            // SAFETY: the pipeline was just made, and no commands use it.
            unsafe { (device.calls.destroy_pipeline)(device.handle, main, null()) };
        }
        Ok(Built {
            main,
            combine: combine?,
        })
    }

    /// Compiles the entry point `name` of `module` for `device`.
    fn pipeline(&self, device: &Device, module: u64, name: &CStr) -> Result<u64, Fault> {
        let request = vk::PipelineRequest {
            kind: vk::kind::PIPELINE,
            next: null(),
            flags: 0,
            stage: vk::Stage {
                kind: vk::kind::STAGE,
                next: null(),
                flags: 0,
                runs: vk::COMPUTE_STAGE,
                module,
                name: name.as_ptr(),
                constants: null(),
            },
            layout: self.layout,
            base: 0,
            index: -1,
        };
        let mut pipeline = 0;
        // SAFETY: the request and its name live through the call, and the module has the entry
        // point.
        let answer = unsafe {
            (device.calls.create_pipelines)(
                device.handle,
                0,
                1,
                &raw const request,
                null(),
                &raw mut pipeline,
            )
        };
        device.check(answer, "build a kernel")?;
        Ok(pipeline)
    }
}
