//! Layers that adjust colours and effects of layers in the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.140): the panels in which a person sets them.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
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
Curves
['Add layer', 'Curves']
Lower 3
2 1 2.0 False
['DROP_SHADOW', 'GRADIENT_OVERLAY']
['Fill', 'Effects', 'Effects']
copied 4 True
effects True
adjusted True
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
