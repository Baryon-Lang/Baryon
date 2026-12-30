//! The devices of the machine: which there are, which one a program gets, and opening it.

#![allow(unsafe_code, reason = "asks the Vulkan driver about its devices")]

use super::library::{Answer, DeviceCalls, Handle, InstanceCalls, connect, device_calls};
use super::structures as vk;
use super::work::Work;
use super::{Fault, FaultKind};
use std::collections::BTreeMap;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// The opened driver, or why there is none. One of the two pieces of shared state decision 0021
/// allows this crate.
static DRIVER: OnceLock<Result<Driver, Fault>> = OnceLock::new();

/// The connection to the machine's drivers, and the devices they have.
struct Driver {
    /// The functions of the connection.
    calls: InstanceCalls,
    /// The devices Baryon can use, the best first.
    devices: Vec<Candidate>,
    /// What the environment variable [`SETTING`] held when the driver was opened, unless empty.
    setting: Option<String>,
}

/// A device of the machine, opened when a program first asks for it.
struct Candidate {
    /// The driver's object for it.
    physical: Handle,
    /// Its name, such as `NVIDIA GeForce RTX 4090`.
    name: String,
    /// How it ranks as the automatic choice: lower is better, and [`SOFTWARE`] is never chosen.
    rank: u32,
    /// What it can do.
    able: Abilities,
    /// The largest piece of memory it gives, in bytes.
    largest: u64,
    /// The kind of its queue that runs kernels.
    family: u32,
    /// The device once opened, or why it could not be.
    opened: OnceLock<Result<Device, Fault>>,
}

/// What a device can do that not every device can.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one feature the Vulkan specification makes optional"
)]
pub(super) struct Abilities {
    /// Compute in `f64`.
    pub(super) float64: bool,
    /// Compute in 16-bit integers.
    pub(super) int16: bool,
    /// Compute in 8-bit integers.
    pub(super) int8: bool,
    /// Read and write 16-bit numbers in memory.
    pub(super) storage16: bool,
    /// Read and write bytes in memory.
    pub(super) storage8: bool,
    /// Keep signed zeros, infinities and NaNs in `f32`, then in `f64`.
    pub(super) preserves: [bool; 2],
    /// Round to nearest, ties to even, in `f32`, then in `f64`.
    pub(super) rounds: [bool; 2],
    /// How many threads a group may have.
    pub(super) group_threads: u32,
}

/// An open device.
pub(crate) struct Device {
    /// The driver's object for it.
    pub(super) handle: Handle,
    /// Its functions.
    pub(super) calls: DeviceCalls,
    /// Its name.
    name: String,
    /// What it can do.
    pub(super) able: Abilities,
    /// The largest piece of memory it gives, in bytes.
    pub(super) largest: u64,
    /// The flags of each kind of memory it has.
    pub(super) memory: Vec<u32>,
    /// Whether it stopped working. It never works again after that.
    lost: AtomicBool,
    /// What runs commands on it, used by one thread at a time.
    work: Mutex<Work>,
}

/// The environment variable that names the device of a program that names none.
const SETTING: &str = "BARYON_GPU";

/// The device named `name`; without a name, the one the environment variable `BARYON_GPU` names,
/// or else the best GPU of the machine.
///
/// A graphics card comes before a GPU that is part of the processor, then one a virtual machine
/// lends. Two equal devices keep the driver's order. A driver that computes on the processor is
/// used only when it is named, since it is slower than the same loop without a GPU (decision
/// 0099, point 7).
///
/// # Errors
///
/// [`FaultKind::NoDevice`] when there is no such device, naming those there are.
pub(crate) fn device(name: Option<&str>) -> Result<&'static Device, Fault> {
    let driver = DRIVER.get_or_init(Driver::open).as_ref();
    let driver = driver.map_err(Clone::clone)?;
    let present: Vec<_> = driver.devices.iter().map(Candidate::seen).collect();
    let index = pick(&present, name, driver.setting.as_deref())
        .map_err(|message| Fault::new(FaultKind::NoDevice, message))?;
    let candidate = &driver.devices[index];
    let opened = candidate
        .opened
        .get_or_init(|| Device::open(&driver.calls, candidate));
    opened.as_ref().map_err(Clone::clone)
}

/// A device's name, and whether it is a driver that computes on the processor.
pub(super) type Seen<'a> = (&'a str, bool);

