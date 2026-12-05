# Grid interpolation

`RegularGridInterpolator` and `interpn` are SciPy's interpolation on a grid, in the
[`interpolate`](interpolation.md) module with SciPy's names
([decision 0069](../decisions/0069-interpolate-api.md) points 4 and 5, roadmap 3.21.5).

| Name | What it is | SciPy |
| --- | --- | --- |
| `RegularGridInterpolator(points, values, method="linear", bounds_error=True, fill_value=nan)` | The interpolant on a 2-D grid, called on one point `(x, y)` | `scipy.interpolate.RegularGridInterpolator` |
| `interpn(points, values, xi, method="linear", bounds_error=True, fill_value=nan)` | The same interpolant at one point, a function | `scipy.interpolate.interpn` |

`RegularGridInterpolator((x, y), values)` interpolates data on a rectilinear grid: the points
`(x[i], y[j])` for two axes `x` and `y`, each strictly ascending or strictly descending, evenly
spaced or not. `values[i, j]` is the data at `(x[i], y[j])`, so `values` has shape
`(len(x), len(y))`. A call on one point, `rgi((px, py))`, gives one `f64`. `interpn(points,
values, xi)` builds the interpolator and calls it once; build a `RegularGridInterpolator` when
there are many points to query, since each `interpn` copies the values.

| `method` | What a point gives |
| --- | --- |
| `"linear"`, the default | The bilinear interpolant: the four corners of the point's cell, each weighted by how near the point is to it |
| `"nearest"` | The value at the nearest grid point; a point exactly halfway between two takes the lower one |

A call can pass its own `method`, `rgi((px, py), "nearest")`, for that one point. A point
outside the grid panics while `bounds_error=True`, the default. With `bounds_error=False` it
gives `fill_value`, NaN by default, or with `fill_value=None` the nearest cell's interpolant
carried on past the edge. A NaN coordinate gives NaN, or panics while `bounds_error=True`, as
in SciPy. An axis of one point is allowed: the interpolant is then a line along the other axis,
or one value.

```python
from interpolate import RegularGridInterpolator


def main():
    # Air temperature, in kelvin, at three heights (km) and four latitudes (degrees).
    height = Array([0.0, 1.0, 3.0])
    latitude = Array([0.0, 30.0, 60.0, 90.0])
    kelvin: Array[f64, 2] = Array.zeros((3, 4))
    for i in range(3):
        for j in range(4):
            kelvin[i, j] = 300.0 - 6.5 * height[i] - 0.5 * latitude[j]
    grid = (height, latitude)
    temperature = RegularGridInterpolator(grid, kelvin)
    print(f"at 2 km, 45 degrees: {temperature((2.0, 45.0)):.2f} K")
    print(f"nearest grid point: {temperature((2.0, 45.0), 'nearest'):.2f} K")
```

`points` is a tuple of two arrays, and building the tuple moves the arrays into it. Keep the
tuple in a variable, as `grid` above, to build several interpolators from it, or build it
from copies, `(x.copy(), y.copy())`, to go on using `x` and `y`. The interpolator holds its own
copy of the grid, ascending, as `rgi.grid`, and of the values, reversed along any descending
axis, as `rgi.values`, as SciPy's does.

Grids of three or more dimensions wait for functions generic over an array's rank
([decision 0069](../decisions/0069-interpolate-api.md) point 4). The spline methods,
`"slinear"`, `"cubic"`, `"quintic"` and `"pchip"`, and `interpn`'s `"splinef2d"`, are not built
yet, and panic saying so. Values and indices have SciPy's bits.

## Input that does not fit

Input that does not fit is a mistake in the program, so it panics with SciPy's message where
SciPy raises `ValueError` ([decision 0069](../decisions/0069-interpolate-api.md) point 5):

- an unknown `method`;
- an axis that is neither strictly ascending nor strictly descending;
- an axis whose length differs from `values`' along it;
- a point outside the grid, or a NaN coordinate, while `bounds_error=True`.

An axis with no points panics too, where SciPy raises `IndexError` or reads past the end of the
axis.

## Differences from SciPy

- The grid has two dimensions, and a call takes one point `(x, y)` and gives an `f64`, where
  SciPy takes an array of points and gives an array, of shape `(1,)` for one point.
- `method`, `bounds_error` and `fill_value` may be passed by position.
- SciPy's `solver`, `solver_args` and `nu` are not built yet.
