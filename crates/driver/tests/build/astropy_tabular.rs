//! `Tabular1D` and `Tabular2D` of `astrobaryon.modeling.models` (roadmap 4.2.19.12), against the
//! values `AstroPy` 8.0.3 gives for the same tables, recorded in `tests/fixtures/astropy_tabular/`
//! by its `record.py`. The programs run under Valgrind on Linux.

use super::time_columns::run;
use super::{baryon_build, package, program_command, stderr};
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

/// A table joined with other models by `&`, `|` and arithmetic, on either side, gives the values,
/// the inverses and the errors `AstroPy` gives (roadmap 4.2.7.15).
#[test]
fn tables_join_other_models() -> io::Result<()> {
    let program = include_str!("../fixtures/astropy_tabular/joined.byn");
    let (shown, _) = run("astropy-tabular-joined", program, &[], &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/astropy_tabular/joined.txt")
    );
    Ok(())
}

/// What a transform with a table in it prints, `AstroPy`'s text but for the points, and the end of
/// a program that calls it outside the points.
const OUTSIDE: &str = "\
from astrobaryon.modeling.models import Shift, Tabular1D


def main() -> Raises[None, ValueError]:
    joined = Tabular1D(lookup_table=Array([1.0, 4.0, 9.0])) & Shift(1.0)
    print(joined)
    print(joined(2.5, 0.0))
";

/// A transform prints its table on a line, and stops the program outside the table's points.
#[test]
fn a_joined_table_stops_outside_its_points() -> io::Result<()> {
    let directory = package("astropy-tabular-outside", &[("main.byn", OUTSIDE)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable).output()?;
    assert!(!ran.status.success());
    let expected = "\
Model: CompoundModel
Inputs: ('x0', 'x1')
Outputs: ('y0', 'y1')
Model set size: 1
Expression: [0] & [1]
Components: 
    [0]: <Tabular1D(points=([0. 1. 2.],), lookup_table=[1. 4. 9.])>

    [1]: <Shift(offset=1.)>
Parameters:
    offset_1
    --------
         1.0
";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    let report = stderr(&ran);
    assert!(
        report.contains("One of the requested xi is out of bounds in dimension 0"),
        "{report}"
    );
    Ok(())
}

/// Tables on even steps, which find their cell by a division, beside the same tables turned round,
/// which search for it: at each point, between the points and one bit to each side of both.
const EVEN: &str = r#"
from math import inf, isnan, nan, nextafter
from astrobaryon.modeling.models import Tabular1D, Tabular2D


def main() -> Raises[None, ValueError]:
    for count, start, step in [(2, 0.0, 1.0), (11, -0.3, 0.1), (57, 1.0e9, 0.7), (100, 0.0, 1.0)]:
        rising = Array([start + f64(k) * step for k in range(count)])
        # One table a little uneven, which is still taken for even.
        if count == 57:
            rising[20] += 0.3
        falling = Array([rising[count - 1 - k] for k in range(count)])
        table = Array([f64(k * 7919 % 101) for k in range(count)])
        turned = Array([table[count - 1 - k] for k in range(count)])
        x: list[f64] = []
        for k in range(count):
            for part in [0.0, 0.5, 0.77]:
                at = rising[k] + part * step
                for point in [nextafter(at, -inf), at, nextafter(at, inf)]:
                    x.append(point)
        points = Array(x)
        even = Tabular1D(rising.copy(), table.copy(), bounds_error=False, fill_value=None)
        searched = Tabular1D(falling.copy(), turned.copy(), bounds_error=False, fill_value=None)
        print(len(x), (even(points) != searched(points)).sum())
        square = Array.zeros((count, count))
        other = Array.zeros((count, count))
        for i in range(count):
            for j in range(count):
                square[i, j] = table[i] * 3.0 + table[j]
                other[count - 1 - i, count - 1 - j] = square[i, j]
        both = Tabular2D((rising.copy(), rising.copy()), square, bounds_error=False)
        back = Tabular2D((falling.copy(), falling.copy()), other, bounds_error=False, fill_value=nan)
        ups = both(points, points)
        downs = back(points, points)
        apart = 0
        for k in range(len(x)):
            apart += int(ups[k] != downs[k] and not (isnan(ups[k]) and isnan(downs[k])))
        print(apart)
"#;

/// A table on even steps, and one a little uneven, reads as one that searches its points, to the bit
/// (roadmap 4.2.7.16).
#[test]
fn an_even_table_reads_as_one_that_is_searched() -> io::Result<()> {
    let (shown, _) = run("astropy-tabular-even", EVEN, &[], &[])?;
    assert_eq!(shown, "18 0\n0\n99 0\n0\n513 0\n0\n900 0\n0\n");
    Ok(())
}
