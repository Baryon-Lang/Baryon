//! Columns of text read as numbers and as dates (roadmap 3.13.91), built and run: `to_numeric`,
//! `to_datetime` and `astype`, with texts that pandas 3.0.5 refuses among them.

use super::examples::prints;
use std::io;

/// Numbers, gaps and dates in every form, a frame's columns cleaned and converted, and what each
/// reader says of a text it cannot read.
#[test]
fn texts_are_read_as_pandas_reads_them() -> io::Result<()> {
    prints(
        "frame-readings",
        include_str!("../fixtures/frame_readings/texts.byn"),
        include_str!("../fixtures/frame_readings/texts.txt"),
    )
}

/// The examples of the reference print what the page shows.
#[test]
fn the_page_shows_what_its_example_prints() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/text-arrays.md");
    let (_, section) = page
        .split_once("### Numbers and dates from text")
        .expect("the section is there");
    let mut blocks = section.split("```");
    let program = blocks
        .nth(1)
        .expect("a program")
        .trim_start_matches("python\n");
    let shown = blocks
        .nth(1)
        .expect("its output")
        .trim_start_matches("text\n");
    prints("frame-readings-page", program, shown)
}
