# Image stretches and normalizations: `astrobaryon.visualization`

`astrobaryon.visualization` is AstroPy's image stretches, intervals and normalizations with
AstroPy's names (roadmap 4.2.10.1): the steps that turn an image's values into the 0 to 1 a
colormap reads. An *interval* picks the display's limits from the image, the value that will be
darkest and the value that will be brightest, and scales the image so they fall on 0 and 1. A
*stretch* then maps 0 to 1 onto 0 to 1 again, bending the scale to bring out faint or bright
parts. `ImageNormalize` holds both, and `imshow_norm` draws an image through one with
[byplot](plotting.md).

```python
import byplot as plt
from astrobaryon.visualization import LogStretch, MinMaxInterval, PercentileInterval
from astrobaryon.visualization import SqrtStretch, ZScaleInterval, imshow_norm, simple_norm


def main() -> Raises[None, OSError | ValueError]:
    image: Array[f64, 2] = Array.zeros((4, 4))
    for i in range(4):
        for j in range(4):
            image[i, j] = 100.0 + float((7 * i + 3 * j) % 5)
    image[2, 1] = 900.0
    print(MinMaxInterval().get_limits(image))
    low, high = ZScaleInterval().get_limits(image)
    print(f"{low:.6f} {high:.6f}")
    print(PercentileInterval(90.0).get_limits(image))
    print(SqrtStretch()(Array([0.0, 0.25, 1.0])))
    transform = LogStretch() + MinMaxInterval()
    print(transform(Array([100.0, 104.0, 900.0])))
    norm = simple_norm(image, "sqrt", percent=99.0)
    print(norm.vmin, norm.vmax)
    print(norm(Array([102.0, 500.0])))
    fig = plt.subplots()
    imshow_norm(image, fig.axes[0], interval=ZScaleInterval(), stretch=SqrtStretch())
    fig.savefig("star.svg")
```

It prints, as AstroPy does:

```text
(100.0, 900.0)
100.000000 114.214286
(100.0, 303.0)
[0.  0.5 1. ]
[0.         0.25934622 1.        ]
100.0 840.3000000000005
[0.05197699 0.73506564]
```

The image is a flat sky near 100 with one bright star of 900. The minimum and maximum put the
whole sky in the bottom 1% of the scale; zscale's limits, from a line fitted to the sorted
values, keep the sky's range and let the star saturate. `LogStretch() + MinMaxInterval()`
scales by the interval first, then stretches, as `second + first` reads in AstroPy.

## Intervals

Each interval has `get_limits(values)`, which gives `(vmin, vmax)`, and is called on an image,
a row of values or both, `interval(values, clip=True)`, to give `(values - vmin) / (vmax -
vmin)`, clipped into 0 to 1 with `clip`. The limits come from the finite values alone.

| Interval | Limits |
| --- | --- |
| `MinMaxInterval()` | The minimum and maximum |
| `ManualInterval(vmin=None, vmax=None)` | Those given; a limit left out is the minimum or maximum |
| `PercentileInterval(percentile, n_samples=None)` | The middle `percentile` per cent, the same share cut from each end |
| `AsymmetricPercentileInterval(lower_percentile=None, upper_percentile=None, n_samples=None)` | The two percentiles, 0 and 100 when left out |
| `SymmetricInterval(radius=None, *, midpoint=0.0)` | `midpoint` plus and minus `radius`; without one, the smallest radius that holds every value |
| `ZScaleInterval(n_samples=1000, contrast=0.25, max_reject=0.5, min_npixels=5, krej=2.5, max_iterations=5)` | IRAF's zscale, below |

Percentiles are NumPy's linear percentiles. With `n_samples`, a percentile interval draws that
many values with replacement when there are more; the keyword `seed` makes the draw
repeatable, and without it the draw follows the clock.

`ZScaleInterval` takes up to `n_samples` finite values at an even stride and sorts them. It
fits a straight line to them against their rank, rejects the samples more than `krej` standard
deviations from it, widens each rejection by 1% of the samples on either side, and fits again,
up to `max_iterations` times or until no more are rejected. If at least `min_npixels`, and at
least `max_reject` of the samples, are left, the limits are the median minus and plus the
line's slope, divided by `contrast`, times half the samples, kept within the minimum and
maximum; otherwise they are the minimum and maximum.

Where more than half the samples are one repeated value, such as a simulated sky without noise, the
line is flat and both limits are that value. AstroPy gives the same limits for some of these images
and the minimum and maximum for others, as the rounding of its fit decides. Any noise in the image
makes the two agree; without noise, use `PercentileInterval`.

## Stretches

