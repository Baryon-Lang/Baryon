//! Tests of the GPU part of the runtime.
//!
//! Those that need a device use the machine's best one, or else a driver that computes on the
//! processor, as CI's is, Mesa's lavapipe. On a machine with no device they pass without testing
//! anything, unless the environment variable `BARYON_REQUIRE_GPU` is set, as it is in CI.

mod squares;

use super::kernels::{lacks, next_length};
use super::open::{Abilities, pick};
use super::stretches::{Elements, Part, Stretches};
use super::structures as vk;
use super::{Buffer, Device, Fault, FaultKind, Kernel, Outcome, Section, buffers, device, run};
use squares::SQUARES;
use std::mem::offset_of;
use std::time::Duration;

/// The words of a kernel that stays in one place, as a program's constants do.
static KERNEL: [u32; SQUARES.len()] = SQUARES;

/// The machine's best device, or `None` where a test may skip.
fn machine() -> Option<&'static Device> {
    let found = device(None).or_else(|fault| {
        // The message names the software driver, if there is one, between the first backticks.
        match fault.message.split('`').nth(1) {
            Some(software) => device(Some(software)),
            None => Err(fault),
        }
    });
    match found {
        Ok(device) => Some(device),
        Err(fault) => {
            assert!(
                std::env::var_os("BARYON_REQUIRE_GPU").is_none(),
                "{}",
                fault.message
            );
            assert_eq!(fault.kind, FaultKind::NoDevice);
            None
        }
    }
}

/// The first `count` numbers of the array in `buffer`.
#[allow(unsafe_code, reason = "copies to a vector")]
#[allow(clippy::cast_possible_wrap, reason = "small counts")]
fn numbers(buffer: &Buffer, count: usize) -> Vec<u64> {
    let mut numbers = vec![0_u64; count];
    let together = || Stretches::new(&[count as i64], &[1], 8);
    let whole = Elements {
        data: numbers.as_mut_ptr().cast(),
        stretches: together(),
    };
    // SAFETY: these are the vector's own elements.
    let take = |part| unsafe { whole.scatter(part) };
    Section::new(buffer, buffer.address(), together())
        .read(take)
        .unwrap();
    numbers
}

/// Runs the squares kernel over `count` iterations, on an array of as many numbers.
fn squares(device: &'static Device, count: u64) -> (Buffer, Result<Outcome, Fault>) {
    let buffer = Buffer::new(device, count * 8).unwrap();
    let kernel = Kernel {
        words: &KERNEL,
        group: 64,
        reductions: 0,
    };
    let mut block = [0, 0, buffer.address()];
    #[allow(unsafe_code, reason = "runs a kernel")]
    // SAFETY: the kernel writes `count` numbers to the array, which has room for them.
    let outcome = unsafe { run(&kernel, &mut block, count, &[&buffer]) };
    (buffer, outcome)
}

#[test]
fn structures_are_laid_out_as_vulkan_declares_them() {
    // Sizes and offsets a C program printed from `vulkan.h`, on a 64-bit machine.
    assert_eq!(size_of::<vk::Application>(), 48);
    assert_eq!(size_of::<vk::InstanceRequest>(), 64);
    assert_eq!(size_of::<vk::QueueFamily>(), 24);
    assert_eq!(size_of::<vk::DeviceRequest>(), 72);
    assert_eq!(size_of::<vk::BufferRequest>(), 56);
    assert_eq!(size_of::<vk::ModuleRequest>(), 40);
    assert_eq!(size_of::<vk::LayoutRequest>(), 48);
    assert_eq!(size_of::<vk::PipelineRequest>(), 96);
    assert_eq!(size_of::<vk::Barrier>(), 24);
    assert_eq!(size_of::<vk::Span>(), 24);
    assert_eq!(size_of::<vk::Submission>(), 72);
    assert_eq!(size_of::<vk::MemoryLimits>(), 32);
    assert_eq!(size_of::<vk::MemoryKinds>(), 520);
    assert_eq!(size_of::<vk::Features>(), 240);
    assert_eq!(offset_of!(vk::Features, float64), 172);
    assert_eq!(size_of::<vk::Features11>(), 64);
    assert_eq!(size_of::<vk::Features12>(), 208);
    assert_eq!(offset_of!(vk::Features12, storage8), 24);
    assert_eq!(offset_of!(vk::Features12, int8), 48);
    assert_eq!(offset_of!(vk::Features12, addresses), 168);
    assert_eq!(size_of::<vk::Properties>(), 840);
    assert_eq!(offset_of!(vk::Properties, class), 32);
    assert_eq!(offset_of!(vk::Properties, name), 36);
    assert_eq!(offset_of!(vk::Properties, group_threads), 544);
    assert_eq!(offset_of!(vk::Properties, group_size), 548);
    assert_eq!(size_of::<vk::Properties12>(), 736);
    assert_eq!(offset_of!(vk::Properties12, preserves), 548);
    assert_eq!(offset_of!(vk::Properties12, rounds), 584);
}

