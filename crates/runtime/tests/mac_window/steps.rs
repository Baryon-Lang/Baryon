//! The steps, in order, through the same functions that a compiled Baryon program calls.

#![allow(unsafe_code, reason = "calls the runtime as compiled code does")]
#![allow(
    clippy::float_cmp,
    reason = "codes, buttons and sizes are whole numbers"
)]
#![allow(
    clippy::print_stdout,
    reason = "a run on a Mac is read from what it prints"
)]

use crate::system::{self, Found, all, find};
use runtime::{
    WindowBytes, WindowCopied, WindowNumbers, WindowPicture, WindowTitle, baryon_rt_window_close,
    baryon_rt_window_copy, baryon_rt_window_next, baryon_rt_window_open, baryon_rt_window_paste,
    baryon_rt_window_scale, baryon_rt_window_set_title, baryon_rt_window_show,
    baryon_rt_window_take,
};
use std::time::Instant;

/// The width inside the first window, in pixels.
const WIDTH: i32 = 400;
/// The height inside it.
const HEIGHT: i32 = 300;

/// The numbers of the kinds of events (`EventKind` in `crates/driver/library/window.byn`).
mod kind {
    /// The close button.
    pub(super) const CLOSE: i64 = 1;
    /// A new size.
    pub(super) const RESIZE: i64 = 2;
    /// The mouse moved.
    pub(super) const MOVE: i64 = 3;
    /// A button went down.
    pub(super) const PRESS: i64 = 5;
    /// A button came up.
    pub(super) const RELEASE: i64 = 6;
    /// The wheel turned.
    pub(super) const SCROLL: i64 = 7;
    /// A key went down.
    pub(super) const KEY_PRESS: i64 = 8;
    /// A key came up.
    pub(super) const KEY_RELEASE: i64 = 9;
    /// A character was typed.
    pub(super) const TEXT: i64 = 10;
    /// The window has the keyboard.
    pub(super) const FOCUS: i64 = 11;
    /// Files were dropped.
    pub(super) const DROP: i64 = 13;
}

/// The code of the left arrow key, as `crates/runtime/src/window/keys.rs` counts them.
const LEFT: f64 = 1_114_119.0;

/// The numbers of an event: x, y, across, down, detail, modifiers, time, and pen, pressure and lean.
type Values = [f64; 10];

/// An event: its kind and its numbers.
type Told = (i64, Values);

/// What was wrong so far.
struct Report(Vec<String>);

impl Report {
    /// Prints the step `name` and what it `found`, and keeps it if it is not `right`.
    fn step(&mut self, name: &str, right: bool, found: &str) {
        let word = if right { "ok" } else { "WRONG" };
        println!("mac window: {name}: {word}: {found}");
        if !right {
            self.0.push(format!("{name}: {found}"));
        }
    }
}

/// `text` as compiled code lends it.
fn title(text: &str) -> WindowTitle {
    WindowTitle {
        bytes: text.as_ptr(),
        length: text.len() as u64,
    }
}

/// Opens a window as `window.open` does.
fn open(name: &str, width: i64, height: i64) -> i64 {
    let title = title(name);
    // SAFETY: the title's bytes are readable.
    unsafe { baryon_rt_window_open(&raw const title, width, height) }
}

/// Draws `width` by `height` pixels that `color` gives by column and row, at (`left`, `top`).
fn show(
    window: i64,
    (width, height): (i64, i64),
    (left, top): (i64, i64),
    color: impl Fn(i64, i64) -> [u8; 3],
) {
    let pixels: Vec<u8> = (0..height)
        .flat_map(|row| (0..width).map(move |column| (column, row)))
        .flat_map(|(column, row)| color(column, row))
        .collect();
    let picture = WindowPicture {
        data: pixels.as_ptr(),
        lengths: [height, width, 3],
        strides: [3 * width, 3, 1],
    };
    // SAFETY: the header describes the pixels above, which outlive the call.
    unsafe { baryon_rt_window_show(window, &raw const picture, left, top) };
}

