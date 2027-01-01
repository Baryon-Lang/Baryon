# Moving pictures: `images.transforms`

`images.transforms` scales, rotates, shears, shifts and tilts pictures and astronomical frames. A
`Transform` says where each place goes, and `resample` makes the moved picture. It takes an
[`Image`](images.md), or an array of `f64` or `f32` of two dimensions, such as a frame from a FITS
file.

| Name | What it is |
| --- | --- |
| [`Transform.shift(x, y)`](#transforms) | Moves by `x` pixels right and `y` down, parts of pixels included |
| [`Transform.rotation(angle, center=(0, 0))`](#transforms) | Turns by degrees, counterclockwise when the first row is shown at the top |
| [`Transform.scaling(x, y=None, center=(0, 0))`](#transforms) | `x` times as wide and `y` times as tall |
| [`Transform.shear(x, y=0, center=(0, 0))`](#transforms) | Slants |
| [`Transform.resizing(size, new_size)`](#transforms) | Takes a picture of one size to another, edge onto edge |
| [`Transform.from_matrix(matrix)`](#transforms) | Any 3 by 3 matrix, perspective included |
| [`Transform.from_points(old, new, motion=Motion.SIMILAR)`](#a-transform-from-points) | The best transform between two lists of places |
| [`match_stars(old, new, motion=Motion.SIMILAR, *, tolerance=3.0, brightest=50)`](#stars-without-a-first-guess) | A `StarMatch`: which stars of two frames are the same, and the transform between them |
| [`match_frames(old, new, *, smoothing=2.0)`](#frames-without-stars) | A `FrameMatch`: the shift between two frames of the Moon, a planet or a nebula |
| [`move.then(other)`, `move.inverse()`](#transforms) | Two transforms as one, and the way back |
| [`move.apply(x, y)`, `move.apply(places)`, `move.matrix`](#transforms) | Where a place goes, or each row of an array, and the matrix |
| [`resample(image, move, size=None, kernel=Kernel.CUBIC, clamp=Clamp.NONE)`](#resampling) | An `Image` moved |
| [`resample(array, move, shape=None, kernel=..., clamp=..., fill=nan, conserve_flux=False)`](#resampling) | An array moved |
| [`Kernel`](#which-kernel) | How a new pixel is read from the old ones |
| [`Clamp`](#ringing) | What is done about dark and bright lines beside an edge |

## A frame turned and shifted

This program draws a star, turns the frame 1.5 degrees about its middle, shifts it by parts of a
pixel, and finds the star where the transform says it goes:

```python
from math import exp

from images.transforms import Clamp, Kernel, Transform, resample


def main() -> Raises[None, ValueError]:
    frame: Array[f64, 2] = Array.zeros((200, 300))
    for row in range(200):
        for column in range(300):
            away = (f64(column) - 210.0) ** 2 + (f64(row) - 80.0) ** 2
            frame[row, column] = 100.0 + 5000.0 * exp(-away / 5.0)

    turn = Transform.rotation(1.5, center=(149.5, 99.5))
    move = turn.then(Transform.shift(2.25, -0.5))
    moved = resample(frame, move, kernel=Kernel.LANCZOS, clamp=Clamp.BELOW)

    x, y = move.apply(210.0, 80.0)
    print(f"the star goes to {x:.2f}, {y:.2f}")
    print(f"brightest pixel there: {moved[int(round(y)), int(round(x))]:.0f}")
    print(f"corner, from outside the old frame: {moved[0, 0]}")
```

It prints:

```text
the star goes to 211.72, 77.92
brightest pixel there: 5030
corner, from outside the old frame: nan
```

## Transforms

**A place is x, the column, and then y, the row, and the middle of the first pixel is (0, 0)**, as
in Photutils, in a WCS and in SciPy. A star position that Photutils measures goes in as it is. The
upper left corner of a picture is therefore (-0.5, -0.5), and its middle is
`((width - 1) / 2, (height - 1) / 2)`.

`Image.rotate` and the other methods of [`images`](images.md) count from the corner of the first
pixel instead, as Pillow does, so its middle is (0.5, 0.5). Add 0.5 to both numbers of a place from
this page before you hand it to `Image.rotate(..., center=...)`.

- Every transform is about (0, 0) unless `center` says another place.
- `rotation` turns the way [`Image.rotate`](images.md#turning) does: counterclockwise when the first
  row is at the top. A viewer that shows the first row at the bottom, as most do for astronomy,
  shows it clockwise.
- `scaling(2.0)` keeps the middle of the pixel at `center` in place. `resizing((w, h), (2 * w, 2 * h))`
  takes edges onto edges, as [`Image.resize`](images.md#resizing) does. The two differ by half a
  pixel. A negative scale mirrors.
- `first.then(second)` does `first` and then `second`. **Join transforms and resample once**: each
  resampling blurs a little.
- `from_matrix` takes a 3 by 3 matrix, or its first two rows. It takes x, y and 1 to three numbers;
  the first two are divided by the third. When the last row is not 0, 0, 1 the transform is a
  perspective, and places where the third number is not above 0 are behind the eye and do not show.

A transform that leaves only a line or a point, such as `scaling(0.0)`, raises `ValueError`, and so
does a number that is not finite.

## A transform from points

`Transform.from_points(old, new, motion)` finds the transform that takes the places `old` nearest to
the places `new`. Both are arrays of n rows and 2 columns, an x and a y in each row, and the same
row is the same thing: a star in two frames, or a corner of a page and where it should be.

| `Motion` | What it may do | Pairs needed |
| --- | --- | --- |
| `SHIFT` | Shift | 1 |
| `RIGID` | Shift and turn | 2 |
| `SIMILAR`, the default | Shift, turn and one scale | 2 |
| `AFFINE` | Shift, turn, shear, and a scale each way | 3 |
| `PERSPECTIVE` | Any 3 by 3 matrix | 4 |

"Nearest" is the least sum of squared distances in the new picture. Take the motion with the least
freedom that describes what happened: more freedom fits the errors of the places too. No pair is
thrown out, so check what is left, `move.apply(old) - new`, for a wrong one. `ValueError` says when
the places do not settle the transform, such as stars on one line for `AFFINE`.

[Line up and stack a night's frames](../guide/astronomy-align.md) does this with stars. Four corners straighten a page
photographed from the side:

```python
from images import Image
from images.transforms import Kernel, Motion, Transform, resample


def main() -> Raises[None, ValueError]:
    photo = Image.fromarray(Array.fill((300, 400), u8(200)))
    corners = Array([[80.0, 40.0], [330.0, 70.0], [350.0, 260.0], [60.0, 240.0]])
    page = Array([[0.0, 0.0], [209.0, 0.0], [209.0, 296.0], [0.0, 296.0]])
    straight = Transform.from_points(corners, page, Motion.PERSPECTIVE)
    x, y = straight.apply(330.0, 70.0)
    print(f"the upper right corner goes to {x:.1f}, {abs(y):.1f}")
    print(resample(photo, straight, (210, 297), Kernel.LANCZOS).size)
```

It prints:

```text
the upper right corner goes to 209.0, 0.0
(210, 297)
```

## Stars without a first guess

`match_stars(old, new)` finds which stars of two frames are the same when nothing is known of how
the frames differ. It takes the places of the stars in each, **the brightest first**, as a star
finder's result sorted by `-flux` gives them:

```python
from images.transforms import Transform, match_stars


def main() -> Raises[None, ValueError]:
    old = Array([[10.0, 20.0], [200.0, 40.0], [90.0, 170.0], [30.0, 130.0], [150.0, 90.0]])
    turned = Transform.rotation(120.0).then(Transform.scaling(1.5)).apply(old)
    new = turned[1:, :].copy()  # the brightest star is missing from the second frame
    found = match_stars(old, new)
    for i in range(len(found.old)):
        print(f"star {found.old[i]} is star {found.new[i]} of the second frame")
    x, y = found.transform.apply(10.0, 20.0)
    print(f"the missing star would be at {x:.1f}, {y:.1f}")
```

It prints:

```text
star 1 is star 0 of the second frame
star 2 is star 1 of the second frame
star 3 is star 2 of the second frame
star 4 is star 3 of the second frame
the missing star would be at 18.5, -28.0
```

| Field | What it is |
| --- | --- |
| `transform` | The `Transform` from the first frame to the second, fitted to every pair |
| `old`, `new` | The rows of the two lists that are the same star |
| `chance` | How many matches as good unrelated stars would give; a match is below 0.0001 |
| `mirrored` | Whether one frame is the mirror image of the other |

- A pair ends at most `tolerance` pixels apart in the new frame. Raise it for stars measured badly.
- The search uses the `brightest` stars of each list, and then pairs all the others. Raise it when
  the frames reach very different depths, or share only a corner.
- `motion` is that of `from_points`. `RIGID` refuses a change of scale, and `SHIFT` a turn too.
  The search itself is for a shift, a turn, a scale and a mirror, so for `AFFINE` and `PERSPECTIVE`
  the rest must move no star by more than `tolerance`.

**Frames that do not match raise `ValueError`.** Among many stars some always lie alike by accident,
so a match counts only when chance would give one as good in fewer than 1 of 10,000 pairs of frames.
With 3 stars that is not always so: about a third of such matches are refused when the places are
measured to 0.2 pixels. With 4 or more stars in both frames it rarely happens.

[Line up and stack a night's frames](../guide/astronomy-align.md) is the whole way from frames to a stack,
and [`images.stacking`](image-stacking.md) makes the stack.
[`bench/star_matching`](../../bench/star_matching/README.md) compares it with astroalign.

## Frames without stars

`match_frames(old, new)` finds how far one frame is shifted from another by all that they show. It is
for the Moon, planets, the Sun and nebulae, where a star finder finds nothing:

```python
from math import exp

from images.transforms import match_frames


def planet(x: f64, y: f64) -> Array[f64, 2]:
    """A disc with one dark belt, its middle at (`x`, `y`)."""
    out: Array[f64, 2] = Array.zeros((120, 150))
    for row in range(120):
        for column in range(150):
            away = ((f64(column) - x) ** 2 + (f64(row) - y) ** 2) ** 0.5
            belt = 0.3 * exp(-((f64(row) - y - 8.0) / 4.0) ** 2)
            out[row, column] = (1.0 - belt) / (1.0 + exp(away - 30.0))
    return out


def main() -> Raises[None, ValueError]:
    first = planet(70.0, 60.0)
    second = 3.0 * planet(81.4, 52.7)
    found = match_frames(first, second)
    x, y = found.transform.apply(0.0, 0.0)
    print(f"shifted by {x:.2f}, {y:.2f}")
```

It prints:

```text
shifted by 11.40, -7.30
```

The answer has the `transform`, a shift, and `chance`, as in `match_stars`. `resample` takes the
transform, or its `inverse()` to move the second frame onto the first.

- **It finds a shift alone.** A turn of a degree or a change of scale spoils it.
- The frames have one shape and should share at least two thirds of what they show. One may be
  brighter than the other. A pixel that is not finite counts as the frame's mean.
- `smoothing` is how much the frames are smoothed, in pixels, while the parts of a pixel are found. Raise
  it to 3 to 5 when noise is a third of the brightness.
- **Frames that do not match raise `ValueError`**, by the same limit as in `match_stars`. Two different
  planets of one size do match: their discs are alike. What stays in place in every frame, such as
  dust or a bright corner, pulls the answer to no shift, so calibrate the frames first.

On drawn frames of 240 by 200 pixels shifted by up to 40, the median error was 0.02 pixels for a planet
with noise of 2% of its brightness, 0.08 with 10% and 0.24 with 30%, and for ground that fills
the frame 0.01, 0.02 and 0.06. No answer was wrong, where scikit-image's `phase_cross_correlation` is
off by more than 2 pixels on most of the frames of ground
([the benchmark](../../bench/frame_matching/README.md)). A pair of 2048 by 2048 frames takes about 2.5
seconds on 4 cores, so cut a planet out of a large frame first.

## Resampling

`resample` works out, for the middle of each new pixel, the place in the old picture that lands
there, and weighs the old pixels round it. The new picture is as large as the old one unless `size`,
a width and a height, or for an array `shape`, rows and columns, says otherwise.

**When the picture shrinks, every old pixel counts.** The weights spread over all the old pixels
that a new one covers, so fine patterns fade instead of turning into false ones, and noise averages
down. A perspective does this at each pixel by its own scale.

**An `Image`** keeps its mode. What was outside is black, and transparent when there is alpha. A
colour counts by its alpha, so that the colour of a transparent pixel does not show.

**An array** is for measurements, and three rules matter there:

- **Outside.** A place more than half a pixel past the last pixel's middle gets `fill`, which is NaN
  unless you say otherwise. Up to that line the weights are shared among the pixels there are, so
  a flat field stays flat up to its edge.
- **NaN.** A pixel that is NaN or infinite counts as missing, and the others are weighed without it.
  The result is NaN where the pixels that are there carry less than half of the weight. To keep a
  masked pixel out, set it to NaN first. To move a mask itself, make it an array of 0 and 1 and use
  `Kernel.NEAREST`.
- **Flux.** Each new value is an average, so the brightness of a pixel is kept, and the sum over a
  star changes with the scale. With `conserve_flux=True` each value is multiplied by the area of
  old picture one new pixel covers, and the sum is kept. For a star 3 pixels wide:

| Change | Its sum, with `conserve_flux=False` | With `conserve_flux=True` |
| --- | --- | --- |
| Half the size | 0.250 of the old | 1.000 |
| Twice the size | 4.000 | 1.000 |
| A perspective | 4.824 | 1.000 |

A shift, a turn or a shear keeps the area, so the two are the same there.

## Which kernel

| `Kernel` | Old pixels in each direction | Use it for |
| --- | --- | --- |
| `NEAREST` | 1 | Masks and labels, whose numbers must not be mixed |
| `LINEAR` | 2 | A quick look; it never leaves the range of the old pixels |
| `MITCHELL` | 4 | Photographs where ringing would show; the softest of the last three |
| `CUBIC` | 4 | The default |
| `LANCZOS` | 6 | Star fields and measurement |

How much each changes a star was measured on 64 drawn stars, at every eighth of a pixel, turned 30
degrees. The numbers are the worst of the 64: the error of the sum, of the position, and of any
pixel against the star drawn at its new place, and the deepest dark pixel beside it, the last two
as parts of the star's peak. "Wide" is the full width at half the peak.

| Star | Kernel | Sum | Position, pixels | A pixel | Darkest |
| --- | --- | --- | --- | --- | --- |
| 2 pixels wide | `NEAREST` | 16.8% | 0.135 | 35.6% | 0 |
| | `LINEAR` | 2.4% | 0.011 | 21.7% | 0 |
| | `MITCHELL` | 0.06% | 0.001 | 17.8% | -0.11% |
| | `CUBIC` | 0.10% | 0.002 | 10.5% | -0.43% |
| | `LANCZOS` | 0.01% | 0.001 | 3.9% | -0.83% |
| 3 pixels wide | `NEAREST` | 5.6% | 0.080 | 24.3% | 0 |
| | `LINEAR` | 0.54% | 0.005 | 11.0% | 0 |
| | `MITCHELL` | 0.02% | 0.0003 | 7.6% | 0 |
| | `CUBIC` | 0.04% | 0.0005 | 2.9% | -0.03% |
| | `LANCZOS` | 0.003% | 0.0000 | 0.75% | -0.01% |

**Every kernel but `NEAREST` smooths noise, and makes neighbouring pixels alike.** An error
worked out from the scatter of a moved frame is then too small. Of the scatter of plain noise this
much is left:

| `Kernel` | After a turn of 30 degrees | After a shift of half a pixel both ways |
| --- | --- | --- |
| `NEAREST` | 1.00 | 1.00 |
| `LINEAR` | 0.67 | 0.50 |
| `MITCHELL` | 0.68 | 0.57 |
| `CUBIC` | 0.81 | 0.64 |
| `LANCZOS` | 0.89 | 0.79 |

So measure brightness on the frames as they were taken where you can, and use moved frames to look
at, to stack and to compare.

## Ringing

`CUBIC`, `MITCHELL` and `LANCZOS` overshoot: beside a bright star or a sharp edge they leave a dark
line, and inside the edge a bright one. `clamp` limits that:

- `Clamp.NONE`, the default, keeps the results.
- `Clamp.BELOW` raises a result that is below the least old pixel it was read from to that pixel.
  The dark ring round a star goes and its peak stays. **This is the one for star fields**, once
  stars are 3 pixels wide or more: the sum of such a star changes by 0.005%. For one 2 pixels
  wide it is 0.7%, against 0.01% without a clamp.
- `Clamp.BOTH` also lowers a result above the greatest old pixel. It suits drawings and
  photographs. **Do not measure stars after it**: a star whose peak lands between pixels loses up
  to a tenth of its peak at 3 pixels wide, and a fifth at 2.

```python
from images.transforms import Clamp, Kernel, Transform, resample


def main() -> Raises[None, ValueError]:
    step: Array[f64, 2] = Array.zeros((8, 40))
    step[:, 20:] = 1.0
    move = Transform.shift(0.5, 0.0)
    for clamp in [Clamp.NONE, Clamp.BELOW, Clamp.BOTH]:
        moved = resample(step, move, kernel=Kernel.LANCZOS, clamp=clamp, fill=0.0)
        print(f"{moved.min():.3f} to {moved[:, 1:].max():.3f}")
```

It prints:

```text
-0.111 to 1.111
0.000 to 1.111
0.000 to 1.000
```

## Pictures

```python
from images import Image
from images.transforms import Clamp, Kernel, Transform, resample


def main() -> Raises[None, OSError | ValueError]:
    pixels: Array[u8, 3] = Array.zeros((120, 160, 3), u8)
    pixels[40:80, 60:100, 0] = u8(255)
    card = Image.fromarray(pixels).convert("RGBA")

    slant = Transform.shear(0.3, center=(79.5, 59.5))
    double = Transform.resizing((160, 120), (320, 240))
    larger = resample(card, slant.then(double), (320, 240), Kernel.LANCZOS, Clamp.BOTH)
    larger.save("slanted.png")
    found = larger.to_array(u8)
    print(larger.size, larger.mode, found[120, 160, 0], found[239, 0, 3])
```

It prints:

```text
(320, 240) RGBA 255 0
```

`Image.resize`, `Image.rotate` and `Image.transform` stay as they are: they promise Pillow's pixels,
and Pillow's last two do not weigh every pixel when the picture shrinks. Samples are weighed as they are, sRGB ones
included, as `resize` weighs them.

## Coming from Pillow

[`image.transform(size, Transform.AFFINE, data)`](images.md#turning) is in `images`, with Pillow's
pixels. Its `data` says where each new pixel comes from, so it is the way back, and it counts from
the picture's corner, not from the middle of the first pixel. This makes the same move here, by a
kernel that weighs every pixel:

```python
from images import Image
from images.transforms import Transform, resample


def main() -> Raises[None, ValueError]:
    picture = Image.fromarray(Array.fill((60, 80), u8(90)))
    data = Array([[1.0, 0.2, -5.0], [0.1, 1.0, 3.0], [0.001, 0.0, 1.0]])
    to_corner = Transform.shift(0.5, 0.5)
    back = to_corner.then(Transform.from_matrix(data)).then(to_corner.inverse())
    print(resample(picture, back.inverse(), (100, 70)).size)
```

It prints:

```text
(100, 70)
```

The pixels are not those of `Image.transform`: its `BICUBIC` has a = -1, and it does not weigh every
pixel when the picture shrinks.

## Cost

The time grows with the new pixels and the square of the kernel's reach, and when the picture
shrinks with the old pixels too. For a turn of a frame of 4096 by 4096 `f32` numbers:

| Kernel | 4 cores | 1 core | SciPy's `affine_transform`, which uses one core |
| --- | --- | --- | --- |
| `NEAREST` | 0.3 s | 0.7 s | 0.4 to 0.6 s, order 0 |
| `LINEAR` | 0.3 s | 0.6 s | 0.6 to 0.8 s, order 1 |
| `CUBIC` | 0.4 s | 1.2 s | 2.2 to 2.7 s, order 3 |
| `LANCZOS` | 0.9 s | 2.8 s | 4.8 to 5.0 s, order 5, which also reads 6 by 6 pixels |

A turn of a drawn picture of 24 million 8-bit RGB pixels takes 0.4 seconds with `CUBIC` on 4 cores
and 1.4 on one. A shift, a scaling or a mirror image takes 0.3 and 0.8: there each row is added up
once for all the new rows that read it.

An array takes one more copy of itself while it is moved, and an `Image` one of its samples
in `f32`. A shift, a scaling or a mirror image takes one more copy of the result.

[`ndimage`](ndimage.md) has SciPy's `affine_transform` for programs that need SciPy's numbers. Its
splines are read from the whole picture, so one NaN spreads over all of it.

## Sources

The method is inverse mapping (Heckbert, *Fundamentals of Texture Mapping and Image Warping*, 1989).
The kernels are Keys's cubic with a = -1/2 (1981), Mitchell and Netravali's with B = C = 1/3 (1988),
and Lanczos's window with a reach of 3 (Duchon, 1979). Widening them when a picture shrinks is
Turkowski's method (*Filters for Common Resampling Tasks*, 1990). For a picture that is turned as
well, the scale along an old axis is taken as the length of the step one new pixel makes along it.
`from_points` uses the closed form of Umeyama (*Least-Squares Estimation of Transformation Parameters
Between Two Point Patterns*, 1991) for turns, and for a perspective the linear solution of Hartley
(*In Defense of the Eight-Point Algorithm*, 1997) followed by Gauss-Newton steps.
`match_stars` compares the sides of triangles of stars (Groth, *A Pattern-Matching Algorithm for
Two-Dimensional Coordinate Lists*, 1986; Valdes and others, *FOCAS Automatic Catalog Matching
Algorithms*, 1995). It tries each candidate on all the stars, and accepts by the count of false alarms
of Moisan and Stival (*A Probabilistic Criterion to Detect Rigid Point Matches Between Two Images*,
2004).
`match_frames` finds the shift by phase correlation (Kuglin and Hines, *The Phase Correlation Image
Alignment Method*, 1975) under Hann's window, and its parts of a pixel by climbing the correlation
(Guizar-Sicairos, Thurman and Fienup, *Efficient Subpixel Image Registration Algorithms*, 2008).
Repeating both on the part the frames share, and the limit on chance, are Baryon's own.
The rules for NaN, for the edge and for the clamps are Baryon's own.

## How it is checked

`crates/driver/tests/build/image_transforms.rs` makes 200 moves of small pictures of noise: ten
transforms, two of them perspectives, with every kernel and clamp, with holes, and with
`conserve_flux`. Each new pixel is compared with a NumPy program written from the papers' formulas,
to 1 part in a billion. `Transform.resizing` gives `Image.resize`'s pixels, which are Pillow's, to
3 parts in a million of white in `f32`. 45 transforms from points, exact and with scatter, are
SciPy's `least_squares` to 1e-5 pixels at the corners of a frame of 2000 by 1500. `match_stars` pairs drawn frames that are turned,
scaled, mirrored, half and a quarter shared, with missing and false stars and with 3 to 12 stars: no
match is wrong, and frames that share no star are all refused. `match_frames` finds drawn planets and ground to 0.05 to 1 pixel by their noise, and refuses 20 pairs of
unrelated ground. A flat field with holes stays flat to 13 digits. The tables
above are printed again and compared, and every program on this page is run.
