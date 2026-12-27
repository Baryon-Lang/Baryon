//! The camera's notes and the caption in files with layers (roadmap 4.8.24.2): a built program
//! reads those of `tests/fixtures/gimp_xcf` that `record_notes.py` had GIMP 3.2.2 and GIMP 2.8.22 save,
//! writes them into files for GIMP and for Photoshop, and opens damaged files.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What GIMP 3 made of 135 notes is, byte for byte, what the photograph had, and the files that are
/// saved are those that GIMP read every note from.
#[test]
fn files_with_layers_keep_notes_and_captions() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/notes.byn");
    let directory = package("gimp-notes", &[("main.byn", main)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for name in [
        "notes.jpg",
        "notes-newer.xcf",
        "notes-older.xcf",
        "notes-iptc.xcf",
    ] {
        fs::copy(fixtures.join(name), directory.join(name))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/gimp_xcf/notes-printed.txt")
    );
    for name in ["written-notes.xcf", "written-notes.psd"] {
        assert_eq!(
            fs::read(directory.join(name))?,
            fs::read(fixtures.join(name))?
        );
    }
    Ok(())
}
