//! What the example photo editor asks before it saves a PNG file (`docs/examples/photo_editor`,
//! roadmap 4.8.163).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;
use std::time::Duration;

/// A PNG file saved with 16 colours has a palette, one in greys has one channel, and the next with
/// all colours has three. The picture in the window stays as it is.
#[test]
fn the_example_photo_editor_saves_few_colours() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-few-colours", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = screen.colors(place)?;
    let list = "mousemove 120 58 click 1 sleep 0.2";
    // The name, how to get to the colours in the list, and the kind of pixel in the file.
    let files = [
        (
            "3",
            format!("{list} {} key Return", "key Down ".repeat(4)),
            3,
        ),
        ("4", format!("{list} {} key Return", "key Up ".repeat(3)), 0),
        ("5", format!("{list} key Up key Return"), 2),
    ];
    for (key, choice, kind) in files {
        screen.act(&format!(
            "key ctrl+s sleep 0.3 key Home key {key} key Return sleep 0.5 {choice} sleep 0.5 \
             mousemove 36 94 click 1"
        ))?;
        let saved = directory.join(format!("{key}picture.png"));
        let mut waits = 0;
        while !saved.exists() && waits < 500 {
            std::thread::sleep(Duration::from_millis(20));
            waits += 1;
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(std::fs::read(saved)?[25], kind, "the file {key}");
        assert_eq!(wait_for(&screen, place, night)?, night);
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
