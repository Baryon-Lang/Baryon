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

/// The example editor shows what a filter does while its settings change. Escape puts the layer
/// back, Enter keeps it as one step, and a layer without anything on it is left alone.
#[test]
fn the_example_photo_editor_tries_a_filter() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-filter", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let yellow = [255, 208, 96];
    // Levels, the first filter, whose first slider is Black: at its end, where White is too, only
    // the red, which is full, is left.
    let red = [255, 0, 0];
    let levels = "mousemove 293 22 click 1 mousemove 293 49 click 1";
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            yellow,
        ),
        (levels, yellow),
        ("mousemove 150 222 click 1 key End", red),
        ("key Home", yellow),
        ("key End", red),
        ("key Escape", yellow),
        (levels, yellow),
        ("mousemove 150 222 click 1 key End", red),
        ("key Return", red),
        ("key ctrl+z", yellow),
        ("key ctrl+y", red),
        ("key ctrl+z", yellow),
        // Curves: the middle of the curve pulled to the bottom takes most of the blue away.
        ("mousemove 293 22 click 1 mousemove 293 73 click 1", yellow),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, place, [expected])?;
        assert_eq!(found, [expected], "after {action}");
        if action.contains("mousemove 293 22") {
            // The picture looks the same with the panel, so wait for the panel's chart itself.
            assert_eq!(wait_for(&screen, [(60, 90)], [CHART])?, [CHART]);
        }
    }
    screen.act("mousemove 170 242 mousedown 1 mousemove 170 390 mouseup 1")?;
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
from filters import Filter, Trial, parts_of, settings_of
from images import Image


def main() -> Raises[None, RuntimeError | ValueError]:
    layer = Image.new("RGBA", (20, 20), "orange")
    layer.line([(0, 0), (19, 12)], "navy", width=3)
    tried = 0
    for number in range(21):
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
    let directory = package("photo-filters", &[("main.byn", main), EDITOR[4], EDITOR[8]])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1076\n");
    Ok(())
}