Each stretch is called on a number, a row of values or an image, `stretch(values, clip=True)`,
values already scaled into 0 to 1. With `clip`, values are clipped into 0 to 1 first. Each has
an `inverse`, the stretch that undoes it. A `SinhStretch` with `a` below about 0.0014 has none,
as the inverse's own `a` would be 0: `inverse` stops the program with AstroPy's message, `a must
be > 0`.

| Stretch | Formula | Inverse |
| --- | --- | --- |
| `LinearStretch(slope=1.0, intercept=0.0)` | `slope * x + intercept`, clipped again after | `LinearStretch` |
| `SqrtStretch()` | `sqrt(x)` | `SquaredStretch` |
| `SquaredStretch()` | `x * x` | `SqrtStretch` |
| `PowerStretch(a)` | `x ** a` | `PowerStretch(1 / a)` |
| `PowerDistStretch(a=1000.0)` | `(a ** x - 1) / (a - 1)` | `InvertedPowerDistStretch` |
| `LogStretch(a=1000.0)` | `log(a * x + 1) / log(a + 1)` | `InvertedLogStretch` |
| `AsinhStretch(a=0.1)` | `asinh(x / a) / asinh(1 / a)` | `SinhStretch` |
| `SinhStretch(a=1 / 3)` | `sinh(x / a) / sinh(1 / a)` | `AsinhStretch` |
| `HistEqStretch(data, values=None)` | Each value's rank among `data`'s finite values, by linear interpolation | `InvertedHistEqStretch` |
| `ContrastBiasStretch(contrast, bias)` | `(x - bias) * contrast + 0.5`, clipped after, not before | `InvertedContrastBiasStretch` |

The parameter `a` must be above zero, and `PowerDistStretch`'s must not be 1; a bad one raises
AstroPy's `ValueError`. The `inverse` of a `LinearStretch` of slope 0 panics with `float division by
zero`, where Python raises `ZeroDivisionError`. Without `clip`, the square root, a power below 1
and the logarithm make NaN of a negative value; `invalid=` puts a number there instead, as
AstroPy's does.

Adding stretches chains them: `SqrtStretch() + LogStretch()` is the logarithm, then the square
root, a `CompositeStretch`, which can also be made from a list, `CompositeStretch([first,
second])`. Adding an interval to a stretch scales first: `SqrtStretch() + ZScaleInterval()` is
a `CompositeTransform`.

## Normalizing and drawing

`ImageNormalize(data=None, interval=None, vmin=None, vmax=None, stretch=None, clip=False,
invalid=-1.0)` scales from `vmin` and `vmax`, each set from `data` by `interval`, or by the
minimum and maximum, when left out, then stretches; `stretch` is linear when left out. Calling
it, `norm(values, clip=None, invalid=None)`, scales and stretches without clipping unless
`clip` is set, and sets a missing limit from the values first, as AstroPy does. Equal limits
give zeros, and `vmin` above `vmax` raises `ValueError`. `norm.inverse(values)` maps back,
and `norm.inverse_stretch()` gives the stretch that undoes the normalization's.

`simple_norm(data, stretch="linear", *, percent=None, min_percent=None, max_percent=None,
vmin=None, vmax=None, power=1.0, log_a=1000.0, asinh_a=0.1, sinh_a=0.3, clip=False,
invalid=-1.0)` names a normalization in words: the stretch `"linear"`, `"sqrt"`, `"power"`,
`"log"`, `"asinh"` or `"sinh"`, between a central `percent`, two percentiles, given limits or
the minimum and maximum, in that order of preference. `SimpleNorm` holds the same choice to
apply to many images.

`imshow_norm(data, ax, *, interval, vmin, vmax, stretch, clip, invalid, cmap, origin, aspect)`
draws `data` on the axes `ax` through the `ImageNormalize` its keywords make and returns it;
`imshow_simple_norm(data, ax, stretch, ...)` does the same with `SimpleNorm`'s keywords. Values
below 0, such as `invalid`'s -1, take the colormap's first colour, as matplotlib's do.
`ax.colorbar(label="counts")` then has its ticks at values of `data`, closer together where the
stretch is flatter, and `ticks=` takes values of `data` too.

## Colour images

Three images of one part of the sky, taken through a red, a green and a blue filter, make one
colour image (roadmap 4.2.10.4). `make_rgb` scales and stretches each band on its own.
`make_lupton_rgb` multiplies the three bands of a pixel by one number, found by stretching their
mean, so a bright star keeps its colour instead of turning white (Lupton et al., 2004).

```python
import byplot as plt

from astrobaryon.visualization import SqrtStretch, hist, make_lupton_rgb, make_rgb


