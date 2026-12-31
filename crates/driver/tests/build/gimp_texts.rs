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

/// Texts of GIMP whose letters differ in size, colour or font stay texts, each line as wide and as
/// high as GIMP drew it, and GIMP finds the looks in the file that is saved.
#[test]
fn letters_of_a_text_look_different_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-marked",
        include_str!("../fixtures/gimp_xcf/texts_marked.byn"),
        &["texts-marked.xcf"],
        "written-texts-marked.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-marked-printed.txt")
    );
    Ok(())
}

/// Lines under and through the letters of GIMP's texts are drawn on the same rows, and GIMP finds
/// them in the file that is saved. They follow a text that is turned or on a path.
#[test]
fn letters_have_lines_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-lined",
        include_str!("../fixtures/gimp_xcf/texts_lined.byn"),
        &["texts-lined.xcf"],
        "written-texts-lined.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-lined-printed.txt")
    );
    Ok(())
}

/// A line along the edges of GIMP's letters lies where it does there, on each side and with each
/// corner, and GIMP finds it in the file that is saved. It grows with the picture.
#[test]
fn letters_have_an_outline_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-outlined",
        include_str!("../fixtures/gimp_xcf/texts_outlined.byn"),
        &["texts-outlined.xcf"],
        "written-texts-outlined.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-outlined-printed.txt")
    );
    Ok(())
}

/// Letters that GIMP has above or below their line, or with space of their own, lie where it draws
/// them, and GIMP finds them in the file that is saved. They follow a path and a matrix.
#[test]
fn letters_are_raised_and_apart_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-raised",
        include_str!("../fixtures/gimp_xcf/texts_raised.byn"),
        &["texts-raised.xcf"],
        "written-texts-raised.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-raised-printed.txt")
    );
    Ok(())
}

/// GIMP reads the dashes that ours have in a file, and draws each where the library does, on
/// either side of the letters, with any end, and begun part of the way into them.
#[test]
fn outlines_have_dashes_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-dashed",
        include_str!("../fixtures/gimp_xcf/texts_dashed.byn"),
        &["texts-dashed.xcf"],
        "written-texts-dashed.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-dashed-printed.txt")
    );
    Ok(())
}

/// First lines that GIMP has farther in, or the lines after them, lie and break where it has them
/// on either side and in a box, and GIMP finds the indent in the file that is saved.
#[test]
fn lines_are_indented_as_in_gimp() -> io::Result<()> {
    let found = printed(
        "gimp-texts-indented",
        include_str!("../fixtures/gimp_xcf/texts_indented.byn"),
        &["texts-indented.xcf"],
        "written-texts-indented.xcf",
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/gimp_xcf/texts-indented-printed.txt")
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

/// A text under any filter looks the same once it is saved and opened again. The words are kept
/// where the filters give the same on the letters alone, and else the picture is.
#[test]
fn texts_look_the_same_in_a_file() -> io::Result<()> {
    let main = include_str!("../fixtures/gimp_xcf/texts_alike.byn");
    let directory = package("gimp-texts-alike", &[("main.byn", main)])?;
    let name = "texts-filtered.xcf";
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gimp_xcf");
    fs::copy(fixtures.join(name), directory.join(name))?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), ALIKE);
    Ok(())
}

/// What `texts_alike.byn` prints.
const ALIKE: &str = "\
blur: the same True words [False, False, False] filters 1
hidden blur: the same True words [False, False, True] filters 1
shadow: the same True words [False, False, True] filters 1
shadow and blur: the same True words [False, False, False] filters 2
sepia: the same True words [False, False, True] filters 1
levels: the same True words [False, False, True] filters 1
levels all around: the same True words [False, False, False] filters 1
edges: the same True words [False, False, False] filters 1
large pixels: the same True words [False, False, False] filters 1
shadow and sepia: the same True words [False, False, True] filters 2
blur of a part: the same True words [False, False, False] filters 1
sepia of a part: the same True words [False, False, True] filters 1
shadow of a part: the same True words [False, False, False] filters 1
opened: the same True words [True, True] filters 3
";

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