/// The stand-in for a large picture shows what the whole one does, drawn as small, with other layers
/// and a selection, near or outside: at a quarter of its size and at its own.
#[test]
fn the_example_photo_editor_s_stand_in_is_like_the_whole() -> io::Result<()> {
    let main = r##"
import gui
from filters import Filter, Trial
from images import Image
from images.editing import Editor
from images.layers import Blend, Effect, Pattern
from images.selections import Selection
from stand_in import StandIn, is_large


def farthest(editor: Editor, zoom: f64, x: f64, y: f64, trial: Trial) -> Raises[
    int, RuntimeError | ValueError
]:
    """The most that a colour of the stand-in differs from that of the whole picture drawn as small,
    64 pixels or more from the edge of the stand-in."""
    view = gui.view()
    view.zoom = zoom
    view.x = x
    view.y = y
    view.place = gui.Box(340.0, 8.0, 400.0, 250.0)
    stand = StandIn.of(editor, view, trial.before)
    trial.follow(stand)
    whole = Editor.from_layers([layer.copy() for layer in editor.layers], editor.size)
    whole.choose(editor.chosen)
    whole.edit_mask(editor.is_on_mask)
    whole.select(editor.selection())
    whole.replace(trial.made())
    left = round(x - stand.view.x * float(stand.step))
    top = round(y - stand.view.y * float(stand.step))
    columns, rows = stand.editor.size
    box = (left, top, left + columns * stand.step, top + rows * stand.step)
    small = Image.fromarray(whole.flat).crop(box).reduce(stand.step).to_array(u8)
    most = 0
    for row in range(64, rows - 64):
        for column in range(64, columns - 64):
            for channel in range(3):
                difference = int(small[row, column, channel])
                difference -= int(stand.editor.flat[row, column, channel])
                most = max(most, abs(difference))
    return most


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    pixels: Array[u8, 3] = Array.zeros((1000, 1600, 3), dtype=u8)
    for row in range(1000):
        for column in range(1600):
            pixels[row, column, 0] = u8(row // 4)
            pixels[row, column, 1] = u8(column // 7)
            pixels[row, column, 2] = u8(255 - (row + column) // 11)
    editor = Editor.from_image(Image.fromarray(pixels))
    editor.fill("#40a0e080")
    editor.select(Selection.ellipse(editor.size, (200, 100, 1400, 900)).feather(20.0))
    editor.add_mask()
    editor.select(None)
    editor.choose(0)
    print(is_large(editor))
    for filter in [Filter.LEVELS, Filter.HUE_AND_SATURATION, Filter.BLUR]:
        trial = Trial.begin(filter, editor.layers[0].image)
        trial.values[1 % len(trial.values)] = 30.0
        for selected in range(3):
            if selected == 1:
                editor.select(Selection.ellipse(editor.size, (500, 300, 1100, 800)))
            elif selected == 2:
                editor.select(Selection.rectangle(editor.size, (10, 10, 40, 40)))
            fitted = farthest(editor, 0.25, 0.0, 0.0, trial)
            near = farthest(editor, 1.0, 703.5, 407.25, trial)
            print(filter.name, selected, fitted <= 2, near <= 1)
        editor.select(None)
    # A pattern above keeps its place, wherever the stand-in begins. Its colours run evenly.
    tile: Array[u8, 3] = Array.zeros((64, 64, 3), dtype=u8)
    for row in range(64):
        for column in range(64):
            tile[row, column, 0] = u8(3 * abs(32 - row))
            tile[row, column, 1] = u8(3 * abs(32 - column))
            tile[row, column, 2] = 90
    for follows in [True, False]:
        pattern = Pattern(Image.fromarray(tile), offset=(9.0, 21.0), follows_layer=follows)
        editor.choose(1)
        editor.change_effects([Effect.pattern_overlay(pattern)])
        editor.choose(0)
        trial = Trial.begin(Filter.WARMTH, editor.layers[0].image)
        trial.values[0] = 60.0
        fitted = farthest(editor, 0.25, 0.0, 0.0, trial)
        half = farthest(editor, 0.5, 210.0, 330.0, trial)
        near = farthest(editor, 1.0, 703.5, 407.25, trial)
        print("pattern", follows, fitted <= 4, half <= 4, near <= 1)
    editor.choose(1)
    editor.change_effects([])
    # A filter on the mask of the upper layer.
    editor.choose(1)
    editor.edit_mask()
    trial = Trial.begin(Filter.BLUR, editor.pixels())
    fitted = farthest(editor, 0.25, 0.0, 0.0, trial)
    print("mask", fitted <= 2, farthest(editor, 1.0, 703.5, 407.25, trial) <= 1)
"##;
    let directory = package(
        "photo-stand-in",
        &[("main.byn", main), EDITOR[4], EDITOR[8]],
    )?;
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
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    screen.act("mousemove 118 22 click 1 mousemove 118 337 click 1")?;
    wait_for(&screen, [(500, 300)], [BACKGROUND])?;
    screen
        .act("mousemove 140 58 click 1 key ctrl+a key 2 key 4 key 0 key 0 key Return sleep 0.5")?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    let yellow = [255, 208, 96];
    assert_eq!(wait_for(&screen, [(590, 300)], [yellow])?, [yellow]);
    // Beyond the end of the stroke, where only a blur along it brings some yellow.
    let place = [(608, 300)];
    let night = screen.colors(place)?;
    // The numbers above the picture, which go on counting its own columns.
    let ruler: [(usize, usize); 60] = std::array::from_fn(|k| (400 + 3 * k, 14));
    let numbers = screen.colors(ruler)?;
    // Filter, Motion blur, whose length is pulled to the end.
    screen.act("mousemove 293 22 click 1 mousemove 293 457 click 1 sleep 0.5")?;
    screen.act("mousemove 150 58 mousedown 1 mousemove 260 58 mouseup 1")?;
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
    // The menus are back once the whole picture has changed.
    wait_for(&screen, [(293, 14)], [[225, 226, 232]])?;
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
/// down, and Keep makes the whole picture so.
#[test]
fn the_example_photo_editor_follows_a_slider_on_a_large_picture() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-large", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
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
        // Filter, Levels, and its slider Black pulled to the end and held there.
        ("mousemove 293 22 click 1 mousemove 293 49 click 1", yellow),
        ("mousemove 150 222 mousedown 1 mousemove 260 222", red),
        ("mousemove 60 222", yellow),
        ("mousemove 260 222", red),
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
            assert_eq!(wait_for(&screen, [(60, 90)], [CHART])?, [CHART]);
        }
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
