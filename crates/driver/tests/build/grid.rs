//! `interpolate`'s `RegularGridInterpolator` and `interpn` on 2-D grids (roadmap 3.21.5),
//! built and run. [`GRID`] interpolates a 7 x 5 grid, unevenly spaced, with a descending
//! axis, linearly and by the nearest point, inside it, outside it with `fill_value` and with
//! extrapolation, at NaN, and on axes of one point. Every number is `SciPy` 1.18.1's to the
//! last bit; the expected lines were printed by this script:
//!
//! ```text
//! import numpy as np
//! from scipy.interpolate import RegularGridInterpolator as R, interpn
//! r=lambda v: repr(float(np.asarray(v).reshape(-1)[0]))
//! nx,ny=7,5
//! i=np.arange(nx); j=np.arange(ny)
//! x=0.5*i+0.03*((i*7)%5); y=3.0-0.7*j-0.05*((j*3)%4)
//! v=np.zeros((nx,ny))
//! for a in range(nx):
//!   for b in range(ny):
//!     v[a,b]=x[a]*x[a]-2.0*x[a]*y[b]+0.1*((a*5+b*3)%7)
//! g=(x,y)
//! rgi=R(g,v); near=R(g,v,"nearest",False,None); fill=R(g,v,bounds_error=False,fill_value=-7.5); ext=R(g,v,bounds_error=False,fill_value=None)
//! half=0.5*(x[2]+x[3])
//! for p in [(0.1,0.4),(1.37,2.2),(2.9,0.31),(x[3],y[2]),(half,1.61),(x[6],y[4])]:
//!   print("in",r(rgi(p)),r(rgi(p,'nearest')),r(near(p)),r(fill(p)),r(ext(p)),r(near(p,'linear')))
//! for p in [(-0.4,1.0),(4.0,2.0),(1.0,3.5),(5.0,-1.0),(np.nan,1.0),(9.0,np.nan)]:
//!   print("out",r(near(p)),r(fill(p)),r(ext(p)),r(ext(p,'nearest')))
//! print("interpn",r(interpn(g,v,(1.37,2.2))),r(interpn(g,v,(1.37,2.2),'nearest')))
//! print("interpn",r(interpn(g,v,(9.0,2.2),bounds_error=False)))
//! print("interpn",r(interpn(g,v,(9.0,2.2),bounds_error=False,fill_value=None)))
//! print("grid",r(rgi.grid[1][0]),r(rgi.grid[1][4]),r(rgi.values[0,0]),r(rgi.values[0,4]))
//! line=np.array([[3.,4.]])
//! row=R((np.ones(1),np.linspace(1,2,2)),line,"linear",False,None)
//! col=R((np.linspace(1,2,2),np.ones(1)),line.T.copy(),"linear",False,None)
//! dot=R((np.ones(1),np.ones(1)),np.ones((1,1)),"linear",False,None)
//! print("one",r(row((5.,1.5))),r(row((5.,7.))),r(col((1.25,5.))),r(dot((3.,4.))),r(row((1.,1.7),'nearest')))
//! ```

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The program the expected lines come from, the script's steps in Baryon.
const GRID: &str = "\
from interpolate import RegularGridInterpolator, interpn
from math import nan


