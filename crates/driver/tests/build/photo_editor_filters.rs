//! The filters of the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.81 and
//! 4.8.97): the panel in which a person tries one, and the small stand-in for a large picture.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

/// The paper of the chart that Levels and Curves show.
const CHART: [u8; 3] = [250, 250, 250];

/// The colour of a guide.
const GUIDE: [u8; 3] = [0x2E, 0x9B, 0xFF];

/// `main` with the files of the example that try a filter without a window.
fn with_filters(main: &'static str) -> Vec<(&'static str, &'static str)> {
    let needed = [
        "filters.byn",
        "listing.byn",
        "making.byn",
        "picking.byn",
        "stand_in.byn",
        "trial.byn",
    ];
    let files = EDITOR.iter().filter(|(name, _)| needed.contains(name));
    std::iter::once(("main.byn", main))
        .chain(files.copied())
        .collect()
}

/// The example editor shows what a filter does while its settings change. Escape puts the layer
/// back, Enter keeps it as one step, and a layer without anything on it is left alone.
#[test]
fn the_example_photo_editor_tries_a_filter() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-filter", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let yellow = [255, 208, 96];
    // Colours begins with Levels, and that with the slider Black: at its end, where White is too,
    // only the red, which is full, is left.
    let red = [255, 0, 0];
    let levels = "mousemove 293 22 click 1 mousemove 293 49 click 1";
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            yellow,
        ),
        (levels, yellow),
        ("mousemove 150 258 click 1 key End", red),
        ("key Home", yellow),
        ("key End", red),
        ("key Escape", yellow),
        (levels, yellow),
        ("mousemove 150 258 click 1 key End", red),
        ("key Return", red),
        ("key ctrl+z", yellow),
        ("key ctrl+y", red),
        ("key ctrl+z", yellow),
        // Curves: the middle of the curve pulled to the bottom takes most of the blue away.
        (
            "mousemove 293 22 click 1 mousemove 293 49 click 1 \
             mousemove 150 58 click 1 mousemove 150 109 click 1",
            yellow,
        ),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, place, [expected])?;
        assert_eq!(found, [expected], "after {action}");
        if action.contains("mousemove 293 22") {
            // The picture looks the same with the panel, so wait for the panel's chart itself.
            assert_eq!(wait_for(&screen, [(60, 126)], [CHART])?, [CHART]);
        }
    }
    screen.act("mousemove 170 278 mousedown 1 mousemove 170 426 mouseup 1")?;
    let mut bent = screen.colors(place)?[0];
    for _ in 0..500 {
        if bent[2] < 20 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        bent = screen.colors(place)?[0];
    }
    screen.act("key Return key ctrl+z")?;
    let back = wait_for(&screen, place, [yellow])?;
    running.kill()?;
    running.wait()?;
    assert!(bent[0] > 250 && bent[2] < 20, "{bent:?}");
    assert_eq!(back, [yellow]);
    Ok(())
}

/// Every filter of the example takes each of its settings at either end, and all of them together.
#[test]
fn the_example_photo_editor_takes_every_setting() -> io::Result<()> {
    let main = r#"
from filters import Filter, parts_of, settings_of
from images import Image
from trial import Trial


def main() -> Raises[None, RuntimeError | ValueError]:
    layer = Image.new("RGBA", (20, 20), "orange")
    layer.line([(0, 0), (19, 12)], "navy", width=3)
    tried = 0
    for number in range(62):
        filter = Filter(number)
        settings = settings_of(filter)
        parts = max(len(parts_of(filter)), 1)
        count = len(settings) * parts
        for ends in range(1 << min(count, 9)):
            trial = Trial.begin(filter, layer)
            for k in range(count):
                is_high = (ends >> (k % 9)) & 1 == 1
                low, high = settings[k % len(settings)].low, settings[k % len(settings)].high
                trial.values[k] = high if is_high else low
            tried += 1 if trial.made().size == layer.size else 0
    print(tried)
"#;
    let directory = package("photo-filters", &with_filters(main))?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1380\n");
    Ok(())
}

/// The stand-in for a large picture shows what the whole one does, drawn as small, with other layers
/// and a selection, near or outside: at a quarter of its size and at its own.
#[test]
fn the_example_photo_editor_s_stand_in_is_like_the_whole() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_stand_in.byn");
    let directory = package("photo-stand-in", &with_filters(main))?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let mut expected = vec!["True".to_owned()];
    for filter in ["LEVELS", "HUE_AND_SATURATION", "BLUR"] {
        for selected in 0..3 {
            expected.push(format!("{filter} {selected} True True"));
        }
    }
    for follows in ["True", "False"] {
        expected.push(format!("pattern {follows} True True True"));
    }
    expected.push("mask True True".to_owned());
    let printed = String::from_utf8_lossy(&output.stdout);
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
    Ok(())
}