def main() -> Raises[None, ValueError | OSError]:
    red: Array[f64, 2] = Array([[0.1, 0.2, 0.4], [0.3, 9.0, 0.6], [0.2, 0.5, 0.1]])
    green = red * 0.7
    blue = red * 0.2
    lupton = make_lupton_rgb(red, green, blue, stretch=0.5, Q=8.0, filename="star.png")
    print(lupton[1, 1, :], lupton[0, 0, :])
    plain = make_rgb(red, green, blue, stretch=SqrtStretch())
    print(plain[1, 1, :], plain[0, 0, :])
    fig = plt.subplots()
    counts, edges = hist(Array([1.0, 1.5, 2.0, 2.2, 2.4, 3.0, 7.5, 8.0]), "scott", ax=fig.axes[0])
    print(counts, edges)
```

It prints:

```text
[255 178  51] [48 34  9]
[255 255 255] [26 26 26]
[6. 2.] [1.         5.45649105 9.9129821 ]
```

The star at the centre is orange in the Lupton image and in its faint surroundings alike; in the
plain one its bands are each stretched to white, since each has its own limits.

| Name | What it does |
| --- | --- |
| `make_lupton_rgb(image_r, image_g, image_b, interval=None, stretch_object=None, minimum=None, stretch=5.0, Q=8.0, filename=None)` | The colour image: an `Array[u8, 3]` of rows, columns, then red, green and blue from 0 to 255. `minimum` is black, one number or a list of three; the curve is linear up to about `stretch`, then logarithmic, sooner for a larger `Q` |
| `make_rgb(image_r, image_g, image_b, interval=None, stretch=None, filename=None)` | The colour image of bands scaled on their own, from 0 to each one's largest value unless `interval` says otherwise |
| `LuptonAsinhStretch(stretch=5.0, Q=8.0)` | The curve `make_lupton_rgb` uses, `asinh(x * Q / stretch) * 0.1 / asinh(0.1 * Q)`, called on a number, a list of values or an image in its own units. It does not clip unless told, and is not one of the stretches `ImageNormalize`, `make_rgb` and `+` take |
| `LuptonAsinhZscaleStretch(image, Q=8.0, pedestal=None)` | That curve with the width of `image`'s zscale limits as `stretch`; `image` may be a stack of three, whose mean is used |
| `LinearMapping(minimum, maximum, image)`, `AsinhMapping(minimum, stretch, Q=8.0)`, `AsinhZScaleMapping(image1, image2, image3, Q=8.0, pedestal=None)` | AstroPy's older way, which it keeps in `astropy.visualization.lupton_rgb`: a mapping whose `make_rgb_image(image_r, image_g, image_b)` makes the colour image. `intensity(image_r, image_g, image_b)` is their mean, and `map_intensity_to_uint8(I)` what each pixel of that intensity is multiplied by to reach 0 to 255, 0 where `I` is not above 0 |

`interval` is one interval for every band, or a list of three `ManualInterval`s; another kind gives
its limits by `get_limits`. `make_lupton_rgb` uses only its lower limit, as black. `filename` also
writes the image as a PNG file, row 0 at the bottom, as AstroPy writes it. A pixel that is NaN in
any band is black in a Lupton image, and that band is 0 in a plain one.

## Histograms

`hist(x, bins=10, *, ax, max_bins=100_000, range=None, color="", label="")` draws a histogram on the
byplot axes `ax` and returns the counts and the bins' edges. `bins` is a number of equal bins, an
array of edges, or a rule that fits them to the data: `"blocks"`, `"knuth"`, `"scott"` or
`"freedman"` ([the rules](astrobaryon-blocks.md)). More than `max_bins` edges raise `ValueError`.

## Cost

A stretch or interval makes one new array the size of its input and visits each value once; the
stretches and `ImageNormalize` take an image's rows on every core, so a million pixels through
`AsinhStretch` take 31 ms on one core and 8 on four. The percentile intervals copy the finite values
once and find each limit in two passes; zscale sorts at most `n_samples` values, taken at even
steps, and fits at most `max_iterations` lines through them. From 262,144 pixels on, it takes them
from an image where it lies, unless a value is not finite: its limits and an `AsinhStretch` of a
2048 by 2048 image take 0.11 s on one core and 0.03 on four, where AstroPy takes 0.04. One core is
slower than AstroPy because NumPy computes several `asinh` at a time and Baryon one, whose last
digits differ. `HistEqStretch` sorts its data once, on every core, and finds each value by bisection
among the points of one of 65,536 equal spans: making it from a 2048 by 2048 image and stretching
another takes 0.33 s on one core and 0.13 on four, where AstroPy takes 0.36.

`MinMaxInterval`, `ManualInterval` and `SymmetricInterval` read an image where it lies, and
`make_rgb` and `make_lupton_rgb` make one row of the colour image at a time, so they need no other
array of the image's size. The rows run on every core from 4,096 pixels on. Three 2048 by 2048
images give a Lupton image in 0.16 s on one core and 0.05 on four, and `make_rgb` with its default
interval takes 0.10 s and 0.03.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.visualization import SqrtStretch` and the rest | `from astrobaryon.visualization import SqrtStretch` | None |
| `stretch(values, clip, out=...)` | `stretch(values, clip)` | No `out=`; a new array always. A single number works too, where AstroPy raises |
| `SqrtStretch().inverse` | `SquaredStretch()` | AstroPy gives `PowerStretch(2)`; the values are the same |
| `SinhStretch(0.001).inverse` | Panics | AstroPy raises `ValueError` with the same message; a property that raises is not built yet |
| `HistEqStretch(constant).inverse(values)` | NaN | AstroPy raises NumPy's `ValueError`; the stretch itself is NaN in both |
| `PercentileInterval(p, n_samples)` drawing | The same, with `seed=` | The draw comes from Baryon's `Philox` generator, not NumPy's global one, so the sample differs |
| `interval + stretch` | Not built | It stretches first, then scales, which AstroPy allows but rarely means; `stretch + interval` is built |
| `ImageNormalize(stretch=CompositeStretch(...))` | Not built | A simple stretch only |
| `norm(values)` | A plain array | AstroPy gives a masked array whose mask is empty for a plain image |
| `norm.inverse(values)` before the limits are set | `ValueError` | AstroPy raises `TypeError` |
| `imshow_norm(data, ax=None, **kwargs)` | `imshow_norm(data, ax, ...)` | The axes are required; the norm alone is returned, not matplotlib's image too; byplot's `cmap`, `origin` and `aspect` only |
| `simple_norm(data, "log", 2.0)` | `simple_norm(data, "log", power=2.0)` | The arguments after `stretch` are keywords, as AstroPy 7.1 started asking |
| `make_lupton_rgb(..., output_dtype=float)`, `make_rgb(..., output_dtype=float)` | Not built | Bytes only, AstroPy's default |
| `interval=[ManualInterval(), MinMaxInterval(), ZScaleInterval()]` | A list of three `ManualInterval`s | A list holds one type: `ManualInterval(low, high)` takes the limits of another kind |
| `filename="sky.jpg"` | `ValueError` | PNG files only, where matplotlib writes other formats too |
| `LuptonAsinhStretch(stretch=0)` | `ValueError` | AstroPy raises `ZeroDivisionError` |
| `LuptonAsinhStretch().inverse` | Not provided | AstroPy's is None |
| `LuptonAsinhStretch() + other`, `ImageNormalize(stretch=LuptonAsinhStretch())`, `make_rgb(stretch=LuptonAsinhStretch())` | Not provided | It works on the image's own units, not on values scaled into 0 to 1; use `make_lupton_rgb`, or call it on the image |
| `hist(x, "scott")` on the current axes | `hist(x, "scott", ax=ax)` | The axes are required; the bars are not returned, and of matplotlib's keywords only `range`, `color` and `label` are built |
| A masked array as `values` | Not built | Arrays of floats; NaN marks a missing value |
| No finite value in an interval | `ValueError` with NumPy's message | NumPy raises `IndexError` for the percentiles and zscale |

