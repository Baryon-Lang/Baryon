//! `Tabular1D` and `Tabular2D` of `astrobaryon.modeling.models` (roadmap 4.2.19.12), against the
//! values `AstroPy` 8.0.3 gives for the same tables, recorded in `tests/fixtures/astropy_tabular/`
//! by its `record.py`. The programs run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Random tables read inside, on and outside their points, by both methods and with every kind of
/// `fill_value`, their limits and their inverses have `AstroPy`'s bits and messages.
#[test]
fn tables_give_the_values_of_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astropy_tabular/tables.byn");
    let (shown, _) = run("astropy-tabular-tables", program, &[], &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/astropy_tabular/tables.txt")
    );
    Ok(())
}

/// The grids of points, the settings changed after the table is made, the table of values alone,
/// what `print` shows, and every error of a table that cannot be read.
const TABLES: &str = r#"
from astrobaryon.modeling.models import Tabular1D, Tabular2D


def refused(points: Array[f64, 1], method: str):
    """Prints why a table of three values cannot be made."""
    try:
        print(Tabular1D(points, Array([1.0, 2.0, 3.0]), method=method)(1.0))
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, ValueError | RuntimeError]:
    curve = Tabular1D(lookup_table=Array([1.0, 4.0, 9.0]))
    print(curve(0.5), curve(Array([[0.0, 1.5], [2.0, 0.25]])))
    print(curve)
    response = Tabular2D(lookup_table=Array([[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]]))
    print(response(0.5, 1.5), response(Array([[0.0, 1.0]]), Array([[0.5, 2.0]])))
    print(response)
    try:
        print(response(Array([[0.0, 1.0]]), Array([[0.5, 2.5]])))
    except ValueError as error:
        print(error.message)
    curve.bounds_error = False
    curve.fill_value = None
    print(curve(3.0), curve(Array([[-1.0]])))
    refused(Array([1.0, 1.0, 2.0]), "linear")
    refused(Array([1.0, 2.0]), "linear")
    refused(Array([1.0, 2.0, 3.0]), "cubed")
    try:
        print(Tabular1D())
    except ValueError as error:
        print(error.message)
    try:
        print(Tabular1D(lookup_table=Array([1.0, 3.0, 2.0])).inverse)
    except RuntimeError as error:
        print(error.message)
"#;

/// `AstroPy`'s values and messages for [`TABLES`], but for the points `print` shows, which it
/// writes as `array([0., 1., 2.])`, and the inverse's error, which has no message there.
const TABLES_SHOWN: &str = "\
2.5 [[1.   6.5 ]
 [9.   1.75]]
Model: Tabular1D
N_inputs: 1
N_outputs: 1
Parameters: 
  points: ([0. 1. 2.],)
  lookup_table: [1. 4. 9.]
  method: linear
  fill_value: nan
  bounds_error: True
3.0 [[0.5 5. ]]
Model: Tabular2D
N_inputs: 2
N_outputs: 1
Parameters: 
  points: ([0. 1.], [0. 1. 2.])
  lookup_table: [[0. 1. 2.]
 [3. 4. 5.]]
  method: linear
  fill_value: nan
  bounds_error: True
One of the requested xi is out of bounds in dimension 1
14.0 [[-2.]]
The points in dimension 0 must be strictly ascending or descending
There are 2 points and 3 values in dimension 0
interpn only understands the methods 'linear', 'nearest', 'slinear', 'cubic', 'quintic', \
'pchip', and 'splinef2d'. You provided cubed.
Must provide a lookup table.
a table has an inverse only when its values all rise or all fall
";

/// A program's tables print and fail as [`TABLES_SHOWN`] says.
#[test]
fn tables_print_and_fail_as_astropy_has_them() -> io::Result<()> {
    let (shown, _) = run("astropy-tabular-shown", TABLES, &[], &[])?;
    assert_eq!(shown, TABLES_SHOWN);
    Ok(())
}
