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
    let found = printed(
        "gimp-texts",
        include_str!("../fixtures/gimp_xcf/texts.byn"),
        &["texts-newer.xcf", "texts-older.xcf"],
        "written-texts.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-printed.txt")
    );
    Ok(())
}

/// Texts of GIMP in boxes stay texts whose lines break where GIMP has them break, justified ones
/// too, and GIMP takes over the boxes of the file that is saved, the one without an end as well.
#[test]
fn texts_in_boxes_break_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-boxes",
        include_str!("../fixtures/gimp_xcf/texts_boxes.byn"),
        &["texts-boxes.xcf"],
        "written-texts-boxes.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-boxes-printed.txt")
    );
    Ok(())
}

/// Texts under filters of GIMP stay texts: their words change and the filters work on the new
/// letters, back and forth through the steps, and in the file that is saved GIMP finds both.
#[test]
fn texts_with_filters_stay_texts() -> io::Result<()> {
    let found = printed(
        "gimp-texts-filtered",
        include_str!("../fixtures/gimp_xcf/texts_filtered.byn"),
        &["texts-filtered.xcf"],
        "written-texts-filtered.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-filtered-printed.txt")
    );
    Ok(())
}

/// What the program `main`, in a package of the `name` with `files` of GIMP beside it, prints. The
/// file `written` that it saves must be the recorded one.
fn printed(name: &str, main: &str, files: &[&str], written: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", main)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        fs::read(directory.join(written))?,
        fs::read(fixtures.join(written))?
    );
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}
