//! The black, the grey and the white that a person picks in the picture of the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.201), for its filters Levels and White
//! balance, and the exact colour that a person types (roadmap 4.8.224).

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program below prints: after each pick the colours of the dark place, the grey card and
/// the paper, the settings, and why a pick set nothing.
const PICKED: &str = "\
[[0, 0, 0, 255], [138, 119, 79, 255], [237, 213, 168, 255]] [0.0, 0.0, 100.0, 18.8, 0.0, 100.0, 15.7, 0.0, 100.0, 9.4, 0.0, 100.0] 
[[0, 0, 0, 255], [149, 142, 121, 255], [255, 255, 255, 255]] [0.0, 0.0, 100.0, 18.8, 0.0, 94.1, 15.7, 0.0, 86.3, 9.4, 0.0, 69.0] 
[[0, 0, 0, 255], [142, 142, 142, 255], [255, 255, 255, 255]] [0.0, 0.0, 100.0, 18.8, -5.4, 94.1, 15.7, -0.0, 86.3, 9.4, 14.9, 69.0] 
[] [0.0, 0.0, 100.0, 18.8, -5.4, 94.1, 15.7, -0.0, 86.3, 9.4, 14.9, 69.0] That is as light as the white.
[] [0.0, 0.0, 100.0, 18.8, -5.4, 94.1, 15.7, -0.0, 86.3, 9.4, 14.9, 69.0] That is as dark as the black.
[] [0.0, 0.0, 100.0, 18.8, -5.4, 94.1, 15.7, -0.0, 86.3, 9.4, 14.9, 69.0] That is too dark or too light for a grey.
[[0, 0, 0, 255], [166, 159, 138, 255], [255, 255, 255, 255]] [100.0, 0.0, 0.0, 0.0] 
[[42, 41, 40, 255], [142, 142, 142, 255], [214, 223, 255, 255]] [0.0, -18.8, 2.3, 60.5] 
[] [100.0, 0.0, 0.0, 0.0] That is too dark or too light for a grey.
[] [100.0, 0.0, 0.0, 0.0] That has too strong a colour for a grey.
[] [100.0, 0.0, 0.0, 0.0] Nothing is there.
[] [0.0, 0.0, 100.0, 0.0, 0.0, 52.2, 0.0, 0.0, 48.2, 0.0, 0.0, 48.2] 
[[255, 255, 255, 255]] [0.0, 0.0, 100.0, 0.0, 0.0, 50.2, 0.0, 0.0, 50.2, 0.0, 0.0, 50.2] 
";

/// A picked black, grey and white become that, and the others keep what was picked for them. A place
/// that cannot be a grey, or a black lighter than the white, changes nothing.
#[test]
fn the_example_photo_editor_picks_greys() -> io::Result<()> {
    let main = r##"
from filters import Filter
from images import Image
from picking import Pick
from trial import Trial


def told(trial: Trial, places: list[tuple[int, int]]) -> Raises[None, RuntimeError | ValueError]:
    """What the filter makes at `places`, and its settings."""
    made = trial.made()
    colors = [made.getpixel(place) for place in places]
    settings = [round(value, 1) for value in trial.values]
    print(colors, settings, trial.said)


def main() -> Raises[None, RuntimeError | ValueError]:
    # A photograph under a yellow lamp: something dark, a grey card and a sheet of paper.
    layer = Image.new("RGBA", (60, 20), "#302818")
    layer.paste("#a08c60", (20, 0, 40, 20))
    layer.paste("#f0dcb0", (40, 0, 60, 20))
    places = [(10, 10), (30, 10), (50, 10)]
    levels = Trial.begin(Filter.LEVELS, layer)
    levels.take(Pick.BLACK, (10.5, 10.5))
    told(levels, places)
    levels.take(Pick.WHITE, (50.5, 10.5))
    told(levels, places)
    levels.take(Pick.GREY, (30.5, 10.5))
    told(levels, places)
    # What cannot be is said, and changes nothing.
    levels.take(Pick.BLACK, (50.5, 10.5))
    told(levels, [])
    levels.take(Pick.WHITE, (10.5, 10.5))
    told(levels, [])
    levels.take(Pick.GREY, (10.5, 10.5))
    told(levels, [])
    balance = Trial.begin(Filter.WHITE_BALANCE, layer)
    told(balance, places)
    balance.take(Pick.GREY, (30.5, 10.5))
    told(balance, places)

    odd = Image.new("RGBA", (60, 20), "#00000000")
    odd.paste("#ff0000", (0, 0, 20, 20))
    odd.paste("#e01808", (20, 0, 40, 20))
    balance = Trial.begin(Filter.WHITE_BALANCE, odd)
    for column in [10.5, 30.5, 50.5]:
        balance.take(Pick.GREY, (column, 10.5))
        told(balance, [])
    # One pixel of noise counts as one of 25, and half of the place may lie outside.
    noisy = Image.new("RGBA", (20, 20), "#808080")
    noisy.putpixel((10, 10), (255, 0, 0, 255))
    noisy.putpixel((0, 0), (0, 0, 0, 0))
    levels = Trial.begin(Filter.LEVELS, noisy)
    levels.take(Pick.WHITE, (10.5, 10.5))
    told(levels, [])
    levels.take(Pick.WHITE, (0.5, 0.5))
    told(levels, [(15, 15)])
"##;
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-picking", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), PICKED);
    Ok(())
}

