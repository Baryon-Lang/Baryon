//! Pictures as they come: damaged files, pictures without pixels, and settings no picture needs
//! (roadmap 4.8.58). A program that opens files from strangers must get an error it can handle.

use super::images::printed;
use std::io;

/// Files of 17 formats, cut off at every length and with bytes changed, open or raise `OSError`.
#[test]
fn damaged_files_never_stop_the_program() -> io::Result<()> {
    let found = printed(
        "images-damaged",
        include_str!("../fixtures/images/damaged_pictures.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/damaged_pictures.txt")
    );
    Ok(())
}

/// Pictures without pixels, floats that are no numbers and settings at the ends of their types give
/// a picture or a `ValueError`, and grey DDS files open whatever their masks say.
#[test]
fn odd_pictures_and_settings_never_stop_the_program() -> io::Result<()> {
    let found = printed(
        "images-odd",
        include_str!("../fixtures/images/odd_pictures.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/odd_pictures.txt"));
    Ok(())
}
