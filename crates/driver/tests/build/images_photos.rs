//! Tests of what mends photographs in `images.filters` (roadmap 4.8.5.10 and 4.8.165).

use super::images::printed;
use std::io;

/// Dark parts open and light ones are held back as Moroney's paper says, red eyes turn grey, and
/// neither size, depth, alpha nor odd numbers get in the way.
#[test]
fn photographs_are_mended() -> io::Result<()> {
    let found = printed(
        "images-photos",
        include_str!("../fixtures/images/photos.byn"),
        &[],
    )?;
    assert_eq!(found, PHOTOS);
    Ok(())
}

/// What `photos.byn` prints. The formula in `NumPy`, on `SciPy`'s `gaussian_filter`, gives the first
/// five lines within 2 steps, which the quick blur of the library is off by.
const PHOTOS: &str = "\
(0.0, 0.0) [ 40  60  40  60 200 220 200] [220 210 190]
(1.0, 0.0) [ 80  99  67  70 200 220 200] [220 210 190]
(0.0, 1.0) [ 40  60  40  60 194 211 185] [210 197 173]
(0.6, 0.3) [ 63  83  56  66 198 218 196] [217 206 185]
(-1.0, -1.0) [ 13  28  20  51 206 227 212] [228 220 204]
in parts 0
RGB;16 RGB;16 True
RGB;F RGB;F True
L [ 69  80  59  57 193 202 186]
beside clear [ 81  81  81 255] [ 81  81  81 255] [255 255 255   0]
eyes 0.4 [ 55 224 120   0  83  50]
eyes 0.0 [ 55 161  90   0  48  50]
eyes 1.0 [200 224 180   0 100  50]
grey L True
odd nan -0.5 True 0.37492263
odd eyes [ nan 0.25 0.25]
empty (5, 0) (5, 0)
0 shadows is -1 to 1, not 1.5
1 highlights is -1 to 1, not nan
2 radius must be >= 0
3 a setting must be finite
4 threshold is 0 to 1, not 2.0
";