#[test]
fn a_missing_device_is_named_with_those_there_are() {
    let Some(best) = machine() else { return };
    let fault = device(Some("Abacus 3000")).err().unwrap();
    assert_eq!(fault.kind, FaultKind::NoDevice);
    assert!(fault.message.contains("no GPU is named `Abacus 3000`"));
    assert!(fault.message.contains(best.name()));
    let named = device(Some(best.name())).unwrap();
    assert!(std::ptr::eq(named, best));
}

#[test]
#[allow(unsafe_code, reason = "copies from and to vectors")]
fn copies_keep_every_byte() {
    let Some(device) = machine() else { return };
    // More than one step of a copy, and not a whole number of words.
    let size = (16 << 20) + 13;
    let mut bytes: Vec<u8> = (0..=250).cycle().take(size).collect();
    let mut back = vec![0; size];
    let lengths = [i64::try_from(size).unwrap()];
    let together = || Stretches::new(&lengths, &[1], 1);
    let elements = |data| Elements {
        data,
        stretches: together(),
    };
    let from = elements(bytes.as_mut_ptr());
    let to = elements(back.as_mut_ptr());
    let first = Buffer::new(device, size as u64).unwrap();
    let all = |buffer| Section::new(buffer, buffer.address(), together());
    // SAFETY: these are the vector's own elements.
    let fill = |part| unsafe { from.gather(part) };
    all(&first).write(fill).unwrap();
    let second = Buffer::new(device, size as u64).unwrap();
    all(&second).copy_from(&all(&first)).unwrap();
    // SAFETY: as above.
    let take = |part| unsafe { to.scatter(part) };
    all(&second).read(take).unwrap();
    assert!(back.iter().eq(&bytes), "a byte changed");
    first.clear().unwrap();
    assert_eq!(numbers(&first, 1000), vec![0; 1000]);
}

#[test]
#[allow(unsafe_code, reason = "copies from and to vectors")]
fn a_view_is_copied_in_row_major_order() {
    // `m[1:, ::2]` of a 3 by 5 matrix, then the same elements into every third place.
    let mut matrix: Vec<u16> = (0..15).collect();
    let first = matrix.as_mut_ptr().wrapping_add(5).cast();
    let elements = |data, lengths: &[i64], strides: &[i64]| Elements {
        data,
        stretches: Stretches::new(lengths, strides, 2),
    };
    let view = elements(first, &[2, 3], &[5, 2]);
    assert_eq!(view.stretches.bytes(), 12);
    let mut together = [0_u16; 6];
    let mut apart = [0_u16; 18];
    let target = elements(apart.as_mut_ptr().cast(), &[6], &[3]);
    // Cut in the middle of an element.
    for (start, length) in [(0, 5), (5, 7)] {
        let memory = together.as_mut_ptr().cast::<u8>().wrapping_add(start);
        let part = Part {
            start,
            length,
            memory,
        };
        // SAFETY: the stretches and the part are all inside the arrays above.
        unsafe { view.gather(part) };
        // SAFETY: as above.
        unsafe { target.scatter(part) };
    }
    assert_eq!(together, [5, 7, 9, 10, 12, 14]);
    assert_eq!(apart[..7], [5, 0, 0, 7, 0, 0, 9]);
    // A matrix with no rows, and one read backwards.
    assert_eq!(Stretches::new(&[0, 3], &[3, 1], 2).bytes(), 0);
    let last = matrix.as_mut_ptr().wrapping_add(14).cast();
    let backwards = elements(last, &[6], &[-1]);
    let part = Part {
        start: 0,
        length: 12,
        memory: together.as_mut_ptr().cast(),
    };
    // SAFETY: as above.
    unsafe { backwards.gather(part) };
    assert_eq!(together, [14, 13, 12, 11, 10, 9]);
}

