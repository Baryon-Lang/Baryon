# Interpolating scattered points

`RBFInterpolator` is SciPy's interpolation through points that lie anywhere, in any number of
dimensions, in the [`interpolate`](interpolation.md) module. It fits a smooth surface through
measurements taken at scattered places: the sky background between stars, the distortion of a
lens, the temperature between weather stations.

| Call | Gives |
| --- | --- |
| `RBFInterpolator(y, d, smoothing=0.0, kernel="thin_plate_spline", epsilon=None, degree=None)` | The interpolant through the values `d`, an `Array[f64, 1]`, at the points `y`, an `Array[f64, 2]` with one point to a row |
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

- `d` is one value for each point. SciPy also takes several columns and complex values.
- `neighbors`, which uses only the nearest points for each value, is not built yet, and neither is
  a `smoothing` of its own for each point.
- SciPy warns when `degree` is below the kernel's lowest and not -1. Baryon solves the same system
  and does not warn yet.
- The attributes SciPy keeps, `rbf.y`, `rbf.d` and the rest, are not part of the module.
