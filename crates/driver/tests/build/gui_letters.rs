//! Letters that `gui`'s own font lacks, drawn with the fonts installed on the computer (roadmap
//! 4.8.232). On a screen of the test's own, as `window.rs` makes one, with the fonts of
//! `fixtures/gui_letters` as the only ones installed.

use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Shows a button for each text, prints how wide the texts are, and waits for a key.
const TEXTS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Letters", 400, 340)
    shown = False
    while ui.frame():
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS:
                return
        for text in ["背景", "б", "あ", "背б", "e\u200b", "ע", "鬱", "é"]:
            ui.button(text)
        if not shown:
            for control in ui.controls:
                print(f"{control.label} {control.box.width - 24.0:.2f}")
            shown = True
"#;

/// What it prints with the fonts, at 14 pixels to the em. The signs are 1 em each and the Cyrillic
/// letter 0.6, from the font that has no signs, even after the one with signs was opened; the
/// Japanese letter is the second of its file; beside a sign the Cyrillic letter is that font's,
/// 1.5. A character of no width takes no room. Hebrew runs from the right, which is not built, and
/// no font here has the last sign, so both are `DejaVu` Sans's empty box, 0.6 em.
const FOUND: &str = "\
背景 28.00
б 8.40
あ 16.80
背б 22.40
e\u{200b} 8.61
ע 8.40
鬱 8.40
é 8.61
";

/// What it prints on a computer without fonts.
const NONE: &str = "\
背景 16.80
б 8.40
あ 8.40
背б 16.80
e\u{200b} 8.61
ע 8.40
鬱 8.40
é 8.61
";

/// Runs `program` with `home` as the only folder with fonts and gives what it printed and the
/// colour in the middle of the first sign.
fn shown(screen: &Screen, program: &Path, home: &Path) -> io::Result<(String, [u8; 3])> {
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home)
        .env("XDG_DATA_DIRS", home)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Letters windowfocus --sync")?;
    super::gui::wait_for(screen, [(2, 2)], [super::gui::BACKGROUND])?;
    let [color] = screen.colors([(24, 22)])?;
    screen.act("key space")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((String::from_utf8_lossy(&output.stdout).into_owned(), color))
}

/// Each letter comes from the font that suits it, whatever else is installed, and a computer
/// without fonts shows empty boxes.
#[test]
fn letters_of_other_scripts_come_from_installed_fonts() -> io::Result<()> {
    let (directory, program) = build("gui-letters", TEXTS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let empty = directory.join("empty");
    std::fs::create_dir(&empty)?;
    let (printed, color) = shown(&screen, &program, &empty)?;
    assert_eq!(printed, NONE);
    assert_eq!(color, [224, 226, 231]);

    let deep = directory.join("home/fonts/deep");
    std::fs::create_dir_all(&deep)?;
    let fonts: [(&str, &[u8]); 5] = [
        ("0.ttf", b"no font"),
        ("1.ttf", b""),
        ("2.ttc", include_bytes!("../fixtures/gui_letters/two.ttc")),
        ("3.ttf", include_bytes!("../fixtures/gui_letters/signs.ttf")),
        (
            "4.otf",
            include_bytes!("../fixtures/gui_letters/letters.otf"),
        ),
    ];
    for (name, bytes) in fonts {
        std::fs::write(deep.join(name), bytes)?;
    }
    let (printed, color) = shown(&screen, &program, &directory.join("home"))?;
    assert_eq!(printed, FOUND);
    assert_eq!(color, [28, 30, 34]);
    Ok(())
}