/// The position in `present`, the machine's devices with the best first, of the one a program
/// gets that asks for `name`, where the environment variable [`SETTING`] is `setting`; or a
/// message that says why it gets none.
pub(super) fn pick(
    present: &[Seen<'_>],
    name: Option<&str>,
    setting: Option<&str>,
) -> Result<usize, String> {
    if let Some(wanted) = name.or(setting) {
        if let Some(index) = present.iter().position(|(found, _)| *found == wanted) {
            return Ok(index);
        }
        let asker = match name {
            Some(_) => String::new(),
            None => format!(", which the environment variable {SETTING} asks for"),
        };
        let names: Vec<_> = present
            .iter()
            .map(|(found, _)| format!("`{found}`"))
            .collect();
        let there = match names.join(", ") {
            none if none.is_empty() => "no device Baryon can use".to_owned(),
            names => names,
        };
        return Err(format!(
            "no GPU is named `{wanted}`{asker}; this machine has {there}"
        ));
    }
    match present.first() {
        Some((_, false)) => Ok(0),
        Some((software, true)) => Err(format!(
            "this machine has no GPU; to compute on the processor with the driver `{software}`, \
             which is slow, give that name to `gpu.device` or set the environment variable \
             {SETTING} to it"
        )),
        None => Err(
            "no GPU: no device of this machine supports Vulkan 1.2 with memory addresses and \
             64-bit integers"
                .to_owned(),
        ),
    }
}

impl Driver {
    /// Connects to the drivers and lists the devices Baryon can use.
    fn open() -> Result<Self, Fault> {
        let (instance, calls) = connect()?;
        let mut count = 0;
        // SAFETY: a null list asks only for the count.
        let answer = unsafe { (calls.devices)(instance, &raw mut count, null_mut()) };
        let mut handles = vec![Handle::NONE; count as usize];
        if answer >= 0 && count > 0 {
            // SAFETY: the list has room for `count` devices.
            let answer = unsafe { (calls.devices)(instance, &raw mut count, handles.as_mut_ptr()) };
            handles.truncate(if answer < 0 { 0 } else { count as usize });
        }
        let mut devices: Vec<_> = handles
            .into_iter()
            .filter_map(|physical| Candidate::describe(&calls, physical))
            .collect();
        devices.sort_by_key(|device| device.rank);
        number_equal_names(&mut devices);
        let setting = std::env::var_os(SETTING)
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty());
        Ok(Self {
            calls,
            devices,
            setting,
        })
    }
}

/// A `T` of zeros, for the driver to fill in.
///
/// # Safety
///
/// Zeros are a valid `T`, as they are for a structure of numbers and pointers.
unsafe fn zeros<T>() -> T {
    // SAFETY: the caller guarantees zeros are a valid value.
    unsafe { std::mem::zeroed() }
}

impl Candidate {
    /// Its name, and whether it computes on the processor.
    fn seen(&self) -> Seen<'_> {
        (&self.name, self.rank == SOFTWARE)
    }

    /// Describes the device `physical`, or gives `None` when Baryon cannot use it.
    fn describe(calls: &InstanceCalls, physical: Handle) -> Option<Self> {
        // SAFETY: the structure holds only numbers and a pointer.
        let mut limits: vk::MemoryLimits = unsafe { zeros() };
        limits.kind = vk::kind::MEMORY_LIMITS;
        // SAFETY: as above.
        let mut newer: vk::Properties12 = unsafe { zeros() };
        newer.kind = vk::kind::PROPERTIES_12;
        newer.next = (&raw mut limits).cast();
        // SAFETY: as above.
        let mut properties: vk::Properties = unsafe { zeros() };
        properties.kind = vk::kind::PROPERTIES;
        properties.next = (&raw mut newer).cast();
        // SAFETY: the driver listed the device, and the chain lives through the call.
        unsafe { (calls.properties)(physical, &raw mut properties) };
        if properties.vulkan < vk::VERSION {
            return None;
        }
        // SAFETY: the structure holds only numbers and a pointer.
        let mut twelve: vk::Features12 = unsafe { zeros() };
        twelve.kind = vk::kind::FEATURES_12;
        // SAFETY: as above.
        let mut eleven: vk::Features11 = unsafe { zeros() };
        eleven.kind = vk::kind::FEATURES_11;
        eleven.next = (&raw mut twelve).cast();
        // SAFETY: as above.
        let mut features: vk::Features = unsafe { zeros() };
        features.kind = vk::kind::FEATURES;
        features.next = (&raw mut eleven).cast();
        // SAFETY: the driver listed the device, and the chain lives through the call.
        unsafe { (calls.features)(physical, &raw mut features) };
        if features.int64 == 0 || twelve.addresses == 0 {
            return None;
        }
        let family = compute_family(calls, physical)?;
        let length = properties.name.iter().position(|byte| *byte == 0);
        let name = &properties.name[..length.unwrap_or(properties.name.len())];
        let threads = properties.group_threads.min(properties.group_size[0]);
        Some(Self {
            physical,
            name: String::from_utf8_lossy(name).into_owned(),
            rank: rank(properties.class),
            able: Abilities {
                float64: features.float64 != 0,
                int16: features.int16 != 0,
                int8: twelve.int8 != 0,
                storage16: eleven.storage16 != 0,
                storage8: twelve.storage8 != 0,
                preserves: newer.preserves.map(|flag| flag != 0),
                rounds: newer.rounds.map(|flag| flag != 0),
                group_threads: threads,
            },
            largest: limits.largest,
            family,
            opened: OnceLock::new(),
        })
    }
}

