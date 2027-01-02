//! `images.exif` (roadmap 4.8.91): the notes of a camera read, tidied, written and damaged, in an
//! `Editor` and in the example photo editor's Save, and the reference page's program.

use super::gui::{BACKGROUND, wait_for};
use super::images::page_holds;
use super::images_maths::printed_beside;
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Notes in both orders of bytes say the same, go into a file upright and without the small copy,
/// leave out the place when asked, however oddly it is noted, and an
/// editor keeps them. Damaged ones never stop a program.
#[test]
fn camera_notes_are_read_tidied_and_written() -> io::Result<()> {
    let found = printed_beside(
        "images-exif",
        include_str!("../fixtures/images/exif.byn"),
        &[],
        &["exif_low.jpg", "exif_high.jpg"],
    )?;
    assert_eq!(found, NOTES);
    Ok(())
}

/// What `exif.byn` prints.
const NOTES: &str = "\
Make Baryon Optics; Model B1; Orientation 6; DateTime 2026:12:25 18:30:00; ExposureTime 1/250; FNumber 2.8; ISOSpeedRatings 400; ExifVersion 0232; DateTimeOriginal 2026:12:25 18:29:59; ExposureBiasValue -1/3; FocalLength 50; ExifImageWidth 24; ExifImageHeight 16; LensModel 50mm f/2; GPSLatitudeRef N; GPSLatitude 48, 51, 29.52; GPSLongitudeRef E; GPSLongitude 2, 17, 40.21; GPSAltitude 35
the same: True
(16, 24) True True False
B1 1 None
1123 place: True copy: True
490 place: True copy: False
490 place: False copy: False
True Make Baryon Optics; Model B1; Orientation 1; DateTime 2026:12:25 18:30:00; ExposureTime 1/250; FNumber 2.8; ISOSpeedRatings 400; ExifVersion 0232; DateTimeOriginal 2026:12:25 18:29:59; ExposureBiasValue -1/3; FocalLength 50; ExifImageWidth 16; ExifImageHeight 24; LensModel 50mm f/2
(16, 24) True True False
B1 1 None
1123 place: True copy: True
490 place: True copy: False
490 place: False copy: False
True Make Baryon Optics; Model B1; Orientation 1; DateTime 2026:12:25 18:30:00; ExposureTime 1/250; FNumber 2.8; ISOSpeedRatings 400; ExifVersion 0232; DateTimeOriginal 2026:12:25 18:29:59; ExposureBiasValue -1/3; FocalLength 50; ExifImageWidth 16; ExifImageHeight 24; LensModel 50mm f/2
these are no notes of a camera, or they are damaged
a .bmp file has no room for a camera's notes: use PNG, JPEG, TIFF or WebP
Make Baryon Optics; Model B1; Orientation 1; DateTime 2026:12:25 18:30:00; ExposureTime 1/250; FNumber 2.8; ISOSpeedRatings 400; ExifVersion 0232; DateTimeOriginal 2026:12:25 18:29:59; ExposureBiasValue -1/3; FocalLength 50; ExifImageWidth 10; ExifImageHeight 12; LensModel 50mm f/2; GPSLatitudeRef N; GPSLatitude 48, 51, 29.52; GPSLongitudeRef E; GPSLongitude 2, 17, 40.21; GPSAltitude 35
True False
True
none
True
4 1 True False False B1
13 1 True False False B1
9 1 True False False B1
99 1 True False False B1
4 2 True False False B1
the maker's: [True, False, False]
(16, 24) (24, 16)
(16, 24) (16, 24) Make Baryon Optics; Model B1; Orientation 1; DateTime 2026:1
False 238
long: none Make Baryon Optics
{'Model': 'B1'} False False
damaged: 2000 True True
";

/// Whether `part` stands in `data`.
fn holds(data: &[u8], part: &[u8]) -> bool {
    data.windows(part.len()).any(|found| found == part)
}

/// The bytes of the file at `path` once the program has written all of it, with its end mark.
fn written(path: &Path) -> io::Result<Vec<u8>> {
    for _ in 0..200 {
        if let Ok(data) = std::fs::read(path)
            && data.ends_with(&[0xff, 0xd9])
        {
            return Ok(data);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err(io::Error::other(format!("{} is not there", path.display())))
}

/// Saving a JPEG file in the example editor asks for its quality and what of the camera's notes
/// goes along: the place only when asked for. Escape saves nothing.
#[test]
fn the_example_photo_editor_asks_before_it_saves_a_photograph() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-export", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let photograph = include_bytes!("../fixtures/images/exif_low.jpg");
    std::fs::write(directory.join("photo.jpg"), photograph)?;
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .arg("photo.jpg")
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The slider's handle at 85, and the first box, which is checked: neither is in the editor's
    // own window.
    let places = [(216, 58), (12, 88)];
    let editing = screen.colors(places)?;
    let asking = [[38, 102, 204]; 2];
    let save_as = |name: &str| -> io::Result<()> {
        screen.act("key ctrl+s sleep 0.5 key ctrl+a")?;
        screen.act(&format!("type --delay 60 {name}"))?;
        screen.act("key Return")
    };

    save_as("none.jpg")?;
    assert_eq!(wait_for(&screen, places, asking)?, asking);
    screen.act("key Escape")?;
    assert_eq!(wait_for(&screen, places, editing)?, editing);

    save_as("first.jpg")?;
    assert_eq!(wait_for(&screen, places, asking)?, asking);
    screen.act("mousemove 36 130 click 1")?;
    assert_eq!(wait_for(&screen, places, editing)?, editing);
    let first = written(&directory.join("first.jpg"))?;
    assert!(holds(&first, b"Baryon Optics"));

    // With the place, and at the lowest quality.
    save_as("second.jpg")?;
    assert_eq!(wait_for(&screen, places, asking)?, asking);
    screen.act("mousemove 306 94 click 1 mousemove 72 58 click 1 sleep 0.3")?;
    screen.act("mousemove 36 130 click 1")?;
    let second = written(&directory.join("second.jpg"))?;
    // The place makes the notes longer, so the sizes of the pictures behind them are compared.
    let [smaller, larger] = [&second, &first].map(|file| {
        let start = file.windows(2).position(|pair| pair == [0xff, 0xdb]);
        file.len() - start.unwrap_or(0)
    });
    assert!(smaller < larger, "{smaller} {larger}");

    running.kill()?;
    running.wait()?;
    assert!(!directory.join("none.jpg").exists());
    // The place's numbers: 48 degrees, 51 minutes.
    let place = [48, 0, 0, 0, 1, 0, 0, 0, 51, 0, 0, 0];
    assert!(holds(photograph, &place));
    assert!(!holds(&first, &place));
    assert!(holds(&second, &place));
    Ok(())
}

/// The reference page's program prints what the page shows.
#[test]
fn the_page_of_camera_notes_holds() -> io::Result<()> {
    page_holds(
        "image-exif",
        include_str!("../../../../docs/reference/image-exif.md"),
        1,
    )
}
