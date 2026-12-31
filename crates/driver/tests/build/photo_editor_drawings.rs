//! Paths of the example photo editor from texts and SVG files, and lines along them
//! (`docs/examples/photo_editor`, roadmap 4.8.252), and its colour profiles and palettes (roadmap
//! 4.8.254).

use super::gui::{BACKGROUND, wait_for, wait_for_file};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

/// The colour of an empty list in a dialog.
const WHITE: [u8; 3] = [255; 3];

/// The colour beside the picture.
const BESIDE: [u8; 3] = [80, 84, 89];

/// What `drawings.byn` prints. Of each text the number of outlines, whether filling them gives the
/// letters again, and whether nearly. Of each drawing the number of its curves and the box around
/// them in tenths of a pixel. Then what is wrong with four files, and four lines.
const DRAWN: &str = "\
text 12 True True
text 30 True True
text 6 False True
text 6 True True
3 [20, 40, 700, 350]
1 [100, 100, 180, 300]
3 [20, 40, 700, 350]
the file has no outlines
the file is no SVG drawing
not an SVG path at character 3
the file moves a shape by turn, which cannot be read
############################################################
############........############........############........
##....####....####....####....####....####....####....####..
############......####......############......####......####
";

/// The outlines of a text fill its letters, an SVG file gives the outlines in it and gets them
/// back, and a line along a path has its dashes and dots.
#[test]
fn the_example_photo_editor_reads_drawings() -> io::Result<()> {
    let main = include_str!("../fixtures/photo_editor/drawings.byn");
    assert_eq!(printed("photo-drawings", main)?, DRAWN);
    Ok(())
}

/// What the program `main` prints, which imports files of the example.
fn printed(name: &str, main: &str) -> io::Result<String> {
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package(name, &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What `profiles.byn` prints: the profile, whether it has more colours than sRGB, and a pixel as
/// it is and as a screen shows it.
const PROFILES: &str = "\
sRGB False [ 32 128  64] [ 32 128  64]
Compatible with Adobe RGB (1998) True [ 32 128  64] [  0 129  57]
0 Leaf (300.0, 300.0)
Compatible with Adobe RGB (1998) True [227 127  30] [255 128   1]
sRGB False [255 128   1] [255 128   1]
Compatible with Adobe RGB (1998) Leaf
sRGB Leaf
sRGB False [ 32 128  64] [ 32 128  64]
";

/// A picture takes another colour profile without another pixel, and a file in the colours of sRGB
/// has what the screen shows.
#[test]
fn the_example_photo_editor_takes_a_profile() -> io::Result<()> {
    let main = include_str!("../fixtures/photo_editor/profiles.byn");
    assert_eq!(printed("photo-profiles", main)?, PROFILES);
    Ok(())
}

/// In the window a path of two clicks is painted along with dots, saved as an SVG file, taken away,
/// opened again from that file and painted along with a full line.
#[test]
fn the_example_photo_editor_opens_and_saves_a_path() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-drawings", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let row: [_; 200] = std::array::from_fn(|column| (400 + column, 300));
    // How often the line begins along the path, and how much of it is drawn, in the colour that is
    // painted with. The path itself is hidden meanwhile, by another tool.
    let drawn = |screen: &Screen, pieces: std::ops::Range<usize>| -> io::Result<(usize, usize)> {
        let mut found = (0, 0);
        for _ in 0..100 {
            let colors = screen.colors(row)?;
            let is_ink = |k: usize| colors[k] == [255, 208, 96];
            let begins = (1..200).filter(|&k| is_ink(k) && !is_ink(k - 1)).count();
            found = (begins, (0..200).filter(|&k| is_ink(k)).count());
            if pieces.contains(&found.0) && found.1 > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(found)
    };
    let (open, save) = ("mousemove 50 346 click 1", "mousemove 158 346 click 1");
    let along = "mousemove 180 202 click 1";
    screen.act("key b mousemove 390 300 click 1 mousemove 610 300 click 1")?;
    // Line: Dots, the fourth of the list.
    screen.act("mousemove 130 310 click 1 mousemove 120 409 click 1")?;
    screen.act(&format!("{along} sleep 0.2 key m"))?;
    let dots = drawn(&screen, 5..50)?;
    screen.act(&format!("key ctrl+z key b sleep 0.2 {save}"))?;
    assert_eq!(wait_for(&screen, [(500, 90)], [WHITE])?, [WHITE]);
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, [(500, 90)], [BESIDE])?, [BESIDE]);
    // Remove, and Open SVG.
    screen.act(&format!("mousemove 40 274 click 1 {open}"))?;
    assert_eq!(wait_for(&screen, [(500, 90)], [WHITE])?, [WHITE]);
    screen.act("type path.svg")?;
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, [(500, 90)], [BESIDE])?, [BESIDE]);
    // Line: Full line, the second.
    screen.act("mousemove 130 310 click 1 mousemove 120 361 click 1")?;
    screen.act(&format!("{along} sleep 0.2 key m"))?;
    let full = drawn(&screen, 0..1)?;
    running.kill()?;
    running.wait()?;
    assert!((5..50).contains(&dots.0) && dots.1 < 180, "{dots:?}");
    assert_eq!(full, (0, 200));
    let file = std::fs::read_to_string(directory.join("path.svg"))?;
    assert!(file.contains("<path d=\"M "), "{file}");
    Ok(())
}

/// View opens a palette file, whose colours show as squares, and a click on one paints with it. It
/// saves them as another file, with their names.
#[test]
fn the_example_photo_editor_paints_from_a_palette() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-palette-file", EDITOR)?;
    std::fs::write(
        directory.join("two.gpl"),
        "GIMP Palette\nName: Two\n255 0 0\tRed\n0 128 64\tGreen\n",
    )?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [(450, 250), (450, 300)];
    let night = screen.colors(places)?;
    // View: the fifth row from the end.
    let up = "key Up ".repeat(5);
    screen.act(&format!(
        "mousemove 46 472 click 1 sleep 0.2 {up} key Return"
    ))?;
    assert_eq!(wait_for(&screen, [(500, 90)], [WHITE])?, [WHITE]);
    screen.act("type two.gpl")?;
    screen.act("key Return")?;
    let squares = [(17, 180), (32, 180)];
    let two = [[255, 0, 0], [0, 128, 64]];
    let shown = wait_for(&screen, squares, two)?;
    screen.act(
        "mousemove 32 180 click 1 mousemove 420 250 mousedown 1 mousemove 480 250 mouseup 1",
    )?;
    let green = wait_for(&screen, places, [two[1], night[1]])?;
    // The row below it saves them. View lies below the edge of this small screen now, one step of
    // the keyboard after the list of tools.
    let up = "key Up ".repeat(4);
    screen.act(&format!(
        "mousemove 60 248 click 1 sleep 0.2 key Tab key Return sleep 0.2 {up} key Return"
    ))?;
    wait_for(&screen, [(500, 90)], [WHITE])?;
    screen.act("key ctrl+a type same.gpl")?;
    screen.act("key Return")?;
    let saved = directory.join("same.gpl");
    wait_for_file(&saved);
    running.kill()?;
    running.wait()?;
    let file = std::fs::read_to_string(saved)?;
    let lines = "GIMP Palette\nName: same\nColumns: 0\n#\n255   0   0\tRed\n  0 128  64\tGreen\n";
    assert_eq!(file, lines);
    assert_eq!(shown, two);
    assert_eq!(green, [two[1], night[1]]);
    Ok(())
}
