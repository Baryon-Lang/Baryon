//! Text layers of XCF files (roadmap 4.8.18.7): a built program reads what those of
//! `tests/fixtures/gimp_xcf` say that `record_texts.py` had GIMP 3.2.2 and GIMP 2.8.22 save, writes
//! them anew with their lines where GIMP has them, saves them, and opens damaged files.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// The words, the font, the size, the colour and the place of each text are those that GIMP has,
/// and the file that is saved is, byte for byte, the one whose texts GIMP changed without moving
/// them.
#[test]
fn text_layers_of_gimp_stay_texts() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/texts.byn");
    let directory = package("gimp-texts", &[("main.byn", main)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for name in ["texts-newer.xcf", "texts-older.xcf"] {
        fs::copy(fixtures.join(name), directory.join(name))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/gimp_xcf/texts-printed.txt")
    );
    let name = "written-texts.xcf";
    assert_eq!(
        fs::read(directory.join(name))?,
        fs::read(fixtures.join(name))?
    );
    Ok(())
}
