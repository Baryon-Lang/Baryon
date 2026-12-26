# Models that give several values

A telescope's pipeline turns a pixel into a place on the sky step by step: move the centre to the
origin, turn by the camera's angle, scale by the size of a pixel. Each step takes two numbers and
gives two. `astrobaryon.modeling.models` has AstroPy's models for such steps, and AstroPy's
operators that join them (roadmap 4.2.7.7 and 4.2.7.13):

```python
from astrobaryon.modeling.models import Rotation2D, Scale, Shift


def main() -> Raises[None, RuntimeError]:
    to_sky = Shift(-1024.0) & Shift(-1024.0) | Rotation2D(30.0) | Scale(0.05) & Scale(0.05)
    x, y = to_sky(1100.0, 900.0)
    print(f"{x:.4f} {y:.4f}")
    to_pixel = to_sky.inverse
    column, row = to_pixel(x, y)
    print(f"{column:.4f} {row:.4f}")
    print(to_sky.param_names)
```

```text
6.3909 -3.4694
1100.0000 900.0000
['offset_0', 'offset_1', 'angle_2', 'factor_3', 'factor_4']
```

- `a & b` puts two models side by side: `a` takes the first inputs and `b` those after them, and
  the values of `b` follow those of `a`.
- `a | b` feeds the values of `a` to `b`. `&` binds more tightly than `|`, in Python as here, so the
  line above needs no parentheses.
- `+`, `-`, `*`, `/` and `**` join two models with the same numbers of inputs and values, value by
  value.

The call gives a tuple, as in AstroPy (the chief designer, 2026-12-25). **How many values it holds
is known when the program is built**, so taking the wrong number is an error before anything runs:

```text
error: a value of type `tuple[f64, f64]` cannot be unpacked into 3 names
```

## The models

| Name | Inputs and values | What it does |
| --- | --- | --- |
| `Rotation2D(angle=0.0)` | 2 and 2 | Turns a point about the origin by `angle` degrees, counter-clockwise; `inverse` turns it back |
| `AffineTransformation2D(matrix=None, translation=None)` | 2 and 2 | Multiplies a point by the 2 by 2 `matrix` and adds `translation`; without them, nothing changes. `matrix.value` and `translation.value` are arrays |
| `Mapping((0, 1, 0))` | as many as the numbers need, and one value per number | Gives the inputs with these numbers, counted from 0: to copy, swap or drop some. `n_inputs=3` says that there are more inputs than the numbers name |
| `Identity(2)` | 2 and 2 | Gives its inputs as they are, one to four of them: for an input that the models beside it leave alone |

A distortion takes both coordinates twice, once for the new `x` and once for the new `y`, which is
what `Mapping((0, 1, 0, 1))` is for:

```python
from astrobaryon.modeling.models import Identity, Mapping, Polynomial2D, Shift


def main():
    bend = Mapping((0, 1, 0, 1)) | (
        Polynomial2D(2, c1_0=1.0, c2_0=0.001) & Polynomial2D(2, c0_1=1.0, c1_1=0.002)
    )
    x, y = bend(Array([10.0, 20.0]), Array([5.0, 5.0]))
    print(x, y)
    spectrum = Identity(2) & Shift(0.5)
    column, row, wavelength = spectrum(3.0, 4.0, 1.2)
    print(column, row, wavelength)
```

```text
[10.1 20.4] [5.1 5.2]
3.0 4.0 1.7
```

