//! Layers that adjust colours and effects of layers in the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.140, 4.8.167, 4.8.168 and 4.8.262): where a person
//! sets them.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// What `editor_panels.byn` prints.
const PRINTED: &str = "\
LEVELS 1 again True
CURVES 1 again True
BRIGHTNESS_AND_CONTRAST 1 again True
HUE_AND_SATURATION 1 again True
EXPOSURE 1 again True
BLACK_AND_WHITE 1 again True
ONE_COLOUR 1 again True
TWO_SHADES 1 again True
FEW_SHADES 1 again True
NEGATIVE 1 again True
the settings of this adjustment cannot be changed here 1 2
the settings of this adjustment cannot be changed here 1 2
the settings of this adjustment cannot be changed here 1 2
the settings of this adjustment cannot be changed here 1 2
Curves
['Add layer', 'Curves']
Lower 3
2 1 2.0 False
['DROP_SHADOW', 'GRADIENT_OVERLAY']
['Fill', 'Effects', 'Effects']
copied 4 True
effects True
adjusted True
mixed LOWEST 1.45
True
16
16
";

/// Every adjustment takes each setting at either end as one step, and opens again with the same
/// settings. Effects from elsewhere stay. The small picture shows what the whole one will.
#[test]
fn the_example_photo_editor_opens_its_adjustments_again() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_panels.byn");
    let mut files = vec![("main.byn", main)];
    files.extend(EDITOR.iter().filter(|(name, _)| *name != "main.byn"));
    let directory = package("photo-panels", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), PRINTED);
    Ok(())
}