/// Everything that happens in `window` until nothing has for `seconds`, five seconds at most.
fn events(window: i64, seconds: f64) -> Vec<Told> {
    let begun = Instant::now();
    let mut told = Vec::new();
    while begun.elapsed().as_secs() < 5 {
        let mut values: Values = [0.0; 10];
        let mut numbers = WindowNumbers {
            data: values.as_mut_ptr(),
            length: 10,
            stride: 1,
        };
        // SAFETY: the header describes ten numbers that may be written.
        let kind = unsafe { baryon_rt_window_next(window, seconds, &raw mut numbers) };
        if kind == 0 {
            break;
        }
        told.push((kind, values));
    }
    told
}

/// Whether `told` has an event of `kind` that `fits`.
fn has(told: &[Told], kind: i64, fits: impl Fn(&Values) -> bool) -> bool {
    told.iter()
        .any(|(found, values)| *found == kind && fits(values))
}

/// Whether `values` are at (`x`, `y`), within a pixel.
fn at(values: &Values, x: f64, y: f64) -> bool {
    (values[0] - x).abs() <= 1.0 && (values[1] - y).abs() <= 1.0
}

/// Runs every step.
///
/// # Panics
///
/// When a step found something wrong, naming each.
pub(crate) fn run() {
    let mut report = Report(Vec::new());
    let window = open("Baryon first", WIDTH.into(), HEIGHT.into());
    if window == -2 {
        println!("mac window: this machine has no screen, so nothing was tried");
        return;
    }
    report.step("open", window > 0, &window.to_string());
    if let Some(found) = find("Baryon first") {
        let scale = baryon_rt_window_scale(window);
        report.step("scale", scale >= 1.0, &scale.to_string());
        let told = events(window, 1.0);
        let focus = has(&told, kind::FOCUS, |_| true);
        report.step("the keyboard arrives", focus, &format!("{told:?}"));
        pictures(&mut report, window, found);
        input(&mut report, window, found, scale);
        real_input(&mut report, window, found, scale);
        second_window(&mut report, window, scale);
        clipboard(&mut report, window);
        files(&mut report, window, found, scale);
        size_and_close(&mut report, window, found, scale);
    } else {
        report.step("find the window by its title", false, "no such window");
    }
    other_threads(&mut report, window);
    baryon_rt_window_close(window);
    let shown = find("Baryon first").is_some();
    report.step("close", !shown, &format!("on the screen: {shown}"));
    for _ in 0..20 {
        let again = open("Baryon again", 64, 48);
        events(again, 0.0);
        baryon_rt_window_close(again);
    }
    // The system may keep the last one or two for a while, but not all of them.
    let kept = all("Baryon again").len();
    report.step("open and close 20 times", kept < 5, &format!("{kept} kept"));
    assert!(
        report.0.is_empty(),
        "wrong on this Mac:\n{}",
        report.0.join("\n")
    );
}

/// Pictures reach the screen the right way up, at their size and in their colours.
fn pictures(report: &mut Report, window: i64, found: Found) {
    let (width, height) = (i64::from(WIDTH), i64::from(HEIGHT));
    show(window, (width, height), (0, 0), |column, row| {
        match (column < width / 2, row < height / 2) {
            (true, true) => [255, 0, 0],
            (false, true) => [0, 255, 0],
            (true, false) => [0, 0, 255],
            (false, false) => [255, 255, 255],
        }
    });
    // A patch over the corner where the four meet.
    show(window, (20, 20), (190, 140), |_, _| [0, 0, 0]);
    events(window, 0.5);
    let Some(photo) = found.photograph() else {
        report.step("photograph", false, "the system gave none");
        return;
    };
    let bar = photo.height - i64::from(HEIGHT);
    let size = format!("{} by {}, title bar {bar}", photo.width, photo.height);
    report.step(
        "photograph",
        photo.width == i64::from(WIDTH) && bar > 0,
        &size,
    );
    for (name, column, row, expected) in [
        ("top left red", 100, 75, [1.0, 0.0, 0.0]),
        ("top right green", 300, 75, [0.0, 1.0, 0.0]),
        ("bottom left blue", 100, 225, [0.0, 0.0, 1.0]),
        ("bottom right white", 300, 225, [1.0, 1.0, 1.0]),
        ("the patch black", 200, 150, [0.0, 0.0, 0.0]),
        ("beside the patch red", 187, 137, [1.0, 0.0, 0.0]),
    ] {
        let color = photo.color(column, bar + row);
        // A screen's own colours differ a little from the picture's.
        let near = color.iter().zip(expected).all(|(a, b)| (a - b).abs() < 0.2);
        report.step(name, near, &format!("{color:.2?}"));
    }
}

