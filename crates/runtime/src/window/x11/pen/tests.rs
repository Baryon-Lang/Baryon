//! No machine that tests Baryon has a tablet, so these make its list of devices and its events.

use super::*;
use std::mem::{offset_of, size_of};
use std::ptr::{null, null_mut};

/// The places of the fields, as a C compiler gives them for `XInput2.h` on 64-bit Linux.
#[test]
fn values_are_laid_out_as_the_extension_lays_them_out() {
    assert_eq!((size_of::<Device>(), offset_of!(Device, parts)), (40, 32));
    assert_eq!(
        (offset_of!(Device, kind), offset_of!(Device, count)),
        (16, 28)
    );
    assert_eq!((size_of::<Measure>(), offset_of!(Measure, name)), (56, 16));
    assert_eq!(
        (offset_of!(Measure, low), offset_of!(Measure, high)),
        (24, 32)
    );
    assert_eq!((size_of::<Wanted>(), offset_of!(Wanted, bits)), (16, 8));
    assert_eq!(
        (offset_of!(Moved, time), offset_of!(Moved, device)),
        (40, 48)
    );
    assert_eq!(
        (offset_of!(Moved, windows), offset_of!(Moved, places)),
        (64, 88)
    );
    assert_eq!(
        (offset_of!(Moved, flags), offset_of!(Moved, buttons)),
        (120, 128)
    );
    assert_eq!(
        (offset_of!(Moved, present), offset_of!(Moved, values)),
        (144, 160)
    );
}

/// A part that measures what the server calls `name`, as value `number`, from `low` to `high`.
fn measure(number: c_int, name: Id, low: f64, high: f64) -> Measure {
    Measure {
        part: Part {
            kind: HAS_VALUE,
            source: 7,
        },
        number,
        name,
        low,
        high,
        value: low.max(0.0),
        resolution: 0,
        mode: 1,
    }
}

/// The names of a pressure and of the two ways to lean, as a server might number them.
const NAMES: [Id; 3] = [301, 302, 303];

/// The device with `parts`, which the server numbers 7.
fn device(parts: &[*const c_void]) -> Device {
    Device {
        id: 7,
        name: null(),
        kind: MOVES_MOUSE,
        mouse: 2,
        is_on: 1,
        count: c_int::try_from(parts.len()).unwrap_or(0),
        parts: parts.as_ptr(),
    }
}

/// What the device 7 did at `time`, with `values` for the bits of `present`.
fn moved(time: c_ulong, present: &[u8], values: &[f64]) -> Moved {
    Moved {
        kind: 35,
        serial: 0,
        sent: 0,
        display: null_mut(),
        extension: 131,
        event: 6,
        time,
        device: 7,
        source: 7,
        detail: 0,
        windows: [0; 3],
        places: [0.0; 4],
        flags: 0,
        buttons: Bits {
            length: 0,
            bytes: null(),
        },
        present: Bits {
            length: c_int::try_from(present.len()).unwrap_or(0),
            bytes: present.as_ptr(),
        },
        values: values.as_ptr(),
    }
}

/// A tablet with its place as values 0 and 1, a button's part, pressure as value 2 up to 2048, and
/// leaning as 3 and 4 is a pen; a mouse is none.
fn pens() -> Pens {
    let button = Part { kind: 1, source: 7 };
    let measures = [
        measure(0, 298, 0.0, 44704.0),
        measure(1, 299, 0.0, 27940.0),
        measure(2, NAMES[0], 0.0, 2048.0),
        measure(3, NAMES[1], -64.0, 63.0),
        measure(4, NAMES[2], -64.0, 63.0),
    ];
    let mut parts: Vec<*const c_void> = vec![(&raw const button).cast()];
    parts.extend(measures.iter().map(|measure| (&raw const *measure).cast()));
    assert!(tablet(&device(&parts[..3]), NAMES).is_none());
    let mut pens = Pens::none();
    pens.tablets.extend(tablet(&device(&parts), NAMES));
    assert_eq!(pens.tablets.len(), 1);
    pens
}

/// The mouse's event with the time of the pen's has how the pen was held, and another has not.
/// Values that an event leaves out stay what they were.
#[test]
fn a_pen_s_event_tells_of_the_mouse_s() {
    let mut pens = pens();
    assert_eq!(pens.held(EventKind::Move, 0), None);
    pens.moved(&moved(50, &[0b1_1111], &[9.0, 9.0, 512.0, 30.0, 0.0]));
    let held = pens.held(EventKind::Move, 50).unwrap_or_default();
    assert!((held.pressure - 0.25).abs() < 1e-12, "{held:?}");
    assert!((held.tilt - 30.0).abs() < 1e-9, "{held:?}");
    assert_eq!(pens.held(EventKind::Move, 51), None);
    // The pressure alone, and with values that no one asked for.
    pens.moved(&moved(60, &[0b100, 0b1], &[1024.0, 5.0]));
    let held = pens.held(EventKind::Move, 60).unwrap_or_default();
    assert!((held.pressure - 0.5).abs() < 1e-12, "{held:?}");
    assert!((held.tilt - 30.0).abs() < 1e-9, "{held:?}");
    // Another device, and one that tells nothing.
    let mut other = moved(70, &[0b100], &[0.0]);
    other.device = 8;
    pens.moved(&other);
    pens.moved(&moved(70, &[], &[]));
    assert_eq!(pens.held(EventKind::Move, 70), None);
}

/// A stroke that a pen began is a pen's until it ends, though the tablet tells another window in
/// between; one that a mouse began is not.
#[test]
fn a_stroke_stays_a_pen_s() {
    let mut pens = pens();
    pens.moved(&moved(50, &[0b100], &[1024.0]));
    assert!(pens.held(EventKind::Press, 50).is_some());
    assert!(pens.held(EventKind::Move, 90).is_some());
    assert!(pens.held(EventKind::Release, 95).is_some());
    assert!(pens.held(EventKind::Move, 99).is_none());
    assert!(pens.held(EventKind::Press, 100).is_none());
    assert!(pens.held(EventKind::Move, 110).is_none());
    assert!(pens.held(EventKind::Release, 120).is_none());
}

/// The library is there wherever the window tests must run (roadmap 0.9.6), so that a pass says
/// that windows do open it.
#[test]
fn the_library_is_there_where_a_screen_is_required() {
    if std::env::var_os("BARYON_REQUIRE_SCREEN").is_none() || cfg!(not(target_os = "linux")) {
        return;
    }
    let library = SystemLibrary::open(LIBRARY);
    assert!(library.is_some(), "this machine has no libXi.so.6");
    // SAFETY: the library exports each of these with the type `XInput2.h` declares.
    let found = library.map(|library| unsafe { Extension::find(|name| library.function(name)) });
    assert!(found.is_some_and(|found| found.is_ok()));
}
