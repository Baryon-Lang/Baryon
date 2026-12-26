//! The pens of drawing tablets: how hard one is pressed and how far it leans (decision 0089,
//! point 6), from the input extension of the X server, `XInput2.h`.
//!
//! The server moves the mouse with a tablet's pen, so a window hears of a pen as of any mouse. It
//! also tells what the tablet itself did, just before and with the same time, to a window that
//! asks. [`Pens`] asks that of each tablet, and of nothing else, and keeps what the last such event
//! said, for the mouse's event that follows. A machine without the extension, its library `libXi`
//! or a tablet has no pens, and everything is a mouse.

#![allow(
    unsafe_code,
    reason = "calls the input extension and reads what it reports"
)]

use super::super::{EventKind, Pen};
use super::library::{Calls, Handle, Id, Report};
use crate::system_library::{SystemLibrary, functions};
use std::ffi::{CStr, c_char, c_int, c_ulong, c_void};

/// The file name of the extension's functions on every Linux.
const LIBRARY: &CStr = c"libXi.so.6";

/// Every device: `XIAllDevices`.
const ALL: c_int = 0;
/// The kind of a device that moves the mouse and is not the mouse itself: `XISlavePointer`.
const MOVES_MOUSE: c_int = 3;
/// The kind of a [`Part`] that has a value, such as a place or a pressure: `XIValuatorClass`.
const HAS_VALUE: c_int = 2;
/// The event of devices plugged in or taken away: `XI_HierarchyChanged`.
const PLUGGED: c_int = 11;
/// The events of a button going down, coming up, and of anything moving: `XI_ButtonPress`,
/// `XI_ButtonRelease` and `XI_Motion`.
const MOVED: std::ops::RangeInclusive<c_int> = 4..=6;

/// What a device is: `XIDeviceInfo`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct Device {
    /// The server's number for it.
    id: c_int,
    /// Its name.
    name: *const c_char,
    /// Which kind it is.
    kind: c_int,
    /// The mouse it moves.
    mouse: c_int,
    /// Whether it works.
    is_on: c_int,
    /// How many parts it has.
    count: c_int,
    /// The parts, each of which starts as a [`Part`].
    parts: *const *const c_void,
}

/// What every part of a device starts with: `XIAnyClassInfo`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct Part {
    /// Which kind it is.
    kind: c_int,
    /// The device it is of.
    source: c_int,
}

/// A part that has a value: `XIValuatorClassInfo`.
#[repr(C)]
#[derive(Debug)]
struct Measure {
    /// What every part has.
    part: Part,
    /// Its place among the device's values.
    number: c_int,
    /// The name of what it measures.
    name: Id,
    /// The least value.
    low: f64,
    /// The greatest.
    high: f64,
    /// The value now.
    value: f64,
    /// Steps in a metre.
    resolution: c_int,
    /// 1 for a value that says where it is and not how far it moved.
    mode: c_int,
}

/// Which events of a device a window wants: `XIEventMask`.
#[repr(C)]
#[derive(Debug)]
pub(super) struct Wanted {
    /// The device.
    device: c_int,
    /// How many bytes `bits` has.
    length: c_int,
    /// A bit for each event, the lowest of the first byte for event 0.
    bits: *const u8,
}

/// A bit for each of some things, the lowest of the first byte for thing 0: `XIButtonState`, and
/// the beginning of `XIValuatorState`.
#[repr(C)]
#[derive(Debug)]
struct Bits {
    /// How many bytes there are.
    length: c_int,
    /// The bytes.
    bytes: *const u8,
}

/// What a device did: the beginning of `XIDeviceEvent`.
#[repr(C)]
#[derive(Debug)]
struct Moved {
    /// 35.
    kind: c_int,
    /// How many requests the server had handled.
    serial: c_ulong,
    /// Whether another program sent it.
    sent: c_int,
    /// The connection it came by.
    display: Handle,
    /// The extension.
    extension: c_int,
    /// Which event.
    event: c_int,
    /// When, in milliseconds.
    time: c_ulong,
    /// The device.
    device: c_int,
    /// The device it came from.
    source: c_int,
    /// The button.
    detail: c_int,
    /// The screen's own window, the window, and one inside it.
    windows: [Id; 3],
    /// Where the mouse is, on the screen and in the window.
    places: [f64; 4],
    /// Not used.
    flags: c_int,
    /// Which buttons are down.
    buttons: Bits,
    /// Which values there are.
    present: Bits,
    /// The values that there are, side by side.
    values: *const f64,
}

functions! {
    /// The functions of the extension that pens need.
    Extension {
        /// Says which version of it the program knows, and gives which the server has.
        version: c"XIQueryVersion" =>
            unsafe extern "C" fn(Handle, *mut c_int, *mut c_int) -> c_int,
        /// Lists devices, and gives how many.
        devices: c"XIQueryDevice" =>
            unsafe extern "C" fn(Handle, c_int, *mut c_int) -> *mut Device,
        /// Frees that list.
        free_devices: c"XIFreeDeviceInfo" => unsafe extern "C" fn(*mut Device),
        /// Says which events of some devices a window reports.
        select: c"XISelectEvents" =>
            unsafe extern "C" fn(Handle, Id, *mut Wanted, c_int) -> c_int,
    }
}