/// The mouse and keys, as events in the program's own queue.
fn input(report: &mut Report, window: i64, found: Found, scale: f64) {
    let height = f64::from(HEIGHT) / scale;
    let (x, y) = (50.0 / scale, 60.0 / scale);
    for (name, down, up, button) in [("left", 1, 2, 1.0), ("right", 3, 4, 3.0)] {
        found.mouse(down, x, y, height);
        found.mouse(up, x, y, height);
        let told = events(window, 0.3);
        let fits = |values: &Values| at(values, 50.0, 60.0) && values[4] == button;
        let right = has(&told, kind::PRESS, fits) && has(&told, kind::RELEASE, fits);
        report.step(&format!("{name} button"), right, &format!("{told:?}"));
    }
    found.mouse(5, x, y, height);
    let told = events(window, 0.3);
    let moved = has(&told, kind::MOVE, |values| at(values, 50.0, 60.0));
    report.step("mouse moves", moved, &format!("{told:?}"));
    for (name, key, flags, text, plain, code, typed) in [
        ("a", 0, 0, "a", "a", 97.0, true),
        ("Shift and b", 11, 1 << 17, "B", "B", 98.0, true),
        ("Command and a", 0, 1 << 20, "a", "a", 97.0, false),
        ("left arrow", 123, 0, "\u{f702}", "\u{f702}", LEFT, false),
    ] {
        found.key(key, flags, text, plain);
        let told = events(window, 0.3);
        let fits = |values: &Values| values[4] == code;
        let text = text
            .chars()
            .next()
            .map_or(0.0, |text| f64::from(u32::from(text)));
        let right = has(&told, kind::KEY_PRESS, fits)
            && has(&told, kind::KEY_RELEASE, fits)
            && has(&told, kind::TEXT, |values| values[4] == text) == typed;
        report.step(&format!("key {name}"), right, &format!("{told:?}"));
    }
}

/// The mouse, the wheel and keys as the system gets them from a person, where it allows that.
fn real_input(report: &mut Report, window: i64, found: Found, scale: f64) {
    if !system::may_send_input() {
        println!("mac window: this system does not let the test move the mouse or press keys");
        return;
    }
    let place = found.on_screen(70.0 / scale, 80.0 / scale);
    // 5 moves; the others are a press and a release of the left, the right and another button.
    system::real_mouse(5, place, 0);
    for (name, down, up, number, button) in [
        ("left", 1, 2, 0, 1.0),
        ("right", 3, 4, 1, 3.0),
        ("middle", 25, 26, 2, 2.0),
    ] {
        system::real_mouse(down, place, number);
        system::real_mouse(up, place, number);
        let told = events(window, 0.5);
        let fits = |values: &Values| at(values, 70.0, 80.0) && values[4] == button;
        let right = has(&told, kind::PRESS, fits) && has(&told, kind::RELEASE, fits);
        let found = format!("{place:?} {told:?}");
        report.step(&format!("real {name} click"), right, &found);
    }
    system::real_wheel(-2);
    let told = events(window, 0.5);
    let right = has(&told, kind::SCROLL, |values| values[3] != 0.0);
    report.step("real wheel", right, &format!("{told:?}"));
    system::real_key(0, 0);
    system::real_key(11, 1 << 17);
    let told = events(window, 0.5);
    let typed = |text: char| {
        has(&told, kind::TEXT, |values| {
            values[4] == f64::from(u32::from(text))
        })
    };
    report.step("real keys", typed('a') && typed('B'), &format!("{told:?}"));
}

/// Two windows at once: each gets its own events, whichever is asked first.
fn second_window(report: &mut Report, first: i64, scale: f64) {
    let second = open("Baryon second", 200, 100);
    let renamed = title("Zweites Fenster ✓");
    // SAFETY: the title's bytes are readable.
    unsafe { baryon_rt_window_set_title(second, &raw const renamed) };
    let Some(found) = find("Zweites Fenster ✓") else {
        report.step("title", false, "no window has the new one");
        return;
    };
    events(second, 0.5);
    events(first, 0.2);
    found.mouse(1, 10.0 / scale, 20.0 / scale, 100.0 / scale);
    found.mouse(2, 10.0 / scale, 20.0 / scale, 100.0 / scale);
    let (of_first, of_second) = (events(first, 0.3), events(second, 0.3));
    let fits = |values: &Values| at(values, 10.0, 20.0);
    let right = !has(&of_first, kind::PRESS, |_| true) && has(&of_second, kind::PRESS, fits);
    let told = format!("{of_first:?} and {of_second:?}");
    report.step("two windows", right, &told);
    baryon_rt_window_close(second);
}