/// A blur that takes seconds for a large picture shows on a small one alone, and comes to the whole
/// with Keep.
#[test]
fn the_example_photo_editor_waits_with_a_slow_filter() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-slow", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    screen.act("mousemove 118 22 click 1 mousemove 118 337 click 1")?;
    wait_for(&screen, [(500, 300)], [BACKGROUND])?;
    screen
        .act("mousemove 140 58 click 1 key ctrl+a key 2 key 4 key 0 key 0 key Return sleep 0.5")?;
    // The chosen tool, whose list comes back with the larger picture.
    wait_for(&screen, [(60, 221)], [[38, 102, 204]])?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    let yellow = [255, 208, 96];
    assert_eq!(wait_for(&screen, [(590, 300)], [yellow])?, [yellow]);
    // Beyond the end of the stroke, where only a blur along it brings some yellow.
    let place = [(608, 300)];
    let night = screen.colors(place)?;
    // The numbers above the picture, which go on counting its own columns.
    let ruler: [(usize, usize); 60] = std::array::from_fn(|k| (400 + 3 * k, 14));
    let numbers = screen.colors(ruler)?;
    // Filter, Blur, and there Motion blur, whose length is pulled to the end.
    screen.act("mousemove 293 22 click 1 mousemove 293 73 click 1 sleep 0.5")?;
    screen.act("mousemove 150 58 click 1 mousemove 150 133 click 1 sleep 0.5")?;
    screen.act("mousemove 150 94 mousedown 1 mousemove 260 94 mouseup 1")?;
    let mut small = night;
    for _ in 0..200 {
        small = screen.colors(place)?;
        if small[0][0] > night[0][0] + 20 {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(small[0][0] > night[0][0] + 20, "{small:?} {night:?}");
    assert_eq!(screen.colors(ruler)?, numbers);
    screen.act("key Return")?;
    // The menus are back once the whole picture has changed: a second here, and half a minute in a
    // debug build on a busy machine.
    let (menu, face) = ([(293, 14)], [[224, 226, 231]]);
    for _ in 0..12 {
        if wait_for(&screen, menu, face)? == face {
            break;
        }
    }
    assert_eq!(screen.colors(menu)?, face);
    let whole = screen.colors(place)?;
    for channel in 0..3 {
        assert!(
            whole[0][channel].abs_diff(small[0][channel]) <= 12,
            "{whole:?} {small:?}"
        );
    }
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, place, night)?, night);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// In a picture of twice the size, a filter's slider shows what it does while the button is still
/// down, with the guides in their places, and Keep makes the whole picture so.
#[test]
fn the_example_photo_editor_follows_a_slider_on_a_large_picture() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-large", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let yellow = [255, 208, 96];
    let red = [255, 0, 0];
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            yellow,
        ),
        // Edit, Scale, to twice the width, which the height follows.
        (
            "mousemove 118 22 click 1 mousemove 118 337 click 1",
            BACKGROUND,
        ),
        (
            "mousemove 140 58 click 1 key ctrl+a key 2 key 4 key 0 key 0 \
             key Return",
            yellow,
        ),
        // A guide out of the ruler above.
        (
            "mousemove 600 15 mousedown 1 mousemove 600 200 mousemove 600 400 mouseup 1",
            yellow,
        ),
        // Filter, Colours with Levels, and its slider Black pulled to the end and held there.
        ("mousemove 293 22 click 1 mousemove 293 49 click 1", yellow),
        ("mousemove 150 258 mousedown 1 mousemove 260 258", red),
        ("mousemove 60 258", yellow),
        ("mousemove 260 258", red),
        ("mouseup 1", red),
        ("key Return", red),
        ("key ctrl+z", yellow),
        ("key ctrl+y", red),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, place, [expected])?;
        assert_eq!(found, [expected], "after {action}");
        if action.contains("mousemove 293 22") {
            // The picture looks the same with the panel, so wait for the panel's chart itself.
            assert_eq!(wait_for(&screen, [(60, 126)], [CHART])?, [CHART]);
        }
        if action.starts_with("mousemove 600 15") {
            assert_eq!(wait_for(&screen, [(500, 399)], [GUIDE])?, [GUIDE]);
        }
        if action.contains("mousedown 1 mousemove 260") {
            assert_eq!(
                screen.colors([(500, 399)])?,
                [GUIDE],
                "on the small picture"
            );
        }
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