/// Makes every name unique, so that each device can be asked for: the second card called
/// `NVIDIA GeForce RTX 4090` becomes `NVIDIA GeForce RTX 4090 #2`.
fn number_equal_names(devices: &mut [Candidate]) {
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    for device in devices {
        let count = seen.entry(device.name.clone()).or_default();
        *count += 1;
        if *count > 1 {
            device.name = format!("{} #{count}", device.name);
        }
    }
}

/// The rank of a driver that computes on the processor.
const SOFTWARE: u32 = 4;

/// Where a device of Vulkan's class `class` ranks as the automatic choice.
fn rank(class: u32) -> u32 {
    match class {
        // A graphics card.
        2 => 0,
        // A GPU that is part of the processor.
        1 => 1,
        // A GPU a virtual machine lends.
        3 => 2,
        // Something else.
        0 => 3,
        _ => SOFTWARE,
    }
}

/// The first kind of queue of `physical` that runs kernels.
fn compute_family(calls: &InstanceCalls, physical: Handle) -> Option<u32> {
    let mut count = 0;
    // SAFETY: a null list asks only for the count.
    unsafe { (calls.queues)(physical, &raw mut count, null_mut()) };
    let mut families = vec![vk::QueueFamily::default(); count as usize];
    // SAFETY: the list has room for `count` kinds.
    unsafe { (calls.queues)(physical, &raw mut count, families.as_mut_ptr()) };
    let found = families
        .iter()
        .position(|family| family.flags & vk::QueueFamily::COMPUTE != 0)?;
    u32::try_from(found).ok()
}

impl Device {
    /// Opens the device `candidate`, with the abilities it has turned on.
    fn open(calls: &InstanceCalls, candidate: &Candidate) -> Result<Self, Fault> {
        let failed = |answer| fault(&candidate.name, answer, "open the device");
        let able = candidate.able;
        // SAFETY: the structure holds only numbers and a pointer.
        let mut twelve: vk::Features12 = unsafe { zeros() };
        twelve.kind = vk::kind::FEATURES_12;
        twelve.addresses = 1;
        twelve.int8 = u32::from(able.int8);
        twelve.storage8 = u32::from(able.storage8);
        // SAFETY: as above.
        let mut eleven: vk::Features11 = unsafe { zeros() };
        eleven.kind = vk::kind::FEATURES_11;
        eleven.next = (&raw mut twelve).cast();
        eleven.storage16 = u32::from(able.storage16);
        // SAFETY: as above.
        let mut features: vk::Features = unsafe { zeros() };
        features.kind = vk::kind::FEATURES;
        features.next = (&raw mut eleven).cast();
        features.int64 = 1;
        features.int16 = u32::from(able.int16);
        features.float64 = u32::from(able.float64);
        let priority = 1.0;
        let queue = vk::QueueRequest {
            kind: vk::kind::QUEUE,
            next: null(),
            flags: 0,
            family: candidate.family,
            count: 1,
            priorities: &raw const priority,
        };
        let request = vk::DeviceRequest {
            kind: vk::kind::DEVICE,
            next: (&raw const features).cast(),
            flags: 0,
            queue_count: 1,
            queues: &raw const queue,
            layer_count: 0,
            layers: null(),
            extension_count: 0,
            extensions: null(),
            features: null(),
        };
        let mut handle = Handle::NONE;
        // SAFETY: the device was listed, and the request and its chain live through the call.
        let answer = unsafe {
            (calls.create_device)(
                candidate.physical,
                &raw const request,
                null(),
                &raw mut handle,
            )
        };
        if answer != 0 {
            return Err(failed(answer));
        }
        // SAFETY: the device was just opened through `calls`.
        let functions = unsafe { device_calls(calls, handle) };
        let ready = functions.and_then(|functions| {
            let work = Work::new(&functions, handle, candidate.family).map_err(failed)?;
            Ok((functions, work))
        });
        if ready.is_err() {
            // SAFETY: the device was just opened, and `Work::new` left nothing on it.
            unsafe { (calls.destroy_device)(handle, null()) };
        }
        let (functions, work) = ready?;
        // SAFETY: the structure holds only numbers.
        let mut memory: vk::MemoryKinds = unsafe { zeros() };
        // SAFETY: the driver listed the device.
        unsafe { (calls.memory)(candidate.physical, &raw mut memory) };
        let kinds = memory.kinds.iter().take(memory.count as usize);
        Ok(Self {
            handle,
            calls: functions,
            name: candidate.name.clone(),
            able,
            largest: candidate.largest,
            memory: kinds.map(|[flags, _]| *flags).collect(),
            lost: AtomicBool::new(false),
            work: Mutex::new(work),
        })
    }

