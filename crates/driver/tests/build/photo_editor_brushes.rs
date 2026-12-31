//! The tips, the brush files and the brushes of one's own in the window of the example photo editor
//! (`docs/examples/photo_editor`, roadmaps 4.8.134 and 4.8.256).

use super::gui::{BACKGROUND, wait_for, wait_for_file};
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

/// The list Tip opens a brush file, and Paint and Erase then leave its marks, larger ones once
/// Brush says so. A file that is no brush changes nothing.
#[test]
fn the_example_photo_editor_paints_with_a_brush_file() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-brushes", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    std::fs::write(directory.join("ring.gbr"), ring())?;
    std::fs::write(directory.join("none.gbr"), b"no brush")?;
    let mut running = Command::new(program)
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
    let sky = screen.colors(places)?;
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
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [(420, 300), (415, 300), (412, 300), (408, 300)];
    let sky = screen.colors(places)?;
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
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The middle of a dot, up to the right in it, and up to the left beside it.
    let nib = [(450, 300), (458, 292), (442, 292)];
    let night = screen.colors(nib)?;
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

/// With Shift a click with Paint draws a straight line from the end of the last stroke, with
/// Control too a level one, and one step of Undo takes each back. The first click has
/// nothing to go from.
#[test]
fn the_example_photo_editor_draws_straight_lines() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-straight", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The first click, the middle of the slanted line, beside it, the middle of the level line,
    // and a place below its end.
    let places = [(400, 260), (460, 300), (460, 262), (460, 340), (420, 354)];
    let sky = screen.colors(places)?;
    let stroke = [255, 208, 96];
    screen.act("keydown shift mousemove 400 260 click 1 keyup shift")?;
    let begun = [stroke, sky[1], sky[2], sky[3], sky[4]];
    wait_for(&screen, places, begun)?;
    // The line shows before the click, and is gone once Shift is up and the mouse moves.
    screen.act("keydown shift mousemove 520 340 click 1 keyup shift mousemove 500 420")?;
    let slanted = [stroke, stroke, sky[2], sky[3], sky[4]];
    wait_for(&screen, places, slanted)?;
    screen.act("keydown ctrl keydown shift mousemove 420 348 click 1 keyup shift keyup ctrl")?;
    screen.act("mousemove 500 420")?;
    let level = [stroke, stroke, sky[2], stroke, sky[4]];
    let drawn = wait_for(&screen, places, level)?;
    screen.act("key ctrl+z")?;
    let ended = wait_for(&screen, places, slanted)?;
    running.kill()?;
    running.wait()?;
    assert_eq!((drawn, ended), (level, slanted));
    Ok(())
}

/// What is on the chosen layer becomes a brush, which leaves its shape in its own colours, and all
/// layers together one whose pictures take turns. Both are saved as brush files.
#[test]
fn the_example_photo_editor_keeps_a_brush_of_ones_own() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-own-brush", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In the new mark: its middle, on its two lines, and between them.
    let places = [(560, 390), (545, 390), (560, 375), (546, 376), (574, 404)];
    let sky = screen.colors(places)?;
    let stroke = [255, 208, 96];
    // A plus, 40 pixels wide.
    screen.act("mousemove 400 280 mousedown 1 mousemove 430 280 mouseup 1")?;
    screen.act("mousemove 415 265 mousedown 1 mousemove 415 295 mouseup 1")?;
    let own = [(415, 268), (402, 280)];
    wait_for(&screen, own, [stroke; 2])?;
    // Tip: the sixth row makes the brush. The other colour then changes nothing about it.
    let tip = "mousemove 150 186 click 1 mousemove 110";
    screen.act(&format!("{tip} 333 click 1 sleep 0.5"))?;
    screen.act("mousemove 560 390 key x click 1 mousemove 480 440")?;
    let plus = [stroke, stroke, stroke, sky[3], sky[4]];
    let painted = wait_for(&screen, places, plus)?;
    // The brush of all layers is the next in the list, which has one row more by then.
    let files = [
        ("own.gbr", 405, &[0, 0, 0, 2][..], 4),
        ("all.gih", 429, &b"Mine 2\n2 ncells:2 "[..], 0),
    ];
    for (name, row, start, place) in files {
        if name == "all.gih" {
            screen.act(&format!("{tip} 381 click 1 sleep 0.5"))?;
        }
        screen.act(&format!(
            "{tip} {row} click 1 sleep 0.8 key ctrl+a type {name}"
        ))?;
        screen.act("key Return")?;
        let saved = directory.join(name);
        wait_for_file(&saved);
        let file = std::fs::read(saved)?;
        assert!(file[place..].starts_with(start), "the start of {name}");
    }
    running.kill()?;
    running.wait()?;
    assert_eq!(painted, plus);
    Ok(())
}
