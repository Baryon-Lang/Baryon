# Interpolating scattered points

Two kinds of surface go through values at points that lie anywhere. `griddata` and its relatives
join the points of a plane by triangles, which suits many points and answers fast. `RBFInterpolator`
adds up one smooth function for each point, in any number of dimensions, and can smooth noise.
Names, arguments and results are SciPy's.

## Over triangles

```python
from interpolate import CloughTocher2DInterpolator, griddata


def main() -> Raises[None, ValueError]:
    # Heights measured at six places.
    places = Array([[0.0, 0.0], [4.0, 0.0], [0.0, 3.0], [4.0, 3.0], [1.5, 1.0], [2.5, 2.2]])
    heights = Array([10.0, 14.0, 11.5, 15.5, 12.4, 13.9])
    wanted = Array([[1.0, 1.0], [3.0, 1.5], [9.0, 9.0]])
    for method in ["nearest", "linear", "cubic"]:
        print(method, griddata(places, heights, wanted, method=method))
    surface = CloughTocher2DInterpolator(places, heights)
    print(surface(Array([0.5, 1.0]), Array([0.5, 0.5])))
```

```text
nearest [12.4 13.9 15.5]
linear [11.76666667 13.95               nan]
cubic [11.83606382 14.01109658         nan]
[10.93257339 11.53677852]
```

| Call | Gives |
| --- | --- |
| `griddata(points, values, xi, method="linear", fill_value=nan, rescale=False)` | The values at `xi`, once |
| `LinearNDInterpolator(points, values, fill_value=nan, rescale=False)` | The flat triangles, to ask again and again |
| `CloughTocher2DInterpolator(points, values, fill_value=nan, tol=1e-6, maxiter=400, rescale=False)` | The smooth surface that `"cubic"` takes |
| `NearestNDInterpolator(x, y, rescale=False)` | The value of the nearest point, in any number of dimensions. NaN farther out than about 1e154, where a distance squared is no `f64` |

- **`points`** has one point to a row and **`values`** one number for each.
- **`xi`** has one place to a row. For a picture give `griddata` the pair `(grid_x, grid_y)` that
  `meshgrid` makes, which takes the arrays: write `grid_x.copy()` for one you use again. The
  interpolators take the two as `surface(grid_x, grid_y)`.
- **`method`**: `"nearest"` makes steps, `"linear"` creases along the triangles and `"cubic"`
  neither.
- **`fill_value`** stands outside the outline of the points for `"linear"` and `"cubic"`.
- **`rescale=True`** brings both coordinates to one size first. Use it where their units differ
  much, as in days and pascals, or the triangles come out thin.

Points without triangles, such as all on one line, raise `ValueError`, as do more or fewer values
than points. For values on a full grid take
[`RegularGridInterpolator`](interpolation.md) instead. The triangles are those of
[`spatial.Delaunay`](spatial-triangles.md): where four points are on one circle, as on a grid, there
are two ways to cut them and SciPy may take the other.

Results agree with SciPy 1.18.1 to 12 decimals on 300 random points. On four cores, a picture of
1,000 by 1,000 from 100,000 points takes 0.16 s for `"linear"` and 0.48 s for `"cubic"`, where SciPy
takes 1.5 s and 1.9 s.

## With radial basis functions

`RBFInterpolator` is SciPy's interpolation through points that lie anywhere, in any number of
dimensions, in the [`interpolate`](interpolation.md) module. It fits a smooth surface through
measurements taken at scattered places: the sky background between stars, the distortion of a
lens, the temperature between weather stations.

| Call | Gives |
| --- | --- |
| `RBFInterpolator(y, d, *, smoothing=0.0, kernel="thin_plate_spline", epsilon=None, degree=None)` | The interpolant through the values `d`, an `Array[f64, 1]`, at the points `y`, an `Array[f64, 2]` with one point to a row |
| `rbf(x)` | The interpolant at each row of `x`, as an `Array[f64, 1]` |

```python
from interpolate import RBFInterpolator
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    # The sky level measured at five places of an image.
    places = Array([[0.0, 0.0], [10.0, 0.0], [0.0, 10.0], [10.0, 10.0], [5.0, 5.0]])
    levels = Array([100.0, 104.0, 102.0, 106.0, 104.0])
    sky = RBFInterpolator(places, levels)
    for level in sky(Array([[5.0, 5.0], [2.0, 8.0]])):
        print(f"{level:.4f}")
    flat = RBFInterpolator(places, levels, smoothing=1e6)
    for level in flat(Array([[5.0, 5.0]])):
        print(f"{level:.4f}")
```

It prints:

```text
104.0000
102.8685
103.2000
```

- **The surface** is a sum of one function of distance, the *kernel*, centered at each point, plus
  a polynomial. The default kernel, the thin-plate spline `r² log(r)`, gives the surface that bends
  least.
- **`smoothing`** is 0 to pass through every value. A larger one lets the surface miss noisy
  values, and a very large one gives the least-squares polynomial of `degree`.
- **`kernel`** is one of the eight in the table, in capitals or not.
- **`epsilon`** multiplies every distance. The last four kernels need it; for the others it only
  scales the smoothing.
- **`degree`** is the polynomial's: 1 for a plane, -1 for none. Unless given it is the kernel's
  lowest, or 0.

| `kernel` | Function of the distance `r` | Lowest degree |
| --- | --- | --- |
| `"linear"` | `-r` | 0 |
| `"thin_plate_spline"` | `r² log(r)` | 1 |
| `"cubic"` | `r³` | 1 |
| `"quintic"` | `-r⁵` | 2 |
| `"multiquadric"` | `-sqrt(1 + r²)` | 0 |
| `"inverse_multiquadric"` | `1 / sqrt(1 + r²)` | none |
| `"inverse_quadratic"` | `1 / (1 + r²)` | none |
| `"gaussian"` | `exp(-r²)` | none |

**Cost.** Building it solves a dense linear system: memory grows with the square of the number of
points, 8 MB for 1,000 and 800 MB for 10,000, and time with the cube. Each value then costs one
kernel per point, shared among the cores.

**Errors.** `LinAlgError` when the system has no single solution, as when two points are the same,
or every point lies on one line and `degree` is 1. Input that does not fit panics with SciPy's
message.

**Accuracy.** The equations are SciPy's; the method that solves them is not, so results agree to
rounding times the system's condition number. On 40 random points in two and three dimensions every
kernel, degree and smoothing tried agrees with SciPy 1.18 within `1e-11`. Points crowded together
under a wide kernel make a badly conditioned system, on which neither answer has many good digits.

## Differences from SciPy

- `griddata`, `LinearNDInterpolator` and `CloughTocher2DInterpolator` work in the plane and raise
  `ValueError` elsewhere. For three dimensions take `RBFInterpolator` or `NearestNDInterpolator`.
- `values` is one number for each point, not several columns or complex numbers, and a triangulation
  made before cannot be passed as `points`.
- `d` is one value for each point. SciPy also takes several columns and complex values.
- `neighbors`, which uses only the nearest points for each value, is not built yet, and neither is
  a `smoothing` of its own for each point.
- SciPy warns when `degree` is below the kernel's lowest and not -1. Baryon solves the same system
  and does not warn yet.
- The attributes SciPy keeps, `rbf.y`, `rbf.d` and the rest, are not part of the module.