## Validation

`crates/driver/tests/build/astrobaryon_visualization.rs` checks the module against 760 random cases
that `tests/fixtures/visualization/record.py` recorded with AstroPy 8.0.3: 300 stretches and
inverses with and without clipping and with `invalid`, 80 chains of two or three stretches, 120
intervals, 120 zscale limits of sky-like rows of up to 2500 values with stars, gradients and NaN
and every parameter varied, 80 `ImageNormalize`s and 60 `simple_norm`s on small images. Every value
has AstroPy's bits, but zscale's limits, within 1e-14 relative (2e-15 seen), the bound the chief
designer approved (2026-12-20): NumPy fits zscale's line by LAPACK's singular value decomposition,
AstroBaryon by centred sums. The recorder runs NumPy on Baryon's [correctly rounded
functions](array-functions.md#correct-rounding); on macOS every value is still checked within 1e-14
relative (roadmap 3.31.3), as `asinh` is the platform's. The errors and the page's example are
checked too.

`tests/fixtures/astrobaryon_colour_images/record.py` recorded 72 cases of the colour images and
Lupton stretches with AstroPy 8.0.3, on images with stars, noise below 0, NaN and infinite pixels.
Every byte and value is AstroPy's on Linux, but for what zscale's limits decide, where a byte may
differ by 1 and the stretch by 1e-14, since NumPy fits zscale's line through LAPACK. Elsewhere
`asinh` is the system's, and a byte may differ by 1 as well.
