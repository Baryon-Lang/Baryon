//! Layer masks that are turned off (roadmap 4.8.10.40): what shows then, in every way that layers
//! are put together, in an `Editor` and in the files of GIMP and Photoshop.

use super::images_maths::printed_beside;
use std::io;

/// A stack shows as it does without the masks, sixty random steps show what a new editor does and
/// are taken back, and `.xcf`, `.psd` and `.psb` files keep the masks.
#[test]
fn masks_can_be_turned_off_and_wait() -> io::Result<()> {
    let found = printed_beside(
        "images-masks-off",
        include_str!("../fixtures/images/masks_off.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/masks_off.txt"));
    Ok(())
}
