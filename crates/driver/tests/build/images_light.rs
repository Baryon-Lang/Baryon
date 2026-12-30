//! The way from samples to light and back that filters share (roadmap 4.8.127).

use super::images_maths::printed_beside;
use std::io;

/// A grey sample found in the tables is the one that the powers give, and Tileable Blur and Box
/// Blur from the samples are those of a float picture.
#[test]
fn short_ways_through_light_keep_the_samples() -> io::Result<()> {
    let found = printed_beside(
        "images-seamless",
        include_str!("../fixtures/images/seamless.byn"),
        &[
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(
        found,
        "greys apart: 0\ntiles at most a step apart: True\n\
         boxes at most a step apart: True\n"
    );
    Ok(())
}