/// Views of a device array are written, copied on the device and read where their strides say,
/// and nothing between their elements changes, however many steps the copy takes.
#[test]
#[allow(unsafe_code, reason = "copies from and to vectors")]
fn a_view_on_the_device_is_copied_in_place() {
    let Some(device) = machine() else { return };
    // Columns 1 and 0 of a matrix with more rows than one step moves.
    let rows = 70_000;
    let column = || Stretches::new(&[70_000], &[2], 8);
    let buffer = || {
        let buffer = Buffer::new(device, 2 * rows * 8).unwrap();
        buffer.clear().unwrap();
        buffer
    };
    let (first, second) = (buffer(), buffer());
    let mut host: Vec<u64> = (1..=rows).collect();
    let elements = Elements {
        data: host.as_mut_ptr().cast(),
        stretches: Stretches::new(&[70_000], &[1], 8),
    };
    let from = Section::new(&first, first.address() + 8, column());
    // SAFETY: these are the vector's own elements.
    from.write(|part| unsafe { elements.gather(part) }).unwrap();
    let whole = numbers(&first, 140_000);
    assert!((1..=rows).eq(whole.iter().skip(1).step_by(2).copied()));
    assert!(whole.iter().step_by(2).all(|&number| number == 0));
    // The last row first.
    let last = second.address() + (rows - 1) * 16;
    let upwards = Stretches::new(&[70_000], &[-2], 8);
    let to = Section::new(&second, last, upwards);
    to.copy_from(&from).unwrap();
    let whole = numbers(&second, 140_000);
    assert!((1..=rows).rev().eq(whole.iter().step_by(2).copied()));
    assert!(whole.iter().skip(1).step_by(2).all(|&number| number == 0));
    host.fill(0);
    // SAFETY: as above.
    to.read(|part| unsafe { elements.scatter(part) }).unwrap();
    assert!((1..=rows).eq(host));
}

#[test]
fn an_empty_array_copies_nothing() {
    let Some(device) = machine() else { return };
    let empty = Buffer::new(device, 0).unwrap();
    assert_ne!(empty.address(), 0);
    let nothing = Section::new(&empty, 0, Stretches::new(&[0], &[1], 8));
    nothing.write(|_| unreachable!()).unwrap();
    nothing.read(|_| unreachable!()).unwrap();
    empty.clear().unwrap();
}

#[test]
fn an_array_larger_than_the_device_is_out_of_memory() {
    let Some(device) = machine() else { return };
    for size in [1 << 60, u64::MAX] {
        let fault = Buffer::new(device, size).err().unwrap();
        assert_eq!(fault.kind, FaultKind::OutOfMemory);
        assert!(fault.message.contains(&size.to_string()));
    }
}

#[test]
fn a_kernel_runs_every_iteration_once_however_the_loop_is_cut() {
    let Some(device) = machine() else { return };
    // One dispatch, then several: the first takes 16384 iterations.
    for count in [1, 63, 64, 65, 16_384, 16_385, 99_999] {
        let (buffer, outcome) = squares(device, count);
        assert_eq!(outcome, Ok(Outcome::Finished(Vec::new())));
        let expected: Vec<u64> = (0..count).map(|index| index * index).collect();
        assert!(numbers(&buffer, expected.len()) == expected, "{count}");
    }
}

#[test]
fn a_loop_of_no_iterations_runs_nothing() {
    let Some(device) = machine() else { return };
    let (_, outcome) = squares(device, 0);
    assert_eq!(outcome, Ok(Outcome::Finished(Vec::new())));
}

#[test]
fn a_failed_check_is_reported_with_its_numbers() {
    let Some(device) = machine() else { return };
    let (_, outcome) = squares(device, 100_001);
    let Ok(Outcome::Failed { check, values }) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!((check, values), (3, [100_000, 0, 0]));
}

#[test]
fn threads_share_a_device() {
    let Some(device) = machine() else { return };
    std::thread::scope(|scope| {
        for count in 1000..1008 {
            scope.spawn(move || {
                let (buffer, outcome) = squares(device, count);
                assert_eq!(outcome, Ok(Outcome::Finished(Vec::new())));
                assert_eq!(numbers(&buffer, 1000)[999], 999 * 999);
            });
        }
    });
}

