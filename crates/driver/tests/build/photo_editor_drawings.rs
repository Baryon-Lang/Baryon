//! Paths of the example photo editor from texts and SVG files, and lines along them
//! (`docs/examples/photo_editor`, roadmap 4.8.252).

use super::gui::{BACKGROUND, wait_for};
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
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package("photo-drawings", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), DRAWN);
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