/// One of the values of a pen.
#[derive(Clone, Copy, Debug, Default)]
struct Axis {
    /// Its place among the device's values, or `None` for a device without it.
    number: Option<usize>,
    /// The least value.
    low: f64,
    /// The greatest.
    high: f64,
    /// The value that the pen gave last.
    value: f64,
}

/// A tablet's pen.
#[derive(Clone, Copy, Debug, Default)]
struct Tablet {
    /// The server's number for the device.
    device: c_int,
    /// How hard the pen is pressed.
    pressure: Axis,
    /// How far it leans to the right, in degrees.
    right: Axis,
    /// How far it leans towards the person, in degrees.
    down: Axis,
}

impl Tablet {
    /// Takes the values that an event brings; those that it leaves out are what they were. `present`
    /// has a bit for each value of the device, and `values` holds those whose bit is set.
    fn update(&mut self, present: &[u8], values: &[f64]) {
        let is_there = |number: usize| {
            let byte = present.get(number / 8).copied().unwrap_or(0);
            byte >> (number % 8) & 1 != 0
        };
        for axis in [&mut self.pressure, &mut self.right, &mut self.down] {
            let Some(number) = axis.number.filter(|&number| is_there(number)) else {
                continue;
            };
            let place = (0..number).filter(|&before| is_there(before)).count();
            axis.value = values.get(place).copied().unwrap_or(axis.value);
        }
    }

    /// How the pen is held.
    fn pen(&self) -> Pen {
        let Axis {
            low, high, value, ..
        } = self.pressure;
        Pen::new(
            (value - low) / (high - low),
            self.right.value,
            self.down.value,
        )
    }
}

/// The pens that a window listens to.
pub(super) struct Pens {
    /// The extension's functions and its number, or `None` without it.
    extension: Option<(Extension, c_int)>,
    /// The window.
    window: Id,
    /// The pens there are.
    tablets: Vec<Tablet>,
    /// What a pen did last, and when.
    last: Option<(Pen, c_ulong)>,
    /// Whether a button is down that a pen pressed.
    is_down: bool,
}

impl Pens {
    /// None, and no way to hear of one.
    pub(super) const fn none() -> Self {
        Self {
            extension: None,
            window: 0,
            tablets: Vec::new(),
            last: None,
            is_down: false,
        }
    }

    /// Listens to the pens of the server that `display` is connected to, for `window`.
    ///
    /// Cost: three questions to the server, well under a millisecond on the same machine.
    pub(super) fn open(calls: &Calls, display: Handle, window: Id) -> Self {
        let mut pens = Self::none();
        let (mut number, mut event, mut error) = (0, 0, 0);
        // SAFETY: the connection is open, the name ends in a zero byte, and the numbers live
        // through the call.
        let is_there = unsafe {
            (calls.extension)(
                display,
                c"XInputExtension".as_ptr(),
                &raw mut number,
                &raw mut event,
                &raw mut error,
            )
        } != 0;
        let Some(library) = SystemLibrary::open(LIBRARY).filter(|_| is_there) else {
            return pens;
        };
        // SAFETY: the library exports each of these with the type `XInput2.h` declares, copied
        // above.
        let Ok(extension) = (unsafe { Extension::find(|name| library.function(name)) }) else {
            return pens;
        };
        let (mut major, mut minor) = (2, 0);
        // SAFETY: the connection is open, and the numbers live through the call.
        let refused = unsafe { (extension.version)(display, &raw mut major, &raw mut minor) };
        if refused != 0 {
            return pens;
        }
        pens.extension = Some((extension, number));
        pens.window = window;
        pens.want(display, ALL, &[PLUGGED]);
        pens.find(calls, display);
        pens
    }

    /// Asks for `events` of `device`.
    fn want(&self, display: Handle, device: c_int, events: &[c_int]) {
        let Some((extension, _)) = &self.extension else {
            return;
        };
        let mut bits = [0_u8; 2];
        for event in events {
            bits[usize::from(*event >= 8)] |= 1 << (event % 8);
        }
        let mut wanted = Wanted {
            device,
            length: 2,
            bits: bits.as_ptr(),
        };
        // SAFETY: the connection and the window are open, and the one request and its two bytes
        // live through the call.
        unsafe { (extension.select)(display, self.window, &raw mut wanted, 1) };
    }

