//! WebP files (roadmap 4.8.110 and 4.8.112): opened as Pillow opens them, damaged ones refused, and
//! written with loss and without.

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

/// A picture written without loss is the same when it is opened again, whichever part of the format
/// it uses, with its profile and its notes; and what a file has no room for is said.
#[test]
fn webp_files_written_without_loss_open_the_same() -> io::Result<()> {
    let found = printed_beside(
        "images-webp-saved",
        include_str!("../fixtures/images/webp_saved.byn"),
        &[],
        &["webp.npy", "exif_low.jpg"],
    )?;
    assert_eq!(found, SAVED);
    Ok(())
}

/// What `webp_saved.byn` prints.
const SAVED: &str = "\
the same: 219
large: True
smaller than PNG: True
True True
RGBA True
True True
deep: cannot write mode I;16 as WebP: change it first, `image.convert(\"L\")`
wide: a WebP file is at most 16383 pixels wide and high
empty: cannot write empty image
deep and lossy: cannot write mode I;16 as WebP: change it first, `image.convert(\"L\")`
";

/// Pictures of every kind and size are written with loss: they open again with the same size, mode
/// and alpha and small errors, which fall as the quality and the size of the file rise.
#[test]
fn webp_files_written_with_loss_are_near_the_picture() -> io::Result<()> {
    let found = printed_beside(
        "images-webp-lossy",
        include_str!("../fixtures/images/webp_lossy.byn"),
        &[],
        &["exif_low.jpg"],
    )?;
    assert_eq!(found, LOSSY);
    Ok(())
}

/// What `webp_lossy.byn` prints.
const LOSSY: &str = "\
63 pictures: [True, True, True]
1 True True True
2 True True True
3 True True True
plain: True
clear: True
large: True
True
True RGBA
quality is 1 to 100, not 0
quality is 1 to 100, not 101
";