/// In the window, the button Grey of Levels waits for a click in the picture, and what is there
/// loses its colour. Escape takes it back.
#[test]
fn the_example_photo_editor_picks_a_grey_in_the_window() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-picking", EDITOR)?;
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
    // Beside the letters that say what to do, the paper of the chart, and a place in the sky.
    let places = [(60, 126), (500, 300)];
    let sky = first_colors(&screen, places)?[1];
    let chart = [250; 3];
    // The picture's own layer, below the clear one.
    screen.act("key Next")?;
    screen.act("mousemove 293 22 click 1 mousemove 293 49 click 1")?;
    assert_eq!(wait_for(&screen, places, [chart, sky])?, [chart, sky]);
    screen.act("mousemove 206 366 click 1 mousemove 500 300 click 1")?;
    let grey = [24; 3];
    assert_eq!(wait_for(&screen, places, [chart, grey])?, [chart, grey]);
    screen.act("key Escape")?;
    assert_eq!(wait_for(&screen, [places[1]], [sky])?, [sky]);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A click on the chosen colour takes an exact one: a name is refused until it is one, Red changes
/// what the name says, and Cancel keeps the colour.
#[test]
fn the_example_photo_editor_takes_an_exact_colour() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-exact", EDITOR)?;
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
    // The chosen colour, what is typed, and the colour in the dialog, whose first field is Colour.
    let shown = [(80, 210)];
    screen.act("mousemove 272 125 click 1")?;
    wait_for(&screen, shown, [[255, 208, 96]])?;
    screen.act("mousemove 160 58 click 1 key ctrl+a key e key 0 key 4 key 0 key 6")?;
    // Five digits are no colour: Enter leaves the dialog open, and the sixth makes one.
    screen.act("key Return key 0")?;
    assert_eq!(
        wait_for(&screen, shown, [[0xE0, 0x40, 0x60]])?,
        [[0xE0, 0x40, 0x60]]
    );
    // Red, 224, one more.
    screen.act("mousemove 212 94 click 1")?;
    let red = [[0xE1, 0x40, 0x60]];
    assert_eq!(wait_for(&screen, shown, red)?, red);
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, [(272, 125)], red)?, red);
    // The second colour, white, to orange, which Escape takes back.
    let white = [[255, 255, 255]];
    screen.act("mousemove 290 155 click 1")?;
    assert_eq!(wait_for(&screen, shown, white)?, white);
    screen.act("mousemove 160 58 click 1 key ctrl+a type orange")?;
    let orange = [[255, 165, 0]];
    assert_eq!(wait_for(&screen, shown, orange)?, orange);
    screen.act("key Escape")?;
    assert_eq!(wait_for(&screen, [(290, 155)], white)?, white);
    screen.act("mousemove 450 250 click 1")?;
    assert_eq!(wait_for(&screen, [(450, 250)], red)?, red);
    running.kill()?;
    running.wait()?;
    Ok(())
}