    /// Finds the pens that are plugged in and listens to each.
    fn find(&mut self, calls: &Calls, display: Handle) {
        let Some((extension, _)) = &self.extension else {
            return;
        };
        let names = [c"Abs Pressure", c"Abs Tilt X", c"Abs Tilt Y"].map(|name| {
            // SAFETY: the connection is open and the name ends in a zero byte.
            unsafe { (calls.name)(display, name.as_ptr(), 0) }
        });
        let mut count = 0;
        // SAFETY: the connection is open, and the number lives through the call.
        let devices = unsafe { (extension.devices)(display, ALL, &raw mut count) };
        if devices.is_null() {
            return;
        }
        let count = usize::try_from(count).unwrap_or(0);
        // SAFETY: the library gave the address of so many devices, which live until they are freed
        // below.
        let found = unsafe { std::slice::from_raw_parts(devices, count) };
        self.tablets = found
            .iter()
            .filter(|device| device.kind == MOVES_MOUSE)
            .filter_map(|device| tablet(device, names))
            .collect();
        // SAFETY: the list is the library's, and nothing uses it after this.
        unsafe { (extension.free_devices)(devices) };
        for tablet in &self.tablets {
            let events: Vec<c_int> = MOVED.collect();
            self.want(display, tablet.device, &events);
        }
    }

    /// Takes in `report`, an event of an extension that `display` brought.
    pub(super) fn told(&mut self, calls: &Calls, display: Handle, report: &mut Report) {
        // SAFETY: the caller read an event of an extension, which starts with these fields.
        let cookie = unsafe { report.cookie };
        let Some((_, number)) = &self.extension else {
            return;
        };
        if cookie.extension != *number {
            return;
        }
        if cookie.event == PLUGGED {
            return self.find(calls, display);
        }
        // SAFETY: the connection is open and brought this event last.
        if unsafe { (calls.event_data)(display, &raw mut *report) } == 0 {
            return;
        }
        if MOVED.contains(&cookie.event) {
            // SAFETY: Xlib filled in the address of the data.
            let data = unsafe { report.cookie }.data;
            // SAFETY: the data of these three events are laid out so, and live until they are
            // taken back below.
            self.moved(unsafe { &*data.cast::<Moved>() });
        }
        // SAFETY: the data were handed out above, and nothing uses them after this.
        unsafe { (calls.free_event_data)(display, &raw mut *report) };
    }

    /// Keeps how a pen is held after it `moved`.
    fn moved(&mut self, moved: &Moved) {
        let mut tablets = self.tablets.iter_mut();
        let Some(tablet) = tablets.find(|tablet| tablet.device == moved.device) else {
            return;
        };
        let length = usize::try_from(moved.present.length).unwrap_or(0);
        if length == 0 || moved.values.is_null() {
            return;
        }
        // SAFETY: the event has so many bytes there.
        let present = unsafe { std::slice::from_raw_parts(moved.present.bytes, length) };
        let count = present.iter().map(|byte| byte.count_ones() as usize).sum();
        // SAFETY: the event has a value for every bit that is set.
        let values = unsafe { std::slice::from_raw_parts(moved.values, count) };
        tablet.update(present, values);
        self.last = Some((tablet.pen(), moved.time));
    }

    /// How the pen was held that made the mouse's event of `kind` at `time`, or `None` when it was
    /// a mouse. A pen that pressed a button keeps it until the button comes up, though it leaves the
    /// window, from where on the tablet may tell another window.
    pub(super) fn held(&mut self, kind: EventKind, time: c_ulong) -> Option<Pen> {
        let (pen, then) = self.last?;
        let is_pen = self.is_down || then == time;
        match kind {
            EventKind::Press => self.is_down = then == time,
            EventKind::Release => self.is_down = false,
            _ => {}
        }
        is_pen.then_some(pen)
    }
}

/// The pen that `device` is, if it measures how hard it is pressed. `names` are the server's numbers
/// for the names of a pressure and of leaning to the right and towards the person.
fn tablet(device: &Device, names: [Id; 3]) -> Option<Tablet> {
    let mut found = Tablet {
        device: device.id,
        ..Tablet::default()
    };
    let count = usize::try_from(device.count).unwrap_or(0);
    if count == 0 {
        return None;
    }
    // SAFETY: the device has so many parts, whose addresses lie side by side.
    let parts = unsafe { std::slice::from_raw_parts(device.parts, count) };
    for part in parts {
        // SAFETY: each address is that of a part that lives as long as the device.
        let kind = unsafe { &*part.cast::<Part>() }.kind;
        if kind != HAS_VALUE {
            continue;
        }
        // SAFETY: a part of this kind is laid out so.
        let measure = unsafe { &*part.cast::<Measure>() };
        let axis = Axis {
            number: usize::try_from(measure.number).ok(),
            low: measure.low,
            high: measure.high,
            value: measure.value,
        };
        match names.iter().position(|&name| name == measure.name) {
            Some(0) => found.pressure = axis,
            Some(1) => found.right = axis,
            Some(2) => found.down = axis,
            _ => {}
        }
    }
    let has_pressure = found.pressure.number.is_some() && found.pressure.high > found.pressure.low;
    has_pressure.then_some(found)
}

#[cfg(test)]
mod tests;
