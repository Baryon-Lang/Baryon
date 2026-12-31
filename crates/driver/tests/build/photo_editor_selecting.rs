//! The tool Select in the window of the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.86).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A free line with Shift adds to a box, one with Control takes from both, a pull inside moves what
/// is selected, and Control and I turns it round. Fill shows each time what is selected.
#[test]
fn the_example_photo_editor_joins_selections() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-selecting", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In the box, in the triangle beside it, and in the triangle once it is moved.
    let places = [(420, 270), (600, 330), (600, 430)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    let steps = [
        (
            "mousemove 400 250 mousedown 1 mousemove 500 350 mouseup 1",
            [yellow, night[1], night[2]],
        ),
        // Shape: Free line.
        (
            "mousemove 100 58 click 1 mousemove 100 133 click 1 keydown shift \
             mousemove 480 300 mousedown 1 mousemove 620 300 mousemove 620 400 mouseup 1 \
             keyup shift",
            [yellow, yellow, night[2]],
        ),
        (
            "keydown ctrl mousemove 390 240 mousedown 1 mousemove 440 240 mousemove 440 360 \
             mousemove 390 360 mouseup 1 keyup ctrl",
            [night[0], yellow, night[2]],
        ),
        (
            "mousemove 600 330 mousedown 1 mousemove 600 360 mousemove 600 390 mouseup 1",
            [night[0], night[1], yellow],
        ),
        ("key ctrl+i", [yellow, yellow, night[2]]),
        // Nothing selected is everything.
        ("mousemove 420 270 click 1", [yellow; 3]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        // Edit, Fill.
        screen.act("mousemove 118 22 click 1 mousemove 118 169 click 1")?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
        screen.act("key ctrl+z")?;
        assert_eq!(wait_for(&screen, places, night)?, night, "taken back");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The example editor selects by colour with one click, cuts the picture to what is selected, and
/// takes that back.
#[test]
fn the_example_photo_editor_crops_to_a_colour() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-crop", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    let places = [(500, 300), (500, 400)];
    let yellow = [255, 208, 96];
    let around = screen.colors([(500, 30)])?[0];
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    let painted = wait_for(&screen, places, [yellow, [19, 30, 78]])?;
    // Select the stroke, and cut to it: what is left lies in the middle of the grey.
    // The tool Select, its shape One colour, and Edit, Crop to selection.
    screen.act("mousemove 100 269 click 1 mousemove 100 58 click 1 mousemove 100 157 click 1")?;
    screen.act("mousemove 500 300 click 1")?;
    screen.act("mousemove 118 22 click 1 mousemove 118 217 click 1")?;
    let cut = wait_for(&screen, [(500, 300), (620, 360)], [around, yellow])?;
    screen.act("key ctrl+z")?;
    let back = wait_for(&screen, places, painted)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(painted[0], yellow);
    assert_eq!(cut, [around, yellow]);
    assert_eq!(back, painted);
    Ok(())
}

/// What is selected is kept by a name, another takes its place, and the menu brings the first back.
#[test]
fn the_example_photo_editor_keeps_a_selection() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-kept", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let places = [(520, 250), (430, 400)];
    let [first, second] = screen.colors(places)?;
    let yellow = [255, 208, 96];
    let fill = "mousemove 118 22 click 1 mousemove 118 169 click 1";
    screen.act("key r mousemove 480 200 mousedown 1 mousemove 560 300 mouseup 1")?;
    screen.act("mousemove 240 94 click 1 mousemove 240 121 click 1")?;
    screen.act("mousemove 420 350 mousedown 1 mousemove 440 420 mouseup 1")?;
    let steps = [
        (fill, [first, yellow]),
        ("key ctrl+z", [first, second]),
        (
            "mousemove 240 94 click 1 mousemove 240 145 click 1",
            [first, second],
        ),
        (fill, [yellow, second]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A box of a fixed shape is as large as fits into the pull, from where it began, and stands
/// upright when the pull goes further down than across.
#[test]
fn the_example_photo_editor_selects_fixed_shapes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-shapes", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In the square, beside it, in the upright box, and below that.
    let places = [(430, 280), (520, 280), (530, 400), (530, 445)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    let square = [yellow, night[1], night[2], night[3]];
    let steps = [
        // Shape: Square, the last one, and then Box 3 to 2.
        (
            "mousemove 100 58 click 1 mousemove 100 253 click 1 \
             mousemove 400 250 mousedown 1 mousemove 600 310 mouseup 1",
            square,
        ),
        (
            "mousemove 100 58 click 1 mousemove 100 181 click 1 \
             mousemove 500 330 mousedown 1 mousemove 560 460 mouseup 1",
            [yellow, night[1], yellow, night[3]],
        ),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        // Edit, Fill.
        screen.act("mousemove 118 22 click 1 mousemove 118 169 click 1")?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// Shift and Q takes up a brush that selects what it goes over, one stroke after another, and with
/// Control takes it away. The key "]" makes it wider.
#[test]
fn the_example_photo_editor_selects_with_a_brush() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-select-brush", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // On the first stroke, at its end, beside it, on the second stroke, and on a click.
    let places = [(450, 250), (500, 250), (450, 280), (450, 330), (580, 300)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    screen.act("key shift+q key bracketright key bracketright key bracketright")?;
    let steps = [
        (
            "mousemove 400 250 mousedown 1 mousemove 460 250 mousemove 520 250 mouseup 1",
            [yellow, yellow, night[2], night[3], night[4]],
        ),
        (
            "mousemove 400 330 mousedown 1 mousemove 460 330 mousemove 520 330 mouseup 1 \
             mousemove 580 300 click 1",
            [yellow, yellow, night[2], yellow, yellow],
        ),
        (
            "keydown ctrl mousemove 500 230 mousedown 1 mousemove 500 250 mousemove 500 270 \
             mouseup 1 keyup ctrl",
            [yellow, night[1], night[2], yellow, yellow],
        ),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        // Edit, Fill, with the mouse away from the picture.
        screen.act("mousemove 118 22 click 1 mousemove 118 169 click 1")?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
        screen.act("key ctrl+z")?;
        assert_eq!(wait_for(&screen, places, night)?, night, "taken back");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
