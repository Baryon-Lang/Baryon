//! The faster ways to the blurs of the image library that cover a long line, an arc or an area
//! (roadmap 4.8.7.9 and 4.8.7.10). What Box and Selective Blur give is compared with GIMP in
//! `gimp_images.rs`.

use super::images::printed_beside;
use std::io;

/// Zoom and Circular Motion Blur give nearly what `motion.py` adds up from thousands of samples,
/// and no blur changes a picture of one colour or takes notice of an alpha of 1.
#[test]
fn fast_blurs_are_near_the_exact_means() -> io::Result<()> {
    let found = printed_beside(
        "images-fast-blurs",
        include_str!("../fixtures/images/fast_blurs.byn"),
        &[
            (
                "images_areas.byn",
                include_str!("../../library/images_areas.byn"),
            ),
            (
                "images_motion.byn",
                include_str!("../../library/images_motion.byn"),
            ),
        ],
        &["motion_in.npy", "motion_out.npy"],
    )?;
    assert_eq!(found, FAST_BLURS);
    Ok(())
}

/// What `fast_blurs.byn` prints.
const FAST_BLURS: &str = "\
zoom: 0.006 at most, 0.0003 on average
zoom outwards, off centre: 0.036 at most, 0.0009 on average
a quarter turn: 0.057 at most, 0.0011 on average
a whole turn, off centre: 0.015 at most, 0.0009 on average
far to one side: True True
";
