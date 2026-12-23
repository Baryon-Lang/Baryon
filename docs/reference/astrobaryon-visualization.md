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

### Cost

A stretch or interval makes one new array the size of its input and visits each value once;
the percentile intervals copy the finite values once and select both limits in that copy; zscale
sorts its values, `O(n log n)`, and fits at most `max_iterations` lines through at most
`n_samples` values. `HistEqStretch` sorts its data once and finds each value by bisection. For
a 2048 by 2048 image the percentile limits take 0.06 s, as AstroPy's do, and `HistEqStretch`
0.25 s, where AstroPy takes 0.08 s.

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
| `imshow_norm(data, ax=None, **kwargs)` | `imshow_norm(data, ax, ...)` | The axes are required; the norm alone is returned, not matplotlib's image too; byplot's `cmap`, `origin` and `aspect` only, and a colorbar reads in normalized units, not the image's |
| `simple_norm(data, "log", 2.0)` | `simple_norm(data, "log", power=2.0)` | The arguments after `stretch` are keywords, as AstroPy 7.1 started asking |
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