The models of [the models page](astrobaryon-modeling.md) stand on either side of `&`, and so do
their compounds: `Gaussian1D() + Const1D() & Shift(1.0)`. So does a
[table](astrobaryon-modeling.md#tables-as-models), `Tabular1D(...) & Shift(1.0)`: outside its points
it stops the program, as a transform's call does not raise. The exceptions are `Tabular2D` and
`Spline1D`, the physical models `NFW` and `BlackBody`, and a model of your own: call each beside the
transform.

## On the sky

A detector's pixels become directions by turning a sphere, and a real camera bends the image first.
Angles are in degrees:

| Name | Inputs and values | What it does |
| --- | --- | --- |
| `RotateNative2Celestial(lon, lat, lon_pole)` | 2 and 2 | Turns the sphere around the plate, whose pole is the middle of a `TAN` image, to the sky. `lon` and `lat` are that middle's right ascension and declination, and `lon_pole` is usually 180. Longitudes come back from 0 to 360 |
| `RotateCelestial2Native(lon, lat, lon_pole)` | 2 and 2 | The way back, its `inverse` |
| `EulerAngleRotation(phi, theta, psi, axes_order)` | 2 and 2 | Turns a longitude and a latitude by three angles about the axes named, such as `"zxz"` |
| `SphericalRotationSequence(angles, axes_order)` | 2 and 2 | The same by any number of angles, one for each letter |
| `RotationSequence3D(angles, axes_order)` | 3 and 3 | The same for a point of space, `x`, `y` and `z` |
| `SIP(crpix, a_order, b_order, a_coeff, b_coeff)` | 2 and 2 | The bend of a FITS header's `A_p_q` and `B_p_q`: how far a pixel moves along each axis, not where it lands. `crpix` is the reference pixel |
| `InverseSIP(ap_order, bp_order, ap_coeff, bp_coeff)` | 2 and 2 | The polynomials of `AP_p_q` and `BP_p_q`, which `SIP`'s `inverse` gives when it was made with them |

`is_separable(t)` of `astrobaryon.modeling` tells, for each value of a model or transform, whether it
depends on one input alone, and `separability_matrix(t)` has a row for each value and a column for
each input, True where the value depends on it:

```python
from astrobaryon.modeling import is_separable, separability_matrix
from astrobaryon.modeling.models import RotateNative2Celestial, Rotation2D, SIP, Scale, Shift


def main() -> Raises[None, RuntimeError]:
    bend = SIP(
        [1024.0, 1024.0], 2, 2, {"A_2_0": 2e-6}, {"B_1_1": 1e-6},
        ap_order=2, bp_order=2, ap_coeff={"AP_2_0": -2e-6}, bp_coeff={"BP_1_1": -1e-6},
    )
    dx, dy = bend(1524.0, 1224.0)
    print(f"{dx:.4f} {dy:.4f}")
    to_sky = RotateNative2Celestial(83.6, 22.0, 180.0)
    ra, dec = to_sky(0.0, 89.5)
    print(f"{ra:.4f} {dec:.4f}")
    to_plate = to_sky.inverse
    phi, theta = to_plate(ra, dec)
    print(f"{phi:.4f} {theta:.4f}")
    print(is_separable(Shift(1.0) & Scale(2.0)))
    print(separability_matrix(Rotation2D(30.0) & Shift(1.0)))
```

```text
0.5000 0.1000
83.6000 21.5000
0.0000 89.5000
[ True  True]
[[ True  True False]
 [ True  True False]
 [False False  True]]
```

To read the pixels of an image with a header, [`WCS`](astrobaryon-wcs.md) does all of this in one
step, projections included. AstroPy's projections as models, such as `Pix2Sky_TAN`, are not built;
`projcodes()` lists their codes.

## Their types

What the operators give has a type named for its number of values: `Transform1`, `Transform2`,
`Transform3` or `Transform4`. A program writes it only where a function takes or gives one:

```python
from astrobaryon.modeling.models import Rotation2D, Shift, Transform2


def centred(column: f64, row: f64, angle: f64) -> Transform2:
    """The detector's frame: `(column, row)` at the origin, turned by `angle`."""
    return Shift(-column) & Shift(-row) | Rotation2D(angle)


def main():
    x, y = centred(512.0, 512.0, 90.0)(513.0, 512.0)
    print(f"{x:.3f} {y:.3f}")
```

```text
0.000 1.000
```

A transform has one type however many models it joins, so it grows in a loop:
`steps = steps | Rotation2D(1.0)`. Each has:

- `t(x)`, `t(x, y)`, up to four inputs: numbers, lines of points or grids, all of one shape. Lines
  and grids give an array for each value.
- `param_names` and `parameters`: each model's names followed by `_` and its number, as in AstroPy,
  and their numbers, a matrix's row after row.
- `n_inputs`, `n_outputs` and `n_submodels`.
- `inverse`: the transform that gives the inputs back, each step undone in the opposite order. It
  raises `RuntimeError`, with AstroPy's message, where a model has no inverse, such as a Gaussian or
  a sum, or a matrix that flattens the plane.
- `print(t)` writes AstroPy's text.

**How many inputs a transform takes is checked when the program runs**, as in AstroPy, not when it
is built. `Mapping((0, 0))` takes one input and `Mapping((0, 1))` two, and only the numbers in the
tuple say so, which the type does not hold. A call with too few or too many stops the program with
AstroPy's message, and so does joining two transforms that do not fit:

```text
panic: assertion failed: Missing input arguments - expected 2, got 1
```

Where the number of values alone shows the mistake, as in `Shift(1.0) & Shift(2.0) | Shift(3.0)`,
the program does not compile.

## Cost

A line or grid goes through the models 4,096 points at a time, so the arrays between them stay in
the processor's cache. A million points on one core of a 2.1 GHz Xeon, in milliseconds, beside
AstroPy 8.0.3, and one point, in microseconds:

| Transform | Million points | AstroPy | One point | AstroPy |
| --- | --- | --- | --- | --- |
| Two shifts, a rotation, two scales | 8 to 10 | 10 to 11 | 0.5 | 120 |
| `Mapping` and two `Polynomial2D` of degree 2 | 20 | 25 to 28 | | |
| `RotateNative2Celestial` | 39 to 40 | 73 to 104 | 1.9 | 75 to 80 |
| `SIP` of order 3 | 33 | 360 to 410 | | |

A program that uses none of this runs as before.

## For AstroPy users

| AstroPy | Baryon | Difference |
| --- | --- | --- |
| `x2, y2 = Rotation2D(30.0)(x, y)` | The same | |
| `model = Shift(1.0) & Shift(2.0) \| Rotation2D(30.0)` | The same | AstroPy's class is `CompoundModel` for every number of values; here it is `Transform1` to `Transform4`, and `CompoundModel1D` and `CompoundModel2D` for [models of one value](astrobaryon-modeling.md#compound-models) |
| `model.inverse(x, y)` | `back = model.inverse`, then `back(x, y)` | A property is not called in the same breath yet. `inverse` can raise, so the function says `Raises[..., RuntimeError]` or catches it |
| Any number of values | One to four | |
| `Mapping([0, 1])` | `Mapping((0, 1))` | A tuple, whose length the compiler reads |
| `Identity(n)` | `Identity(2)` | The number is written in the call |
| `Mapping((0, 0)).inverse` | `Mapping((0,), n_inputs=2)` | `inverse` gives as many values as its model, so a model with another number of inputs raises `RuntimeError` |
| `AffineTransformation2D(matrix=[[1, 2], [3, 4]])` | `AffineTransformation2D(Array([[1.0, 2.0], [3.0, 4.0]]))` | |
| `Rotation2D(30 * u.deg)`, quantities as inputs | Not provided | Plain numbers, the angle in degrees |
| `Rotation2D(30.0).angle` shows 29.999999999999996 | 30.0 | AstroPy keeps radians and turns them back into degrees; Baryon keeps the number given |
| `fitter(model, x, y, u, v)` | Not provided | No fitter takes these models. Fit each value on its own |
| `model[1]`, `model.offset_0` | Not provided | `param_names` and `parameters` read them |
| `Rotation2D(1.0) + Rotation2D(2.0)` | `Rotation2D(1.0) \| Identity(2)` first | A transform takes arithmetic, a rotation alone does not |
| `MyModel() & Shift(1.0)` | Not provided | `&` joins the library's models |
| `Shift(1.0) & Spline1D(...)`, and `Tabular2D`, `NFW` and `BlackBody` | Not provided | Call each beside the transform: `flat = table(row, column)` |
| `EulerAngleRotation(10, 20, 45, "zxz").phi`, `sip.sip1d_a` | Not provided | `param_names` and `parameters` read a rotation's angles; a `SIP` has none, as in AstroPy, and `print` shows its coefficients |
| `projcodes` | `projcodes()` | A function: a module's constant cannot be a list |
| `is_separable(Gaussian2D())` | `[False]` | AstroPy raises `NotImplementedError` for a model of two inputs |

## Tests

`tests/build/astrobaryon_transforms.rs` runs one program under Valgrind and compares its 427 lines
with those AstroPy 8.0.3 prints for it: every model and operator, one to four values, points, lines
and grids, the inverses and the printed text, with numbers to eleven decimals.
`tests/build/astrobaryon_sky_rotations.rs` does the same for the rotations on the sky, `SIP` and the
separability of twelve models, in 307 lines. AstroPy multiplies its matrices with a library that
may round the last bit another way, so the bits themselves are not compared.
