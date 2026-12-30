//! What an XCF file says of a picture and its layers that changes no pixel (roadmap 4.8.18.8): the
//! locks, colour tags and data of plug-ins that GIMP wrote are there after a change and a save.

use super::images_maths::printed_beside;
use std::io;

/// An `Editor` and `save_layers` keep them, `notes=False` leaves the data out, and damaged files
/// never stop a program.
#[test]
fn locks_tags_and_attached_data_stay_with_a_file() -> io::Result<()> {
    let found = printed_beside(
        "images-kept",
        include_str!("../fixtures/images/kept.byn"),
        &[],
        &["kept.xcf"],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/kept.txt"));
    Ok(())
}
