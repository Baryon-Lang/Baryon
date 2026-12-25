//! The measures of labelled patches and the top hats of the `ndimage` module (roadmap 3.22.11),
//! against `SciPy` 1.18.1: `tests/fixtures/scipy/patch_measures.byn` is a Python program too, and
//! `record.py` wrote what it prints there.

use super::examples::prints;
use super::scipy::matches_scipy;
use std::io;

/// Every measure of an image, of its labelled pixels, of one label, of a list and of an array of
/// labels, some of them missing, and the top hats and edges with a size, a footprint and a
/// structure in five modes, to the last bit.
#[test]
fn measures_and_top_hats_match_scipy() -> io::Result<()> {
    matches_scipy(
        "patch-measures",
        include_str!("../fixtures/scipy/patch_measures.byn"),
        include_str!("../fixtures/scipy/patch_measures.txt"),
        0.0,
    )
}

/// The page's program that measures two spots prints what the page shows under it.
#[test]
fn the_page_s_spots_are_measured() {
    let page = include_str!("../../../../docs/reference/ndimage.md");
    let start = page.find("Measuring each patch").unwrap();
    let mut blocks = page[start..].split("```");
    let program = blocks.nth(1).unwrap().strip_prefix("python\n").unwrap();
    let output = blocks.nth(1).unwrap().strip_prefix("text\n").unwrap();
    prints("ndimage-spots-page", program, output).unwrap();
}

/// What differs from `SciPy`: ties, NaNs and labels no pixel has; and the errors.
#[test]
fn ties_missing_values_and_missing_labels() {
    prints(
        "ndimage-patch-edges",
        r"from math import nan

from ndimage import extrema, maximum, maximum_position, mean, median, minimum, minimum_position


def main() -> Raises[None, ValueError]:
    image = Array([[7.0, 1.0, 7.0], [nan, 2.0, 1.0]])
    labels = Array([[1, 1, 1], [2, 2, 1]])
    print(maximum_position(image, labels, [1]), maximum_position(image, labels, 1))
    print(minimum_position(image), maximum(image), minimum(image, labels, 1))
    print(minimum(image, labels, [2]), maximum(image, labels, [2]), median(image, labels, [2, 1]))
    print(median(image, labels, [9]), median(image, labels, 9), mean(image, labels, 9))
    print(maximum(image, labels, [9]), extrema(image, labels, [9]))
    try:
        print(maximum(image, labels, 9))
    except ValueError as error:
        print(error)
    try:
        print(mean(image, Array([[1, 1]]), [1]))
    except ValueError as error:
        print(error)
",
        "[(0, 0)] (0, 0)\n\
         (1, 0) nan 1.0\n\
         [2.] [nan] [nan  4.]\n\
         [nan] nan nan\n\
         [0.] ([0.], [0.], [(0, 0)], [(0, 0)])\n\
         no pixel has the label\n\
         input and labels must have the same shape\n",
    )
    .unwrap();
}