def main():
    # A 7 x 5 grid, unevenly spaced, the second axis descending, with data from `+ - * /`
    # alone, which round alike on every platform.
    nx = 7
    ny = 5
    x: Array[f64, 1] = Array.zeros(nx)
    y: Array[f64, 1] = Array.zeros(ny)
    for i in range(nx):
        x[i] = 0.5 * f64(i) + 0.03 * f64((i * 7) % 5)
    for j in range(ny):
        y[j] = 3.0 - 0.7 * f64(j) - 0.05 * f64((j * 3) % 4)
    v: Array[f64, 2] = Array.zeros((nx, ny))
    for i in range(nx):
        for j in range(ny):
            v[i, j] = x[i] * x[i] - 2.0 * x[i] * y[j] + 0.1 * f64((i * 5 + j * 3) % 7)
    grid = (x.copy(), y.copy())
    rgi = RegularGridInterpolator(grid, v)
    near = RegularGridInterpolator(grid, v, \"nearest\", False, None)
    fill = RegularGridInterpolator(grid, v, bounds_error=False, fill_value=-7.5)
    ext = RegularGridInterpolator(grid, v, bounds_error=False, fill_value=None)
    half = 0.5 * (x[2] + x[3])
    inside = [(0.1, 0.4), (1.37, 2.2), (2.9, 0.31), (x[3], y[2]), (half, 1.61), (x[6], y[4])]
    for p in inside:
        print(f\"in {rgi(p)} {rgi(p, 'nearest')} {near(p)} {fill(p)} {ext(p)} {near(p, 'linear')}\")
    outside = [(-0.4, 1.0), (4.0, 2.0), (1.0, 3.5), (5.0, -1.0), (nan, 1.0), (9.0, nan)]
    for p in outside:
        print(f\"out {near(p)} {fill(p)} {ext(p)} {ext(p, 'nearest')}\")
    print(f\"interpn {interpn(grid, v, (1.37, 2.2))} {interpn(grid, v, (1.37, 2.2), 'nearest')}\")
    print(f\"interpn {interpn(grid, v, (9.0, 2.2), bounds_error=False)}\")
    print(f\"interpn {interpn(grid, v, (9.0, 2.2), bounds_error=False, fill_value=None)}\")
    print(f\"grid {rgi.grid[1][0]} {rgi.grid[1][4]} {rgi.values[0, 0]} {rgi.values[0, 4]}\")
    # Axes of one point: the line along the other axis, or the one value.
    line: Array[f64, 2] = Array.zeros((1, 2))
    line[0, 0] = 3.0
    line[0, 1] = 4.0
    pair: Array[f64, 2] = Array.zeros((2, 1))
    pair[0, 0] = 3.0
    pair[1, 0] = 4.0
    row = RegularGridInterpolator((Array.ones(1), Array([1.0, 2.0])), line, \"linear\", False, None)
    column = RegularGridInterpolator((Array([1.0, 2.0]), Array.ones(1)), pair, \"linear\", False, None)
    dot = RegularGridInterpolator((Array.ones(1), Array.ones(1)), Array.ones((1, 1)), \"linear\", False, None)
    print(f\"one {row((5.0, 1.5))} {row((5.0, 7.0))} {column((1.25, 5.0))} {dot((3.0, 4.0))} {row((1.0, 1.7), 'nearest')}\")
";

/// [`GRID`] prints what `SciPy` prints.
#[test]
fn grids_give_scipys_bits() {
    let expected = concat!(
        "in 0.347978021978022 0.5 0.5 0.347978021978022 0.347978021978022 0.347978021978022\n",
        "in -3.6506982783357245 -3.8380999999999994 -3.8380999999999994 -3.6506982783357245 -3.6506982783357245 -3.6506982783357245\n",
        "in 6.8008351648351635 8.139599999999998 8.139599999999998 6.8008351648351635 6.8008351648351635 6.8008351648351635\n",
        "in -2.2491 -2.2491 -2.2491 -2.2491 -2.2491 -2.2491\n",
        "in -2.3011576923076924 -2.2491 -2.2491 -2.3011576923076924 -2.3011576923076924 -2.3011576923076924\n",
        "in 8.139599999999998 8.139599999999998 8.139599999999998 8.139599999999998 8.139599999999998 8.139599999999998\n",
        "out 0.2 -7.5 1.011164835164835 0.2\n",
        "out -3.2943999999999996 -7.5 -0.43417582417582423 -3.2943999999999996\n",
        "out -5.1656 -7.5 -5.692578151260505 -5.1656\n",
        "out 8.139599999999998 -7.5 28.718681318681284 8.139599999999998\n",
        "out nan nan nan nan\n",
        "out nan nan nan nan\n",
        "interpn -3.6506982783357245 -3.8380999999999994\n",
        "interpn nan\n",
        "interpn 8.139159663865545\n",
        "grid 0.20000000000000018 3.0 0.5 0.0\n",
        "one 3.5 9.0 3.25 1.0 4.0\n",
    );
    prints("interpolate-grid", GRID, expected).unwrap();
}

/// Input that does not fit panics with `SciPy`'s message, where `SciPy` raises `ValueError`,
/// and a method not built yet panics saying so: each line is a statement of `main` and the
/// report it stops with.
const BAD_INPUT: [(&str, &str); 11] = [
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)), \"foo\")((1.5, 1.5)))",
        "panic: assertion failed: known, f\"Method '{method}' is not defined\"\n  \
         --> <std>/interpolate_grid.byn:149:5\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)), \"cubic\")((1.5, 1.5)))",
        "panic: assertion failed: not spline, f\"`method='{method}'` is not built yet\"\n  \
         --> <std>/interpolate_grid.byn:150:5\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 1.0])), Array.zeros((2, 2)))((1.5, 1.5)))",
        "panic: assertion failed: axis[i + 1] > axis[i], ( f\"The points in dimension {dimension} must be strictly ascending or descending\" )\n  \
         --> <std>/interpolate_grid.byn:176:9\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((3, 2)))((1.5, 1.5)))",
        "panic: assertion failed: len(x) == rows, f\"There are {len(x)} points and {rows} values in dimension 0\"\n  \
         --> <std>/interpolate_grid.byn:63:9\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0, 3.0])), Array.zeros((2, 2)))((1.5, 1.5)))",
        "panic: assertion failed: len(y) == columns, f\"There are {len(y)} points and {columns} values in dimension 1\"\n  \
         --> <std>/interpolate_grid.byn:64:9\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)))((3.0, 1.5)))",
        "panic: assertion failed: inside, f\"One of the requested xi is out of bounds in dimension {dimension}\"\n  \
         --> <std>/interpolate_grid.byn:192:5\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)))((1.5, 0.5)))",
        "panic: assertion failed: inside, f\"One of the requested xi is out of bounds in dimension {dimension}\"\n  \
         --> <std>/interpolate_grid.byn:192:5\n",
    ),
    (
        "print(RegularGridInterpolator((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)))((1.5, 1.5), \"quad\"))",
        "panic: assertion failed: known, f\"Method '{method}' is not defined\"\n  \
         --> <std>/interpolate_grid.byn:149:5\n",
    ),
    (
        "print(interpn((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)), (1.5, 1.5), \"spline\"))",
        "panic: assertion failed: known, ( \"interpn only understands the methods 'linear', 'nearest', 'slinear', 'cubic', \" f\"'quintic', 'pchip', and 'splinef2d'. You provided {method}.\" )\n  \
         --> <std>/interpolate_grid.byn:135:5\n",
    ),
    (
        "print(interpn((Array([1.0, 2.0]), Array([1.0, 2.0])), Array.zeros((2, 2)), (1.5, 1.5), \"splinef2d\"))",
        "panic: assertion failed: method != \"splinef2d\", \"`method='splinef2d'` is not built yet\"\n  \
         --> <std>/interpolate_grid.byn:139:5\n",
    ),
    (
        "print(RegularGridInterpolator((Array.zeros(0), Array([1.0, 2.0])), Array.zeros((0, 2)))((1.5, 1.5)))",
        "panic: assertion failed: count > 0, f\"There are no points in dimension {dimension}\"\n  \
         --> <std>/interpolate_grid.byn:169:5\n",
    ),
];

/// Each line of [`BAD_INPUT`] stops its program with status 101 and its report.
#[test]
fn input_that_does_not_fit_panics() {
    for (index, (statement, report)) in BAD_INPUT.iter().enumerate() {
        let program = format!(
            "from interpolate import RegularGridInterpolator, interpn\n\n\ndef main():\n    \
             {statement}\n"
        );
        let name = format!("grid-panic-{index}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let run = Command::new(&executable).output().unwrap();
        assert_eq!(run.status.code(), Some(101), "{statement}");
        assert_eq!(panic_report(&run), *report, "{statement}");
    }
}
