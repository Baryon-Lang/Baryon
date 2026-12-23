//! XCF files that GIMP 3.2.2 saved (roadmap 4.8.18.1): a built program opens those of
//! `tests/fixtures/gimp_xcf`, mixes their layers and compares the pictures with what GIMP shows.
//! It also opens damaged ones. The library's files are copied beside the program because a program
//! cannot import its internal ones.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// The files of the library that the program needs beside `images`.
const PARTS: [&str; 10] = [
    "images_blend",
    "images_colors",
    "images_hues",
    "images_layered",
    "images_light",
    "images_modes",
    "images_tables",
    "images_tones",
    "images_xcf",
    "xcf_read",
];

/// Every layer, mask, group, mode, kind of sample and kind of tile gives the picture GIMP shows; what
/// is left out is named, and what cannot be read is refused.
#[test]
fn files_from_gimp_give_the_picture_gimp_shows() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![(
        "main.byn".to_owned(),
        include_str!("../fixtures/gimp_xcf/main.byn").to_owned(),
    )];
    for part in PARTS {
        let name = format!("{part}.byn");
        let text = fs::read_to_string(root.join("library").join(&name))?;
        // A program cannot overload a function, as the rest of `images_modes` does.
        let text = text.split("\n\n\ndef regrouped").next().unwrap_or(&text);
        files.push((name, text.to_owned()));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let directory = package("gimp-xcf", &files)?;
    for entry in fs::read_dir(root.join("tests/fixtures/gimp_xcf"))? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|kind| kind == "xcf" || kind == "npy")
        {
            fs::copy(&path, directory.join(path.file_name().unwrap_or_default()))?;
        }
    }
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let expected = include_str!("../fixtures/gimp_xcf/printed.txt");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}
