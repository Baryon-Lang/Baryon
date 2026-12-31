//! `images.printing` (roadmap 4.8.24.3): how many pixels are an inch in print, read from files that
//! Pillow and GIMP wrote, written in every format, kept by an `Editor` and read from damaged files,
//! and the reference page's program.

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// What others wrote is read, what is written is read again, and an editor keeps it. A camera's
/// notes say the same as the file. Damaged files never stop a program.
#[test]
fn sizes_in_print_are_read_written_and_kept() -> io::Result<()> {
    let found = printed_beside(
        "images-printing",
        include_str!("../fixtures/images/print.byn"),
        &[],
        &[
            "print-inch.jpg",
            "print-notes.jpg",
            "print-notes.webp",
            "print-metre.png",
            "print-metre.bmp",
            "print-centimetre.tif",
            "print-gimp.xcf",
            "print-gimp.psd",
        ],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/print.txt"));
    Ok(())
}

/// The programs of the reference page build, and print what the page shows.
#[test]
fn the_page_of_sizes_in_print_holds() -> io::Result<()> {
    page_holds(
        "image-printing",
        include_str!("../../../../docs/reference/image-printing.md"),
        2,
    )
}