#[test]
fn a_kernel_says_what_the_device_lacks() {
    let all = Abilities {
        float64: true,
        int16: true,
        int8: true,
        storage16: true,
        storage8: true,
        preserves: [true; 2],
        rounds: [true; 2],
        group_threads: 256,
    };
    let none = Abilities::default();
    let module = |rest: &[u32]| [&[0; 5], rest].concat();
    let capability = |number| module(&[0x2_0011, number]);
    let mode = |mode, width| module(&[0x4_0010, 1, mode, width]);
    for (words, missing) in [
        (capability(10), "compute in `f64`"),
        (capability(22), "compute in 16-bit integers"),
        (capability(39), "compute in 8-bit integers"),
        (capability(4433), "store 16-bit numbers in an array"),
        (capability(4448), "store bytes in an array"),
        (mode(4461, 32), "keep signed zeros, infinities and NaNs"),
        (mode(4462, 64), "round floats to the nearest"),
    ] {
        assert_eq!(lacks(&words, &all), None);
        assert_eq!(lacks(&words, &none), Some(missing));
    }
    assert_eq!(lacks(&SQUARES, &none), None);
    // A device may keep the rules for `f32` alone.
    let narrow = Abilities {
        rounds: [true, false],
        ..all
    };
    assert_eq!(lacks(&mode(4462, 32), &narrow), None);
    assert!(lacks(&mode(4462, 64), &narrow).is_some());
}

#[test]
fn dispatches_follow_the_time_the_last_one_took() {
    let milliseconds = Duration::from_millis;
    assert_eq!(next_length(16_384, milliseconds(1), 64), 65_536);
    assert_eq!(next_length(16_384, milliseconds(200), 64), 16_384);
    assert_eq!(next_length(16_384, milliseconds(900), 64), 8192);
    // Never more groups than a device allows, nor less than one block of a reduction.
    assert_eq!(next_length(1 << 21, milliseconds(1), 64), 1 << 21);
    assert_eq!(next_length(256, milliseconds(900), 256), 256);
}

#[test]
fn memory_is_close_to_whoever_uses_it() {
    use vk::memory::{CACHED, DEVICE, HOST};
    let kinds = [HOST, DEVICE, DEVICE | HOST, HOST | CACHED];
    assert_eq!(buffers::memory_kind(&kinds, 0b1111, false), Some(1));
    assert_eq!(buffers::memory_kind(&kinds, 0b1111, true), Some(3));
    assert_eq!(buffers::memory_kind(&kinds, 0b0101, true), Some(0));
    assert_eq!(buffers::memory_kind(&kinds, 0b0001, false), Some(0));
    assert_eq!(buffers::memory_kind(&kinds, 0b0010, true), None);
}

/// A loop stopped partway leaves its arrays half changed, which is a lost device, and the message
/// keeps the cause.
#[test]
fn a_loop_stopped_partway_names_the_cause() {
    let cause = "GPU `x` has no memory left to run commands";
    let lost = Fault::new(FaultKind::OutOfMemory, cause).partway();
    assert_eq!(lost.kind, FaultKind::DeviceLost);
    assert_eq!(
        lost.message,
        format!("{cause}, partway through a loop; every array on it is gone")
    );
    assert_eq!(lost.clone().partway(), lost);
}

/// Which device a program gets: the best GPU, or the one named in the program or else by the
/// environment variable, and a driver that computes on the processor only by name.
#[test]
fn a_software_driver_is_used_only_when_asked_for() {
    let both = [("Card", false), ("Card #2", false), ("Soft", true)];
    assert_eq!(pick(&both, None, None), Ok(0));
    assert_eq!(pick(&both, None, Some("Card #2")), Ok(1));
    assert_eq!(pick(&both, Some("Card"), Some("Card #2")), Ok(0));
    let soft = [("Soft", true)];
    assert_eq!(pick(&soft, Some("Soft"), None), Ok(0));
    assert_eq!(pick(&soft, None, Some("Soft")), Ok(0));
    assert_eq!(
        pick(&soft, None, None).unwrap_err(),
        "this machine has no GPU; to compute on the processor with the driver `Soft`, which is \
         slow, give that name to `gpu.device` or set the environment variable BARYON_GPU to it"
    );
    assert_eq!(
        pick(&soft, None, Some("Card")).unwrap_err(),
        "no GPU is named `Card`, which the environment variable BARYON_GPU asks for; this \
         machine has `Soft`"
    );
    assert_eq!(
        pick(&[], Some("Card"), None).unwrap_err(),
        "no GPU is named `Card`; this machine has no device Baryon can use"
    );
}
