//! The example photo editor (`docs/examples/photo_editor`, roadmap 4.6.10.2, 4.6.10.5,
//! 4.6.10.6, 4.6.10.9, 4.8.75, 4.8.78, 4.8.79, 4.8.82 and 4.8.83), used by mouse and keyboard on
//! a screen of the test's own, as `window.rs` makes one.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;
use std::time::Duration;

/// The example's files.
pub(super) const EDITOR: &[(&str, &str)] = &[
    (
        "main.byn",
        include_str!("../../../../docs/examples/photo_editor/main.byn"),
    ),
    (
        "exchange.byn",
        include_str!("../../../../docs/examples/photo_editor/exchange.byn"),
    ),
    (
        "export.byn",
        include_str!("../../../../docs/examples/photo_editor/export.byn"),
    ),
    (
        "filling.byn",
        include_str!("../../../../docs/examples/photo_editor/filling.byn"),
    ),
    (
        "filters.byn",
        include_str!("../../../../docs/examples/photo_editor/filters.byn"),
    ),
    (
        "handles.byn",
        include_str!("../../../../docs/examples/photo_editor/handles.byn"),
    ),
    (
        "retouch.byn",
        include_str!("../../../../docs/examples/photo_editor/retouch.byn"),
    ),
    (
        "selecting.byn",
        include_str!("../../../../docs/examples/photo_editor/selecting.byn"),
    ),
    (
        "stand_in.byn",
        include_str!("../../../../docs/examples/photo_editor/stand_in.byn"),
    ),
    (
        "writing.byn",
        include_str!("../../../../docs/examples/photo_editor/writing.byn"),
    ),
    (
        "arranging.byn",
        include_str!("../../../../docs/examples/photo_editor/arranging.byn"),
    ),
    (
        "listing.byn",
        include_str!("../../../../docs/examples/photo_editor/listing.byn"),
    ),
    (
        "leaving.byn",
        include_str!("../../../../docs/examples/photo_editor/leaving.byn"),
    ),
    (
        "lining.byn",
        include_str!("../../../../docs/examples/photo_editor/lining.byn"),
    ),
    (
        "pictures.byn",
        include_str!("../../../../docs/examples/photo_editor/pictures.byn"),
    ),
    (
        "tools.byn",
        include_str!("../../../../docs/examples/photo_editor/tools.byn"),
    ),
    (
        "colors.byn",
        include_str!("../../../../docs/examples/photo_editor/colors.byn"),
    ),
    (
        "brushes.byn",
        include_str!("../../../../docs/examples/photo_editor/brushes.byn"),
    ),
    (
        "effects.byn",
        include_str!("../../../../docs/examples/photo_editor/effects.byn"),
    ),
    (
        "adjusting.byn",
        include_str!("../../../../docs/examples/photo_editor/adjusting.byn"),
    ),
    (
        "sizing.byn",
        include_str!("../../../../docs/examples/photo_editor/sizing.byn"),
    ),
    (
        "straighten.byn",
        include_str!("../../../../docs/examples/photo_editor/straighten.byn"),
    ),
    (
        "tracing.byn",
        include_str!("../../../../docs/examples/photo_editor/tracing.byn"),
    ),
    (
        "dropping.byn",
        include_str!("../../../../docs/examples/photo_editor/dropping.byn"),
    ),
    (
        "counting.byn",
        include_str!("../../../../docs/examples/photo_editor/counting.byn"),
    ),
    (
        "making.byn",
        include_str!("../../../../docs/examples/photo_editor/making.byn"),
    ),
    (
        "trial.byn",
        include_str!("../../../../docs/examples/photo_editor/trial.byn"),
    ),
    (
        "cage.byn",
        include_str!("../../../../docs/examples/photo_editor/cage.byn"),
    ),
    (
        "pulling.byn",
        include_str!("../../../../docs/examples/photo_editor/pulling.byn"),
    ),
    (
        "staying.byn",
        include_str!("../../../../docs/examples/photo_editor/staying.byn"),
    ),
    (
        "gimps.byn",
        include_str!("../../../../docs/examples/photo_editor/gimps.byn"),
    ),
    (
        "captions.byn",
        include_str!("../../../../docs/examples/photo_editor/captions.byn"),
    ),
    (
        "printing.byn",
        include_str!("../../../../docs/examples/photo_editor/printing.byn"),
    ),
    (
        "squares.byn",
        include_str!("../../../../docs/examples/photo_editor/squares.byn"),
    ),
    (
        "fitting.byn",
        include_str!("../../../../docs/examples/photo_editor/fitting.byn"),
    ),
    (
        "picking.byn",
        include_str!("../../../../docs/examples/photo_editor/picking.byn"),
    ),
    (
        "panels.byn",
        include_str!("../../../../docs/examples/photo_editor/panels.byn"),
    ),
    (
        "presets.byn",
        include_str!("../../../../docs/examples/photo_editor/presets.byn"),
    ),
    (
        "split.byn",
        include_str!("../../../../docs/examples/photo_editor/split.byn"),
    ),
    (
        "lettering.byn",
        include_str!("../../../../docs/examples/photo_editor/lettering.byn"),
    ),
    (
        "live.byn",
        include_str!("../../../../docs/examples/photo_editor/live.byn"),
    ),
    (
        "recent.byn",
        include_str!("../../../../docs/examples/photo_editor/recent.byn"),
    ),
    (
        "pieces.byn",
        include_str!("../../../../docs/examples/photo_editor/pieces.byn"),
    ),
    (
        "notes.byn",
        include_str!("../../../../docs/examples/photo_editor/notes.byn"),
    ),
    (
        "keeping.byn",
        include_str!("../../../../docs/examples/photo_editor/keeping.byn"),
    ),
];