    /// The device's name, as its driver gives it.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// Fails unless the device computes in `f64`: decision 0093 never computes it in `f32`.
    ///
    /// # Errors
    ///
    /// [`FaultKind::NotSupported`], naming the device.
    pub(crate) fn require_float64(&self) -> Result<(), Fault> {
        if self.able.float64 {
            return Ok(());
        }
        Err(self.unsupported("compute in `f64`"))
    }

    /// The fault of a device that cannot `do_this`.
    pub(super) fn unsupported(&self, do_this: &str) -> Fault {
        Fault::new(
            FaultKind::NotSupported,
            format!("GPU `{}` cannot {do_this}", self.name),
        )
    }

    /// What runs commands on the device, once no other thread uses it.
    ///
    /// # Errors
    ///
    /// [`FaultKind::DeviceLost`] when the device stopped working earlier.
    pub(super) fn work(&self) -> Result<MutexGuard<'_, Work>, Fault> {
        let work = self.work.lock().unwrap_or_else(PoisonError::into_inner);
        if self.lost.load(Ordering::Relaxed) {
            return Err(self.lose());
        }
        Ok(work)
    }

    /// Records that the device stopped working, and gives the fault that says so.
    pub(super) fn lose(&self) -> Fault {
        self.lost.store(true, Ordering::Relaxed);
        Fault::new(
            FaultKind::DeviceLost,
            format!(
                "GPU `{}` stopped working; every array on it is gone",
                self.name
            ),
        )
    }

    /// Gives up the device after `cause` stopped a loop partway: gives the fault that says so.
    pub(super) fn abandon(&self, cause: Fault) -> Fault {
        self.lost.store(true, Ordering::Relaxed);
        cause.partway()
    }

    /// Turns what the driver answered, asked to `do_this`, into a result.
    ///
    /// # Errors
    ///
    /// The fault the answer stands for.
    pub(super) fn check(&self, answer: Answer, do_this: &str) -> Result<(), Fault> {
        match answer {
            0 => Ok(()),
            DEVICE_LOST => Err(self.lose()),
            _ => Err(fault(&self.name, answer, do_this)),
        }
    }
}

/// `VK_ERROR_DEVICE_LOST`.
const DEVICE_LOST: Answer = -4;

/// The fault behind `answer`, which the driver of the device `name` gave when asked to
/// `do_this`.
fn fault(name: &str, answer: Answer, do_this: &str) -> Fault {
    match answer {
        // No host memory, no device memory, or too many pieces of it.
        -1 | -2 | -10 => Fault::new(
            FaultKind::OutOfMemory,
            format!("GPU `{name}` has no memory left to {do_this}"),
        ),
        DEVICE_LOST => Fault::new(
            FaultKind::DeviceLost,
            format!("GPU `{name}` stopped working"),
        ),
        _ => Fault::new(
            FaultKind::NotSupported,
            format!("GPU `{name}` could not {do_this} (Vulkan error {answer})"),
        ),
    }
}

#[cfg(test)]
mod tests;
