//! The tips and the brush files in the window of the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.134).

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A brush file in GIMP's format GBR: a square of 21 pixels with a hole of 11 in its middle, whose
/// marks lie three times its width apart.
fn ring() -> Vec<u8> {
    let name = b"ring\0";
    let header = 28 + u32::try_from(name.len()).unwrap_or(0);
    let mut data: Vec<u8> = [header, 2, 21, 21, 1, 0x4749_4D50, 300]
        .iter()
        .flat_map(|number| number.to_be_bytes())
        .collect();
    data.extend(name);
    for place in 0..21 * 21 {
        let (row, column) = (place / 21, place % 21);
        let is_hole = (5..16).contains(&row) && (5..16).contains(&column);
        data.push(if is_hole { 0 } else { 255 });
    }
    data
}

/// The list Tip opens a brush file, and Paint and Erase then leave its marks, larger ones once Brush
/// says so. A file that is no brush changes nothing.
#[test]
fn the_example_photo_editor_paints_with_a_brush_file() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-brushes", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    std::fs::write(directory.join("ring.gbr"), ring())?;
    std::fs::write(directory.join("none.gbr"), b"no brush")?;
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [
        (414, 300),
        (420, 300),
        (435, 300),
        (452, 300),
        (410, 390),
        (420, 390),
    ];
    let sky = first_colors(&screen, places)?;
    // The list opens a dialog, which covers the picture.
    let white = [255; 3];
    for file in ["none.gbr", "ring.gbr"] {
        screen.act("mousemove 150 186 click 1 mousemove 110 309 click 1")?;
        wait_for(&screen, [places[5]], [white])?;
        screen.act(&format!("type {file}"))?;
        screen.act("key Return")?;
        wait_for(&screen, [places[5]], [sky[5]])?;
    }
    let stroke = [255, 208, 96];
    // Marks with holes, three times their width apart.
    screen.act("mousemove 420 300 mousedown 1 mousemove 520 300 mouseup 1")?;
    let marks = [stroke, sky[1], sky[2], stroke, sky[4], sky[5]];
    wait_for(&screen, places, marks)?;
    // More than twice as large.
    screen.act("mousemove 130 58 click 1 mousemove 420 390 click 1")?;
    let larger = [stroke, sky[1], sky[2], stroke, stroke, sky[5]];
    wait_for(&screen, places, larger)?;
    // Erase takes the same shape away, and one step of Undo brings it back.
    screen.act("mousemove 46 245 click 1 mousemove 420 390 click 1")?;
    wait_for(&screen, places, marks)?;
    screen.act("key ctrl+z")?;
    let ended = wait_for(&screen, places, larger)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(ended, larger);
    Ok(())
}

/// The outline of the brush follows the mouse and is as large as the marks. The keys `[` and `]`
/// change its size.
#[test]
fn the_example_photo_editor_shows_how_large_its_brush_is() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-outline", EDITOR)?;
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
    let places = [(420, 300), (415, 300), (412, 300), (408, 300)];
    let sky = first_colors(&screen, places)?;
    // The light line in the middle of the rim, not quite white where it is slanted.
    let (small, large) = ([0xF8; 3], [0xF0, 0xF0, 0xF1]);
    screen.act("mousemove 420 300")?;
    wait_for(&screen, places, [sky[0], small, sky[2], sky[3]])?;
    screen.act("type ]]]]]")?;
    wait_for(&screen, places, [sky[0], sky[1], sky[2], large])?;
    // A dot fills it, under the outline and without it.
    let stroke = [255, 208, 96];
    screen.act("click 1")?;
    wait_for(&screen, places, [stroke, stroke, stroke, large])?;
    screen.act("mousemove 500 400")?;
    wait_for(&screen, [places[1]], [stroke])?;
    screen.act("type [[[[[")?;
    screen.act("mousemove 420 300")?;
    let ended = wait_for(&screen, [places[1]], [small])?;
    running.kill()?;
    running.wait()?;
    assert_eq!(ended, [small]);
    Ok(())
}

/// The nib of a pen is flat and leans to the right, and Retouch works in the shape of a square tip.
#[test]
fn the_example_photo_editor_has_a_nib_and_tips_for_retouch() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-nib", EDITOR)?;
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
    // The middle of a dot, up to the right in it, and up to the left beside it.
    let nib = [(450, 300), (458, 292), (442, 292)];
    let night = first_colors(&screen, nib)?;
    let yellow = [255, 208, 96];
    // Tip, Nib, and a wide brush.
    screen.act("mousemove 150 186 click 1 mousemove 110 285 click 1 mousemove 150 58 click 1")?;
    screen.act("mousemove 450 300 click 1 mousemove 600 450")?;
    let dot = [yellow, yellow, night[2]];
    assert_eq!(wait_for(&screen, nib, dot)?, dot);
    // A round dot, on which Retouch makes a smaller square lighter.
    let square = [(500, 390), (508, 382), (500, 376)];
    let round = [yellow; 3];
    screen.act("mousemove 150 186 click 1 mousemove 110 213 click 1 mousemove 190 58 click 1")?;
    screen.act("mousemove 500 390 click 1 mousemove 600 450")?;
    assert_eq!(wait_for(&screen, square, round)?, round);
    screen.act("mousemove 60 365 click 1 sleep 0.3 mousemove 130 129 click 1")?;
    screen.act("mousemove 130 224 click 1 sleep 0.3 mousemove 110 58 click 1")?;
    screen.act("mousemove 150 202 click 1 mousemove 110 253 click 1")?;
    screen.act("mousemove 500 390 click 1 mousemove 600 450")?;
    let lighter = [255, 242, 113];
    let corner = [lighter, lighter, yellow];
    let found = wait_for(&screen, square, corner)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(found, corner);
    Ok(())
}