/// A person turns the colours below into their opposite on a layer of its own, changes its settings
/// later, and gives a stroke an outline. Each is one step, and Escape leaves nothing behind.
#[test]
fn the_example_photo_editor_adjusts_and_outlines() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-panels", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let yellow = [255, 208, 96];
    // On the stroke and below it.
    let places = [(600, 300), (600, 312)];
    let night = screen.colors(places)?[1];
    let opposite = |color: [u8; 3]| color.map(|part| 255 - part);
    let white = [255; 3];
    let steps = [
        (
            "mousemove 500 300 mousedown 1 mousemove 700 300 mouseup 1 mousemove 900 100",
            [yellow, night],
        ),
        // The last row of Adjust, Negative. The menu is beyond the screen, so the window moves.
        (
            "search --name Baryon windowmove -- -790 -240 sleep 0.3 \
             mousemove 480 136 click 1 mousemove 500 379 click 1 sleep 0.3 \
             search --name Baryon windowmove 0 0",
            [opposite(yellow), opposite(night)],
        ),
        ("key Return", [opposite(yellow), opposite(night)]),
        ("key ctrl+z", [yellow, night]),
        // The last row of Layer: Effects, which begin with a shadow. Then the row Outline, and
        // its size.
        (
            "mousemove 200 22 click 1 mousemove 200 409 click 1 \
             mousemove 120 58 click 1 mousemove 100 130 click 1 \
             mousemove 17 94 click 1 mousemove 100 166 click 1",
            [yellow, white],
        ),
        ("key Escape", [yellow, night]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The box More shows how a layer mixes: what it lies on, so that a clear one makes a hole, whether
/// its numbers mix as in Photoshop, and at which gamma. Each is a step of its own.
#[test]
fn the_example_photo_editor_sets_how_a_layer_mixes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-mixing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Once the window has moved, on the stroke and below it.
    let places = [(165, 60), (165, 90)];
    let (yellow, night) = ([255, 208, 96], [16, 25, 67]);
    let steps = [
        // The settings are at the right of the window, past the screen's edge until it moves.
        (
            "search --name Baryon windowmove -- -485 0 sleep 0.3 \
             mousemove 315 300 mousedown 1 mousemove 575 300 mouseup 1 sleep 0.2 \
             search --name Baryon windowmove -- -785 -240",
            yellow,
        ),
        // More, then the last row of Lies on: Nothing.
        (
            "mousemove 552 100 click 1 sleep 0.2 mousemove 455 172 click 1 sleep 0.2 \
             mousemove 415 265 click 1",
            yellow,
        ),
        // Fill at 0.
        ("mousemove 347 136 click 1", [102; 3]),
        ("key ctrl+z", yellow),
        ("key ctrl+z", yellow),
        // Fill at 47: light, then as numbers, then at a gamma of 0.87, which is nearly light.
        ("mousemove 431 136 click 1", [183, 149, 81]),
        ("mousemove 324 208 click 1", [128, 110, 79]),
        ("mousemove 455 244 click 1", [191, 156, 81]),
        ("key ctrl+z", [128, 110, 79]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let expected = [expected, night];
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The boxes behind More lock a layer: with Alpha a brush colours only what is there, with Pixels
/// it does nothing, and with Place the layer cannot be pulled. The colour chosen there marks the
/// small picture.
#[test]
fn the_example_photo_editor_locks_a_layer() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-locks", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Once the window has moved, on the stroke, below it, and where it is pulled to.
    let places = [(165, 60), (165, 90), (165, 130)];
    let yellow = [255, 208, 96];
    screen.act(
        "search --name Baryon windowmove -- -485 0 sleep 0.3 \
         mousemove 315 300 mousedown 1 mousemove 575 300 mouseup 1 sleep 0.2 \
         search --name Baryon windowmove -- -785 -240 sleep 0.5",
    )?;
    let [first, below, far] = screen.colors(places)?;
    assert_eq!(first, yellow);
    let (black, white) = ([0; 3], [255; 3]);
    let down = "mousemove 165 30 mousedown 1 mousemove 165 100 mouseup 1 sleep 0.2";
    let pull = "mousemove 60 60 mousedown 1 mousemove 60 130 mouseup 1 sleep 0.2";
    let steps = [
        // More, Alpha, and a line in black across the stroke.
        (
            format!("mousemove 552 100 click 1 sleep 0.2 mousemove 514 280 click 1 key d {down}"),
            [black, below, far],
        ),
        // Pixels, and the same in white, then without it.
        (
            format!("mousemove 365 280 click 1 sleep 0.2 key x {down}"),
            [black, below, far],
        ),
        (
            format!("mousemove 365 280 click 1 sleep 0.2 {down}"),
            [white, below, far],
        ),
        // Place.
        (
            format!("mousemove 441 280 click 1 sleep 0.2 key m {pull}"),
            [white, below, far],
        ),
    ];
    for (action, expected) in steps {
        screen.act(&action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    screen.act(&format!("mousemove 441 280 click 1 sleep 0.2 {pull}"))?;
    assert_eq!(wait_for(&screen, [places[2]], [white])?, [white]);
    screen.act("mousemove 427 244 click 1 sleep 0.2 mousemove 427 289 click 1 sleep 0.2")?;
    screen.act("search --name Baryon windowmove -- -785 0")?;
    let red = [[224, 60, 50]];
    assert_eq!(wait_for(&screen, [(347, 65)], red)?, red);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The last row of Adjust asks for a table of colours, a `.cube` file, and lays it over the layers
/// below as one step.
#[test]
fn the_example_photo_editor_takes_a_look_from_a_file() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-table", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    // It halves green and lifts blue by a fifth, and leaves red as it is.
    let table = "LUT_3D_SIZE 2\n0 0 0.2\n1 0 0.2\n0 0.5 0.2\n1 0.5 0.2\n\
                 0 0 1\n1 0 1\n0 0.5 1\n1 0.5 1\n";
    fs::write(directory.join("warm.cube"), table)?;
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // On the stroke and below it, once the window has moved.
    let places = [(165, 60), (165, 90)];
    let before = [[255, 208, 96], [16, 25, 67]];
    let after = [[255, 104, 128], [16, 13, 105]];
    let white = [[255; 3]; 2]; // the list of files
    let steps = [
        (
            "search --name Baryon windowmove -- -485 0 sleep 0.3 \
             mousemove 315 300 mousedown 1 mousemove 575 300 mouseup 1 sleep 0.2 \
             search --name Baryon windowmove -- -785 -240",
            before,
        ),
        (
            "mousemove 485 136 click 1 sleep 0.3 key End sleep 0.2 key Return",
            white,
        ),
        ("type warm.cube", white),
        ("key Return", after),
        ("key ctrl+z", before),
        ("key ctrl+y", after),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
