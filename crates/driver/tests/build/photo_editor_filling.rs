//! The tools Fill and Gradient in the window of the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.87).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A click with Fill colours a painted stroke and nothing else. A gradient runs from the chosen
/// colour to white, however often the mouse moves it is one step, and it keeps to what is selected.
#[test]
fn the_example_photo_editor_fills_and_lays_a_gradient() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-filling", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let blue = [38, 102, 204];
    // On the stroke, beside it, and where the box that is selected later does not reach.
    let places = [(450, 300), (450, 400), (600, 400)];
    let night = screen.colors(places)?;
    let (yellow, black, white) = ([255, 208, 96], [0; 3], [255; 3]);
    screen.act("mousemove 400 300 mousedown 1 mousemove 550 300 mouseup 1")?;
    let painted = [yellow, night[1], night[2]];
    assert_eq!(wait_for(&screen, places, painted)?, painted);
    // The palette's lower left corner is black. Fill the stroke with it from its other end.
    screen.act("mousemove 60 389 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 389)], [blue])?, [blue]);
    // A click beside the picture before that fills nothing.
    screen.act("mousemove 8 162 click 1 mousemove 450 80 click 1 mousemove 540 300 click 1")?;
    let filled = [black, night[1], night[2]];
    assert_eq!(wait_for(&screen, places, filled)?, filled);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, painted)?, painted);
    // A box from 400 to 500, and in it a gradient that ends before the two places.
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    screen.act("mousemove 400 250 mousedown 1 mousemove 500 420 mouseup 1")?;
    screen.act("mousemove 60 413 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 413)], [blue])?, [blue]);
    screen.act("mousemove 410 270 mousedown 1 mousemove 430 275 mousemove 440 270 mouseup 1")?;
    let laid = [white, white, night[2]];
    assert_eq!(wait_for(&screen, places, laid)?, laid);
    let start = screen.colors([(404, 350)])?;
    assert_eq!(start, [black], "before its start the first colour stays");
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, painted)?, painted, "one step");
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A part of the picture is kept as a pattern, and a click with Fill lays it side by side over all
/// that looks alike, from the picture's corner on. The colour is there again after it, and so is
/// the picture after one undo.
#[test]
fn the_example_photo_editor_fills_with_a_pattern() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-patterns", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let (blue, yellow, black) = ([38, 102, 204], [255, 208, 96], [0; 3]);
    // Where three copies of the stroke will lie, and one place between them.
    let places = [(511, 235), (454, 313), (461, 439), (500, 400)];
    let night = screen.colors(places)?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 420 310 mouseup 1")?;
    assert_eq!(wait_for(&screen, [(410, 305)], [yellow])?, [yellow]);
    // Select the stroke with a box, and take up Fill.
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    screen.act("mousemove 385 285 mousedown 1 mousemove 435 325 mouseup 1")?;
    screen.act("mousemove 60 389 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 389)], [blue])?, [blue]);
    // The second line of the list With keeps the pattern.
    screen.act("mousemove 140 186 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 210)], [blue])?, [blue]);
    screen.act("mousemove 100 234 click 1")?;
    // A click with Select ends the selection.
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    screen.act("mousemove 600 60 click 1 mousemove 60 389 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 389)], [blue])?, [blue]);
    screen.act("mousemove 500 400 click 1")?;
    let laid = wait_for(
        &screen,
        places[..3].try_into().unwrap_or_default(),
        [yellow; 3],
    )?;
    assert_eq!(laid, [yellow; 3]);
    assert_ne!(screen.colors([places[3]])?, [yellow]);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, night)?, night);
    // The list opens at the pattern. The line before it is the colour, now black.
    screen.act("mousemove 140 186 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 234)], [blue])?, [blue]);
    screen.act("mousemove 100 210 click 1 mousemove 8 162 click 1 mousemove 500 400 click 1")?;
    assert_eq!(wait_for(&screen, places, [black; 4])?, [black; 4]);
    running.kill()?;
    running.wait()?;
    Ok(())
}
