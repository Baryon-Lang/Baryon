//! Sums and differences of images in two units (roadmap 4.2.15.15), against `AstroPy` 8.0.3, which
//! wrote the expected output with `tests/fixtures/nddata/converted.py`.

use super::examples::prints;
use std::io;

/// Pixels and uncertainties of the three kinds have `AstroPy`'s bits in the unit of the first
/// image. The lines after them are ours: `AstroPy` keeps the second image's uncertainty in
/// numbers of its own unit when it does not propagate.
#[test]
fn images_in_two_units_add_as_in_astropy() -> io::Result<()> {
    let ours = "\
Jy [[1.2001000000000002, 2.2027], [3.3333, 5.4]]
Jy [[0.01001, 0.00027], [0.00333, 0.1]]
Jy [[1.2001000000000002, 2.2027], [3.3333, 5.4]]
Jy2 [[1.001e-05, 2.7000000000000006e-07], [3.3300000000000007e-06, 0.00010000000000000002]]
Jy [[1.2001000000000002, 2.2027], [3.3333, 5.4]]
1 / Jy2 [[10009999.999999998, 270000.0], [3329999.9999999995, 99999999.99999999]]
Can only apply 'add' function to quantities with compatible dimensions, not 'Jy' and 'm'
";
    let astropy = include_str!("../fixtures/nddata/converted.txt");
    prints(
        "astrobaryon-nddata-units",
        include_str!("../fixtures/nddata/converted.byn"),
        &format!("{astropy}{ours}"),
    )
}