/// The files of the editor that `pictures.byn` needs, and itself.
pub(super) const PICTURES: [&str; 6] = [
    "pictures.byn",
    "squares.byn",
    "keeping.byn",
    "notes.byn",
    "pieces.byn",
    "recent.byn",
];

/// A stroke that something interrupts: the keyboard, a new size, another window or a dialog. The
/// example editor goes on, draws no line to a corner, and holds no brush that no button holds.
#[test]
fn the_example_photo_editor_survives_interrupted_strokes() -> io::Result<()> {
    let (directory, program) = build_files("gui-interrupted", EDITOR)?;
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
    // Tab to the slider and change it, change the window's size, and give the keyboard away.
    screen
        .act("mousemove 500 400 mousedown 1 key Tab key Tab key Tab key Tab key Tab key Right")?;
    screen.act("search --name Baryon windowsize 1100 718")?;
    // A program that is stopped gets all of it at once, as a slow one does.
    let identifier = running.id().to_string();
    let signal = |name: &str| Command::new("kill").args([name, &identifier]).status();
    signal("-STOP")?;
    screen.act("windowfocus 1 sleep 0.2 mousemove 600 400 sleep 0.2 mouseup 1")?;
    signal("-CONT")?;
    screen.act("search --name Baryon windowfocus --sync")?;
    let places = [(500, 400), (600, 400), (400, 250)];
    let stroke = [255, 208, 96];
    let sky = |colors: [[u8; 3]; 3]| colors[1] != stroke && colors[2] != stroke;
    // A dot that shows has everything before it behind it.
    screen.act("mousemove 620 250 click 1")?;
    wait_for(&screen, [(620, 250)], [stroke])?;
    let interrupted = screen.colors(places)?;
    // Escape leaves the dialog, after the button came up in it.
    screen.act("mousemove 500 450 mousedown 1 key ctrl+s mouseup 1 key Escape")?;
    screen.act("mousemove 600 450 mousemove 600 400 mousemove 620 300 click 1")?;
    // Escape and the click may come in one turn, which shows the dialog once more, dot and all, so
    // the stroke that lay behind the dialog must show too.
    wait_for(&screen, [(620, 300), places[0]], [stroke; 2])?;
    let after = screen.colors(places)?;
    // The same with the picture saved and opened again.
    screen.act("key ctrl+s key Return sleep 0.5 key Return sleep 0.5")?;
    screen.act("mousemove 500 400 mousedown 1 key ctrl+o mouseup 1 type picture.png")?;
    screen.act("key Return mousemove 520 400 sleep 0.5")?;
    let ended = running.try_wait()?;
    running.kill()?;
    running.wait()?;
    assert_eq!(ended, None);
    assert_eq!((interrupted[0], after[0]), (stroke, stroke));
    assert!(sky(interrupted), "{interrupted:?}");
    assert!(sky(after), "{after:?}");
    Ok(())
}

