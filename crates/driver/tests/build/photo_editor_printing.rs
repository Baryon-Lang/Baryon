//! Printing from the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.253). A script
//! of the test's own stands in for `lp`, so nothing gets to a printer.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Keeps what it is asked to print as `printed.pdf` in the folder above its own, and all but the
/// place of the file in `asked.txt`.
const PRINTS: &str = "\
#!/bin/sh
above=${0%/*}/..
: > \"$above/asked.txt\"
for each; do case $each in /*) ;; *) echo \"$each\" >> \"$above/asked.txt\";; esac; done
/bin/cat \"$each\" > \"$above/partly.pdf\" && /bin/mv \"$above/partly.pdf\" \"$above/printed.pdf\"
";

/// What `lp` of CUPS says and gives where no printer is set up.
const HAS_NONE: &str = "\
#!/bin/sh
echo 'lp: Error - no default destination available.' >&2
exit 1
";

/// Any other refusal.
const REFUSES: &str = "\
#!/bin/sh
echo 'lp: The printer is out of paper.' >&2
exit 1
";

/// What `editor_printing.byn` prints of its page.
const PRINTED: &str = "\
%PDF-1.4
/MediaBox [0 0 60.000 60.000] /Contents 4 0 R /Resources << /XObject << /Picture 5 0 R >> >> >>
60.000 0 0 60.000 0 0 cm /Picture Do
xref 0 6
1 0 obj
2 0 obj
3 0 obj
4 0 obj
5 0 obj
(120, 60) RGB [32, 96, 193] 255
True
/MediaBox [0 0 28.800 14.400] /Contents 4 0 R /Resources << /XObject << /Picture 5 0 R >> >> >>
";

/// Makes the folder `name` in `directory`, with `script` as the program `lp`, or without one.
fn with_lp(directory: &Path, name: &str, script: Option<&str>) -> io::Result<PathBuf> {
    let folder = directory.join(name);
    std::fs::create_dir(&folder)?;
    if let Some(script) = script {
        let path = folder.join("lp");
        std::fs::write(&path, script)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(folder)
}

/// The page is a PDF file as large as the picture is in print, white where it is clear, and what a
/// person reads says whether `lp` took it.
#[test]
fn the_example_photo_editor_makes_a_page() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_printing.byn");
    let wanted = ["paper.byn", "printing.byn"];
    let mut files: Vec<_> = EDITOR
        .iter()
        .copied()
        .filter(|(name, _)| wanted.contains(name))
        .collect();
    files.push(("main.byn", main));
    let directory = package("photo-page", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(&program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), PRINTED);
    let cases = [
        ("prints", Some(PRINTS), "It is with the printer."),
        (
            "none",
            Some(HAS_NONE),
            "Not printed: the system has no printer, or none that it uses by itself.",
        ),
        (
            "refuses",
            Some(REFUSES),
            "Not printed. lp: The printer is out of paper.",
        ),
        (
            "missing",
            None,
            "Not printed: the program lp, which prints, is not on this computer.",
        ),
    ];
    for (name, script, said) in cases {
        let folder = with_lp(&directory, name, script)?;
        // The folder is all of the path, so no real `lp` is found. What was made for it goes again.
        let made = directory.join(format!("{name}-made"));
        std::fs::create_dir(&made)?;
        let output = Command::new(&program)
            .arg("fits")
            .env("PATH", &folder)
            .env("TMPDIR", &made)
            .output()?;
        assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{said}\n"));
        assert_eq!(std::fs::read_dir(&made)?.count(), 0, "{name}");
    }
    let asked = std::fs::read_to_string(directory.join("asked.txt"))?;
    assert_eq!(asked, "-o\nfit-to-page\n");
    let page = std::fs::read(directory.join("printed.pdf"))?;
    assert!(page.starts_with(b"%PDF-1.4\n") && page.ends_with(b"%%EOF\n"));
    Ok(())
}

/// Print in the File menu asks, as Control and P do. Escape prints nothing, and Enter a page.
#[test]
fn the_example_photo_editor_prints() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-paper", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let folder = with_lp(&directory, "prints", Some(PRINTS))?;
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("PATH", &folder)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = screen.colors(place)?;
    let printed = directory.join("printed.pdf");
    // The row above the last one of the File menu, then the keys.
    let from_the_menu = "mousemove 33 22 click 1 key End key Up key Return";
    for (asks, key) in [(from_the_menu, "Escape"), ("key ctrl+p", "Return")] {
        assert!(!printed.exists());
        screen.act(asks)?;
        wait_for(&screen, place, [BACKGROUND])?;
        screen.act(&format!("key {key}"))?;
        assert_eq!(wait_for(&screen, place, night)?, night);
    }
    for _ in 0..500 {
        if printed.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(std::fs::read(printed)?.starts_with(b"%PDF-1.4\n"));
    assert_eq!(std::fs::read_to_string(directory.join("asked.txt"))?, "");
    running.kill()?;
    running.wait()?;
    Ok(())
}