/// What the clipboard holds as `kind`, 0 for text and 1 for a PNG file, or the number that says
/// why there is none.
fn pasted(window: i64, kind: i64) -> Result<Vec<u8>, i64> {
    let length = baryon_rt_window_paste(window, kind);
    let mut bytes = vec![0; usize::try_from(length).map_err(|_| length)?];
    let mut header = WindowBytes {
        data: bytes.as_mut_ptr(),
        length,
        stride: 1,
    };
    // SAFETY: the header describes the bytes above, and nothing else uses them.
    unsafe { baryon_rt_window_take(window, &raw mut header) };
    Ok(bytes)
}

/// The clipboard: a text, then a picture in its place, come back whole.
fn clipboard(report: &mut Report, window: i64) {
    let picture: Vec<u8> = (0..=250).cycle().take(3_000_001).collect();
    for (name, kind, bytes) in [
        ("text", 0, "Größe 😀".as_bytes()),
        ("picture", 1, &picture[..]),
    ] {
        let header = WindowCopied {
            data: bytes.as_ptr(),
            length: i64::try_from(bytes.len()).unwrap_or(0),
            stride: 1,
        };
        // SAFETY: the header describes the bytes above, which the call only reads.
        let copied = unsafe { baryon_rt_window_copy(window, kind, &raw const header) };
        let (found, other) = (pasted(window, kind), pasted(window, 1 - kind));
        let right = copied == 1 && found.as_deref() == Ok(bytes) && other == Err(-1);
        let found = found.map(|found| found.len());
        let told = format!("{copied} {found:?} {other:?}");
        report.step(&format!("clipboard, a {name}"), right, &told);
    }
}

/// Files dropped on the window come with their names whole, and words that are dropped do not.
fn files(report: &mut Report, window: i64, found: Found, scale: f64) {
    let (would, took) = found.drop_files(&["/tmp/M 31 é.png", "/tmp/b%.png"]);
    let told = events(window, 0.3);
    let place = f64::from(HEIGHT) - 40.0 * scale;
    let (names, again) = (pasted(window, 2), pasted(window, 2));
    // The system may take an accent apart, which names the same file.
    let text = String::from_utf8_lossy(names.as_deref().unwrap_or_default()).into_owned();
    let whole = [
        "/tmp/M 31 é.png\0/tmp/b%.png\0",
        "/tmp/M 31 e\u{301}.png\0/tmp/b%.png\0",
    ];
    let right = (would, took, again) == (1, true, Err(-1))
        && has(&told, kind::DROP, |values| at(values, 30.0 * scale, place))
        && whole.contains(&&*text);
    report.step("files", right, &format!("{would} {took} {text:?} {told:?}"));
    let words = found.drop_files(&[]);
    let told = events(window, 0.3);
    let right = words == (0, false) && !has(&told, kind::DROP, |_| true);
    report.step("words are no files", right, &format!("{words:?} {told:?}"));
}

/// A new size and the close button.
fn size_and_close(report: &mut Report, window: i64, found: Found, scale: f64) {
    found.resize(320.0 / scale, 200.0 / scale);
    let told = events(window, 0.5);
    let right = has(&told, kind::RESIZE, |values| {
        values[2] == 320.0 && values[3] == 200.0
    });
    report.step("a new size", right, &format!("{told:?}"));
    found.click_close();
    let told = events(window, 0.5);
    let stays = find("Baryon first").is_some();
    let right = has(&told, kind::CLOSE, |_| true) && stays;
    report.step(
        "the close button",
        right,
        &format!("open: {stays}, {told:?}"),
    );
}

/// A thread other than the first opens nothing and touches nothing.
fn other_threads(report: &mut Report, window: i64) {
    let opened = std::thread::spawn(move || {
        baryon_rt_window_close(window);
        open("Baryon thread", 64, 48)
    });
    let opened = opened.join().unwrap_or(0);
    let right = opened == -5 && find("Baryon first").is_some();
    report.step("another thread", right, &opened.to_string());
}