/// The example editor paints, takes a stroke back, saves 16 bits a colour under a name typed in its
/// dialog, and opens the file again.
#[test]
fn the_example_photo_editor_paints_and_saves() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-editor", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 500 300 mouseup 1")?;
    screen.act("mousemove 400 350 mousedown 1 mousemove 500 350 mouseup 1 key ctrl+z")?;
    // The last row of the Edit menu gives colours 16 bits.
    screen.act("mousemove 118 22 click 1 mousemove 118 409 click 1")?;
    screen.act("key ctrl+s key Home key 7 key Return sleep 0.5 key Return")?;
    let saved = directory.join("7picture.png");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    // Open it: the first stroke is part of the picture now, so there is no stroke to take back.
    screen.act("key ctrl+o type 7picture.png")?;
    screen.act("key Return key ctrl+z")?;
    screen.act("mousemove 400 400 mousedown 1 mousemove 500 400 mouseup 1")?;
    let places = [(450, 400), (450, 300), (450, 350)];
    let expected = [[255, 208, 96], [255, 208, 96], [17, 27, 72]];
    let colors = wait_for(&screen, places, expected)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(std::fs::read(saved)?[24], 16, "bits of a sample");
    assert_eq!(colors, expected);
    Ok(())
}

/// The example editor makes a stroke again that was taken back, takes a layer and then a group out
/// and puts them in again, swaps two layers, and finds both of them in the file it saved.
#[test]
fn the_example_photo_editor_keeps_its_layers() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-layers", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    let place = [(450, 300)];
    let stroke = [[255, 208, 96]];
    let sky = [[15, 24, 65]];
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 500 300 mouseup 1",
            stroke,
        ),
        ("key ctrl+z", sky),
        ("key ctrl+y", stroke),
        // Delete, and then the stroke's layer below the sky's.
        ("mousemove 204 22 click 1 mousemove 204 97 click 1", sky),
        ("key ctrl+z", stroke),
        // A group around the stroke goes with what it holds, and both come back.
        (
            "mousemove 204 22 click 1 mousemove 204 337 click 1 \
             mousemove 204 22 click 1 mousemove 204 97 click 1",
            sky,
        ),
        ("key ctrl+z", stroke),
        ("key ctrl+z", stroke),
        // Merge down leaves one layer, which Delete then leaves too.
        ("mousemove 204 22 click 1 mousemove 204 289 click 1", stroke),
        ("mousemove 204 22 click 1 mousemove 204 97 click 1", stroke),
        ("key ctrl+z", stroke),
        ("mousemove 204 22 click 1 mousemove 204 145 click 1", sky),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        assert_eq!(wait_for(&screen, place, expected)?, expected, "{action}");
    }
    screen.act("key ctrl+s key End key BackSpace key BackSpace key BackSpace type xcf")?;
    screen.act("key Return")?;
    let saved = directory.join("picture.xcf");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    // In the opened file the sky lies on top and is chosen, and there is nothing to take back.
    screen.act("key ctrl+o type picture.xcf")?;
    screen.act("key Return key ctrl+z")?;
    screen.act("mousemove 204 22 click 1 mousemove 204 145 click 1")?;
    let opened = wait_for(&screen, place, stroke)?;
    running.kill()?;
    running.wait()?;
    assert!(saved.exists());
    assert_eq!(opened, stroke);
    Ok(())
}

