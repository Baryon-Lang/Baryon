//! `Covariance` (roadmap 4.2.15.11) against what `AstroPy` 8.0.3 prints, and the reference page's
//! example.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use std::io;

/// Matrices made in each way, their parts, correlations, tolerances and errors print what
/// `AstroPy` prints, to twelve decimals, and one that is not symmetric gives its warning.
#[test]
fn a_covariance_matrix_matches_astropy() -> io::Result<()> {
    prints_and_warns(
        "astrobaryon-nddata-covariance",
        include_str!("../fixtures/nddata/covariance.byn"),
        include_str!("../fixtures/nddata/covariance.txt"),
        "AstropyUserWarning: Asymmetry detected in covariance/correlation matrix.  Matrix will be \
         modified to be symmetric using its upper triangle.\n",
    )
}

/// The page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_a_covariance_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let section = page.split("\n## Covariance\n").nth(1).unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-nddata-covariance-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}

/// An element of an image's matrix names its two pixels, two pixels their element, and a place
/// past either raises.
#[test]
fn an_element_names_its_pixels() -> io::Result<()> {
    let program = r"from astrobaryon.nddata import Covariance


def main() -> Raises[None, ValueError]:
    image = Covariance.from_variance(Array.ones(6), data_shape=(2, 3))
    print(image.covariance_to_data_indices(0, 5))
    print(image.data_to_covariance_indices((0, 0), (1, 2)))
    line = Covariance.from_variance(Array.ones(6))
    try:
        image.covariance_to_data_indices(6, 0)
    except ValueError as error:
        print(error)
    try:
        image.data_to_covariance_indices((0, 3), (0, 0))
    except ValueError as error:
        print(error)
    try:
        line.match_to_data_slice(Array([6]))
    except ValueError as error:
        print(error)
    try:
        print(line.data_index_map)
    except ValueError:
        print(line.data_shape is None)
";
    let shown = "((0, 0), (1, 2))\n(0, 5)\nindex 6 is out of bounds for array with size 6\n\
                 invalid entry in coordinates array\n\
                 index 6 is out of bounds for axis 0 with size 6\nTrue\n";
    prints("astrobaryon-nddata-covariance-pixels", program, shown)
}
