//! WebP files (roadmap 4.8.110): opened as Pillow opens them, and damaged ones refused.

use super::images_maths::printed_beside;
use std::io;

/// Every kind of WebP file opens with the colours that `record_webp.py` recorded from Pillow: the
/// same without loss, and within 1 of 255 for the lossy ones, whose smoothing of the colours may
/// be rounded either way. A page opens alone as in the list of all, a file's profile and notes are
/// found, and a damaged one is an `OSError` that says WebP.
#[test]
fn webp_files_open_as_in_pillow() -> io::Result<()> {
    let found = printed_beside(
        "images-webp",
        include_str!("../fixtures/images/webp.byn"),
        &[],
        &["webp.npy", "webp_colors.npy", "notes.webp"],
    )?;
    assert_eq!(found, PRINTED);
    Ok(())
}

/// What `webp.byn` prints.
const PRINTED: &str = "\
0 0 1 RGB (1, 1)
5 0 1 RGB (67, 45)
6 0 1 RGBA (67, 45)
12 0 1 RGBA (67, 45)
19 0 4 RGBA (40, 30)
19 1 4 RGBA (40, 30)
19 2 4 RGBA (40, 30)
19 3 4 RGBA (40, 30)
20 0 4 RGBA (40, 30)
20 1 4 RGBA (40, 30)
20 2 4 RGBA (40, 30)
20 3 4 RGBA (40, 30)
all compared: True 0 1
(16, 24) (24, 16) [  0   0 255] [  0   0 255]
{'Make': 'Baryon Optics', 'Orientation': '6'} True
(16, 24) True
page: it has 1 page, counted from 0, and page 9 was asked for
pixels: WebP file: it is 24 by 16, more than the limit of 100 pixels
damaged: 540 True True
";