/// The example editor paints, fills, erases and clears only what is selected, takes a colour from
/// the palette and from the picture.
#[test]
fn the_example_photo_editor_changes_what_is_selected() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-selected", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    // One place in the box that is selected, one outside it, and the chosen colour's square.
    let places = [(500, 300), (600, 300), (272, 124)];
    let yellow = [255, 208, 96];
    let black = [0, 0, 0];
    let sky = [15, 24, 65];
    let steps = [
        // Select a box, then paint across its right side.
        (
            "mousemove 100 269 click 1 mousemove 450 250 mousedown 1 mousemove 550 350 mouseup 1",
            [sky, sky, yellow],
        ),
        (
            "mousemove 100 221 click 1 mousemove 460 300 mousedown 1 mousemove 620 300 mouseup 1",
            [yellow, sky, yellow],
        ),
        // The palette's lower left corner is black. Fill, and take it back.
        ("mousemove 8 162 click 1", [yellow, sky, black]),
        (
            "mousemove 118 22 click 1 mousemove 118 169 click 1",
            [black, sky, black],
        ),
        ("key ctrl+z", [yellow, sky, black]),
        // Pick the stroke's colour.
        (
            "mousemove 100 293 click 1 mousemove 500 300 click 1",
            [yellow, sky, yellow],
        ),
        // Erase along the stroke, and take it back.
        (
            "mousemove 100 245 click 1 mousemove 460 300 mousedown 1 mousemove 620 300 mouseup 1",
            [sky, sky, yellow],
        ),
        ("key ctrl+z", [yellow, sky, yellow]),
        // Negative, among the colours, turns the colours of what is selected into their negatives.
        (
            "mousemove 293 22 click 1 mousemove 293 49 click 1 mousemove 150 58 click 1 \
             mousemove 150 253 click 1 key Return",
            [[0, 47, 159], sky, yellow],
        ),
        ("key ctrl+z", [yellow, sky, yellow]),
        ("key ctrl+y", [[0, 47, 159], sky, yellow]),
        ("key ctrl+z", [yellow, sky, yellow]),
        // Nothing but the box is selected, and then all but the box: Clear takes the stroke there.
        (
            "key ctrl+i mousemove 118 22 click 1 mousemove 118 193 click 1",
            [yellow, sky, yellow],
        ),
        // A click ends the selection, so the brush paints everywhere again.
        (
            "mousemove 100 269 click 1 mousemove 500 400 click 1 mousemove 100 221 click 1",
            [yellow, sky, yellow],
        ),
        (
            "mousemove 460 300 mousedown 1 mousemove 620 300 mouseup 1",
            [yellow, yellow, yellow],
        ),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        assert_eq!(
            wait_for(&screen, places, expected)?,
            expected,
            "after {action}"
        );
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The example editor pulls a layer about, and one undo takes the whole pull back.
#[test]
fn the_example_photo_editor_moves_a_layer() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-move", EDITOR)?;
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
    let places = [(500, 300), (500, 400)];
    let yellow = [255, 208, 96];
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    let painted = wait_for(&screen, places, [yellow, [19, 30, 78]])?;
    // Up and over the upper edge, and then down: nothing of the stroke is lost on the way.
    screen.act("mousemove 100 317 click 1 mousemove 500 300 mousedown 1 mousemove 500 20")?;
    screen.act("sleep 0.2 mousemove 510 400 mouseup 1")?;
    let moved = wait_for(&screen, [places[1], places[1]], [yellow; 2])?;
    let left = screen.colors([places[0]])?;
    screen.act("key ctrl+z")?;
    let back = wait_for(&screen, places, painted)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(painted[0], yellow);
    assert_eq!(moved, [yellow; 2]);
    assert_ne!(left[0], yellow);
    assert_eq!(back, painted);
    Ok(())
}

/// The example editor writes a text of a chosen size on a layer of its own where the button goes
/// down, pulls it into place with a second press, and takes back first the pull and then the text.
#[test]
fn the_example_photo_editor_writes_a_text() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-write", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In the stem of the first letter, a T, before it is pulled and after.
    let (first, second) = ((507, 340), (487, 390));
    let yellow = [255, 208, 96];
    let empty = first_colors(&screen, [first, second])?;
    // The tool, and a size in place of 48.
    screen.act("mousemove 100 341 click 1 mousemove 100 94 click 1")?;
    screen.act("key End key BackSpace key BackSpace type 300")?;
    screen.act("mousemove 450 200 click 1")?;
    let written = wait_for(&screen, [first, second], [yellow, empty[1]])?;
    screen.act("mousemove 507 330 mousedown 1 mousemove 487 360 mouseup 1")?;
    let pulled = wait_for(&screen, [first, second], [empty[0], yellow])?;
    screen.act("key ctrl+z")?;
    let back = wait_for(&screen, [first, second], written)?;
    screen.act("key ctrl+z")?;
    let gone = wait_for(&screen, [first, second], empty)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(written, [yellow, empty[1]]);
    assert_eq!(pulled, [empty[0], yellow]);
    assert_eq!(back, written);
    assert_eq!(gone, empty);
    Ok(())
}

/// What is selected is cut, and pasted on a layer of its own, which is then pulled about.
#[test]
fn the_example_photo_editor_cuts_and_pastes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-paste", EDITOR)?;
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
    // On the stroke inside the box to be selected, beside it, and below the stroke.
    let places = [(500, 300), (420, 300), (500, 360)];
    let yellow = [255, 208, 96];
    let night = first_colors(&screen, [places[0], places[2]])?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    wait_for(&screen, [places[0]], [yellow])?;
    // A tool's row in the list turns blue once it is chosen, and only then may the mouse draw.
    let steps = [
        // Select a box around the middle of the stroke, and cut it out.
        (
            269,
            "mousemove 460 280 mousedown 1 mousemove 540 320 mouseup 1 key ctrl+x",
            [night[0], yellow, night[1]],
        ),
        (269, "key ctrl+v", [yellow, yellow, night[1]]),
        // Pull what was pasted down.
        (
            317,
            "mousemove 500 300 mousedown 1 mousemove 500 360 mouseup 1",
            [night[0], yellow, yellow],
        ),
        (
            317,
            "key ctrl+z key ctrl+z key ctrl+z",
            [yellow, yellow, night[1]],
        ),
    ];
    let blue = [38, 102, 204];
    for (tool, action, expected) in steps {
        screen.act(&format!("mousemove 60 {tool} click 1"))?;
        assert_eq!(wait_for(&screen, [(240, tool)], [blue])?, [blue]);
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A mask hides what was not selected of a layer. Painted black it hides more, and deleted it shows
/// all of the layer again.
#[test]
fn the_example_photo_editor_paints_a_mask() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-mask", EDITOR)?;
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
    // Two places on the stroke, the first inside the box to be selected.
    let places = [(500, 300), (420, 300)];
    let yellow = [255, 208, 96];
    let night = first_colors(&screen, places)?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    assert_eq!(wait_for(&screen, places, [yellow; 2])?, [yellow; 2]);
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    let steps = [
        // Layer, Add mask.
        (
            "mousemove 460 280 mousedown 1 mousemove 540 320 mouseup 1 \
             mousemove 204 22 click 1 mousemove 204 169 click 1",
            [yellow, night[1]],
        ),
        // Edit, Clear, which hides what is selected.
        (
            "mousemove 118 22 click 1 mousemove 118 193 click 1",
            [night[0], night[1]],
        ),
        ("key ctrl+z", [yellow, night[1]]),
        // Layer, Turn mask off, the last row but one, and Turn mask on.
        (
            "mousemove 204 22 click 1 key Up key Up key Return",
            [yellow; 2],
        ),
        (
            "mousemove 204 22 click 1 key Up key Up key Return",
            [yellow, night[1]],
        ),
        // Layer, Delete mask.
        (
            "mousemove 204 22 click 1 mousemove 204 217 click 1",
            [yellow; 2],
        ),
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
