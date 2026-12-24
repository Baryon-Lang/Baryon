# From a raw frame to a catalog

This page measures one image from start to finish, as you would with Photutils: take away the sky,
find the sources, split those that touch, measure each one, fit the stars, check the answer, and
look at one galaxy. It is written for an astronomer who knows Photutils and is new to Baryon. You
need no Baryon beyond the [beginner's guide](README.md); what differs from Python is pointed out
where it first matters.

The [photometry page](astronomy-photometry.md) shows each of these tools by itself. Here each step
works on what the step before found, on an image with the usual troubles: a sky that slopes, noise,
galaxies among the stars, stars that touch, and pixels that do not work. The Python program at the
[end of the page](#7-the-same-survey-in-python) prints the same lines from the same frame, run with
AstroPy 8.0.3 and Photutils 3.2.0, and every Baryon program is built and run in CI as shown.

## 1. A frame to measure

This program draws 400 by 400 pixels with 120 stars and 10 galaxies and saves them as `frame.fits`.
It writes the stars it drew to `truth.csv`, to check the answer with later. If you have a frame of
your own, use it instead and skip to [step 2](#2-take-the-sky-away).

File `draw/main.byn`:

```python
"""Draw a field of stars and galaxies as a camera would record it, and note what is in it."""

from random import Philox

from astrobaryon.modeling.models import Sersic2D
from astrobaryon.nddata import CCDData
from photutils.datasets import apply_poisson_noise, make_model_image, make_noise_image
from photutils.psf import CircularGaussianPRF

SIDE: Final = 400  # rows and columns
STARS: Final = 120


def main() -> Raises[None, OSError | ValueError]:
    draw = Philox(11)
    x: Array[f64, 1] = Array.zeros(STARS)
    y: Array[f64, 1] = Array.zeros(STARS)
    flux: Array[f64, 1] = Array.zeros(STARS)
    for k in range(STARS):
        x[k] = 399.0 * draw.uniform()
        y[k] = 399.0 * draw.uniform()
        flux[k] = min(400.0 / (1.0 - draw.uniform()), 100000.0)  # many faint, few bright
    for k in range(0, 10, 2):  # five close pairs
        x[k + 1] = x[k] + 6.0
        y[k + 1] = y[k] + 3.0
        flux[k] = 12000.0
        flux[k + 1] = 5000.0
    stars = {"x_0": x.copy(), "y_0": y.copy(), "flux": flux.copy()}
    light = make_model_image(
        (SIDE, SIDE), CircularGaussianPRF(fwhm=3.0), stars, model_shape=(25, 25),
    )
    for _ in range(10):
        galaxy = Sersic2D(
            amplitude=20.0 + 40.0 * draw.uniform(), r_eff=3.0 + 4.0 * draw.uniform(), n=1.0,
            x_0=399.0 * draw.uniform(), y_0=399.0 * draw.uniform(),
            ellip=0.6 * draw.uniform(), theta=3.0 * draw.uniform(),
        )
        for i in range(SIDE):
            for j in range(SIDE):
                light[i, j] += galaxy(f64(j), f64(i))
    for i in range(SIDE):
        for j in range(SIDE):
            light[i, j] += 200.0 + 0.1 * f64(j) + 0.05 * f64(i)  # a sky that slopes
    read_noise = make_noise_image((SIDE, SIDE), mean=0.0, stddev=5.0, seed=1)
    frame = apply_poisson_noise(light, seed=2) + read_noise

    bad = frame < 0.0
    for i in range(SIDE):
        bad[i, 133] = True  # a dead column
        frame[i, 133] = 0.0
    for _ in range(30):
        i = int(400.0 * draw.uniform())
        j = int(400.0 * draw.uniform())
        bad[i, j] = True  # a pixel that is always full
        frame[i, j] = 65535.0
    CCDData(frame, mask=bad, unit="electron").write("frame.fits", overwrite=True)
    DataFrame({"x": x, "y": y, "flux": flux}).to_csv("truth.csv")
    print("wrote frame.fits and truth.csv")
```

```text
$ baryon run draw
wrote frame.fits and truth.csv
```

The five pairs are 6.7 pixels apart, a little over twice a star's width. The mask marks 430 pixels:
a dead column, which reads 0, and 30 single pixels that always read 65535.

- **Every variable keeps one type.** `x` holds decimal numbers, so its type is written once where it
  starts: `Array[f64, 1]`, an array with one axis. The compiler works out most other types.
- **Loops over pixels are fine.** They compile to machine code, so there is no need to turn them
  into array expressions as in NumPy.
- **`main` says how it can fail.** `Raises[None, OSError | ValueError]` means that it returns
  nothing and may raise those two errors. Leave one out and the compiler names it.

## 2. Take the sky away

The survey is one program in several files, one for each step. The first step reads the frame,
measures the sky in boxes of 50 pixels without the bad pixels, and works out the error of every
pixel.

File `survey/prepare.byn`:

```python
"""From a frame to an image fit to measure: sky taken away, an error for every pixel."""

from astrobaryon.convolution import KernelSizeError, convolve
from astrobaryon.nddata import CCDData
from photutils.background import Background2D, MedianBackground
from photutils.segmentation import make_2dgaussian_kernel
from photutils.utils import calc_total_error


class Prepared(Struct):
    """An image ready to be measured, in electrons."""

    data: Array[f64, 2]  # the light, without the sky
    noise: Array[f64, 2]  # the sky's noise at each pixel
    error: Array[f64, 2]  # the noise of the sky and of the light itself
    smooth: Array[f64, 2]  # `data` smoothed, to find things in
    mask: Array[bool, 2]  # True for a bad pixel


def bad_pixels(mask: Array[bool, 2] | None, data: Array[f64, 2]) -> Array[bool, 2]:
    """The frame's mask, or its NaN pixels when it has none."""
    if mask is None:
        return data != data
    return mask.copy()


def prepare(
    path: str,
) -> Raises[Prepared, IndexError | KernelSizeError | KeyError | OSError | ValueError]:
    """Reads the frame at `path` and takes away its sky."""
    frame = CCDData.read(path)
    mask = bad_pixels(frame.mask, frame.data)
    sky = Background2D(
        frame.data, (50, 50), mask=mask, filter_size=(3, 3), bkg_estimator=MedianBackground(),
    )
    print(f"sky {sky.background_median:.1f}, noise {sky.background_rms_median:.2f}")
    noise = sky.background_rms
    data = frame.data - sky.background
    error = calc_total_error(data, noise, 1.0)
    smooth = convolve(data, make_2dgaussian_kernel(3.0, 5), mask=mask)
    return Prepared(data, noise, error, smooth, mask)
```

File `survey/main.byn`:

```python
"""Measure every source of a frame."""

from astrobaryon.convolution import KernelSizeError
from prepare import prepare


def main() -> Raises[None, IndexError | KernelSizeError | KeyError | OSError | ValueError]:
    image = prepare("frame.fits")
    print("bad pixels:", image.mask.sum())
```

```text
$ baryon run survey
sky 230.0, noise 16.05
bad pixels: 430
```

The sky was drawn at 200 to 260 electrons. Noise of 16 is what to expect from it: the square root of
230 electrons plus the camera's 5 squared.

- **`Prepared` is a `Struct`**, much like a Python dataclass. The steps after this one take it
  whole, so the data, its error and its mask cannot get separated.
- **A mask may be missing**, and the type says so: `frame.mask` is an array or `None`. `bad_pixels`
  has to deal with `None` before it can use the array. That check cannot be forgotten, because the
  program does not compile without it.
- **`calc_total_error(data, noise, 1.0)`** adds the light's own noise to the sky's. The last number
  is the gain: 1 here because the frame is in electrons.
- **Pass the mask to every step.** A pixel that reads 65535 would otherwise become a bright source.

## 3. Find and measure every source

File `survey/sources.byn`:

```python
"""Find every source of a prepared image, split those that touch and measure each."""

from photutils.segmentation import SourceCatalog, deblend_sources, detect_sources
from prepare import Prepared


def measure_sources(
    image: Prepared,
) -> Raises[SourceCatalog | None, IndexError | RuntimeError | ValueError]:
    """The catalog of `image`, or None when nothing rises above its noise."""
    found = detect_sources(image.smooth, 1.5 * image.noise, 10, mask=image.mask)
    if found is None:
        return None
    split = deblend_sources(image.smooth, found, 10, n_levels=32, contrast=0.001)
    print(f"{found.n_labels} groups of pixels hold {split.n_labels} sources")
    return SourceCatalog(
        image.data, split, convolved_data=image.smooth, error=image.error, mask=image.mask,
        local_bkg_width=24,
    )


def print_bright(sources: SourceCatalog) -> Raises[None, ValueError]:
    """Prints the sources of more than 10,000 electrons, a line for each."""
    bright = sources[sources.kron_flux > 10000.0]
    half_light = bright.flux_radius(0.5)
    print("label      x      y  Kron flux    error  half-light  ellipticity")
    for k in range(len(bright.labels)):
        print(
            f"{bright.labels[k]:5d} {bright.x_centroid[k]:6.1f} {bright.y_centroid[k]:6.1f} "
            f"{bright.kron_flux[k]:10.0f} {bright.kron_flux_err[k]:8.0f} "
            f"{half_light[k]:11.2f} {bright.ellipticity[k]:12.2f}"
        )
```

The main program grows by a few lines:

File `survey/main.byn`:

```python
"""Measure every source of a frame."""

from astrobaryon.convolution import KernelSizeError
from prepare import prepare
from sources import measure_sources, print_bright


def main() -> Raises[
    None, IndexError | KernelSizeError | KeyError | OSError | RuntimeError | ValueError
]:
    image = prepare("frame.fits")
    print("bad pixels:", image.mask.sum())
    sources = measure_sources(image)
    if sources is None:
        print("nothing found")
        return
    print_bright(sources)
    sources.to_table().to_csv("sources.csv")
```

```text
$ baryon run survey
sky 230.0, noise 16.05
bad pixels: 430
68 groups of pixels hold 73 sources
label      x      y  Kron flux    error  half-light  ellipticity
   29  194.6  159.1      13914      202        1.64         0.10
   45  131.0  292.5      23134      192        1.37         0.39
   48  359.4  313.2      10723      499        4.98         0.27
   53   98.7  349.9      13759      528        5.81         0.19
   54  341.1  351.6      12274      395        4.01         0.46
   62  176.0  390.1      37569      254        1.55         0.02
   64   47.4  115.2      12349      191        1.63         0.06
   66  322.5  159.6      13993      215        1.78         0.20
   68  255.9  177.4      11907      196        1.57         0.07
   70  355.8  236.8      11949      198        1.57         0.03
   72   50.7  273.2      12306      194        1.61         0.03
```

Look at the list as you would at any catalog:

- **Sources 48, 53 and 54 are galaxies.** Half their light lies within 4.0 to 5.8 pixels, against
  1.6 for a star.
- **Sources 64 to 72 are the pairs**, split by `deblend_sources`, which gives the pieces new labels
  at the end of the list. Of each pair only the brighter star passes the limit of 10,000.
- **Source 45 is wrong.** It is a star that lies on the dead column, cut in two: the rest of it is
  source 46, with 6,053 electrons. It was drawn with 38,931, and both parts together hold 29,000. An
  ellipticity of 0.39 with a small half-light radius is the hint. The next step does better.

`sources.csv` holds every source with Photutils' default columns, the flags included.

- **`sources[sources.kron_flux > 10000.0]`** chooses sources by a condition, as in Photutils.
- **Measurements are plain arrays** where Photutils gives a `Quantity` in pixels or degrees, so
  there is no `.value` to write.
- **A function can read what it is given, not change it**, unless the parameter's type says
  otherwise. So `main` can hand the same `image` to step after step, uncopied, and know it stays as
  it was.

## 4. Fit the stars

A circle adds up whatever falls inside it. A fit compares the pixels with the known shape of a star,
so it can tell two neighbours apart and can do without the pixels that are missing. This step does
both, for comparison.

File `survey/stars.byn`:

```python
"""Measure the stars of a prepared image: in circles, and by fitting the shape of a star."""

from math import pi

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.stats import SigmaClip
from photutils.aperture import AperturePhotometry, ApertureStats, CircularAnnulus, CircularAperture
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, PSFInitParams, PSFPhotometry, SourceGrouper
from prepare import Prepared


class Stars(Struct):
    """The stars found, one place in each array for each."""

    x: Array[f64, 1]  # the fitted column
    y: Array[f64, 1]  # the fitted row
    flux: Array[f64, 1]  # the fitted light, in electrons
    flux_err: Array[f64, 1]  # its 1-sigma error
    circle_flux: Array[f64, 1]  # the light within 4 pixels, less the sky around
    group_size: Array[i64, 1]  # how many stars were fitted together
    flags: Array[i64, 1]  # 0 for a clean fit


def measure_stars(
    image: Prepared,
) -> Raises[Stars | None, IndexError | NonFiniteValueError | RuntimeError | ValueError]:
    """The stars of `image`, or None when there are none."""
    found = DAOStarFinder(80.0, 3.0, min_separation=4.0)(image.data, mask=image.mask)
    if found is None:
        return None
    x = found["x_centroid"].copy()
    y = found["y_centroid"].copy()

    places = [(a, b) for a, b in zip(x, y)]
    ring = ApertureStats(
        image.data, CircularAnnulus(places, 8.0, 12.0), mask=image.mask, sigma_clip=SigmaClip(3.0),
    )
    circle = AperturePhotometry(image.data, CircularAperture(places, 4.0), mask=image.mask)
    circle_flux = circle.flux - ring.median * pi * 4.0 ** 2

    photometry = PSFPhotometry(
        CircularGaussianPRF(fwhm=3.0), (5, 5), grouper=SourceGrouper(8.0), aperture_radius=4.0,
    )
    fitted = photometry(
        image.data, error=image.error, mask=image.mask, init_params=PSFInitParams(x, y),
    )
    if fitted is None:
        return None
    return Stars(
        fitted["x_fit"].copy(), fitted["y_fit"].copy(), fitted["flux_fit"].copy(),
        fitted["flux_err"].copy(), circle_flux, fitted["group_size"].copy(),
        fitted["flags"].copy(),
    )


def print_grouped(stars: Stars) -> None:
    """Prints the stars that were fitted with a neighbour, and the brightest."""
    print("     x      y        fit    error     circle  neighbours  flags")
    for k in range(len(stars.x)):
        if stars.group_size[k] > 1 or stars.flux[k] > 20000.0:
            print(
                f"{stars.x[k]:6.1f} {stars.y[k]:6.1f} {stars.flux[k]:10.0f} "
                f"{stars.flux_err[k]:8.0f} {stars.circle_flux[k]:10.0f} "
                f"{stars.group_size[k] - 1:11d} {stars.flags[k]:6d}"
            )
```

`SourceGrouper(8.0)` fits stars within 8 pixels of each other together. `min_separation=4.0` matters
for the pairs: without it the finder keeps only the brighter of two stars closer than 2.5 times the
width, 7.5 pixels here.

- **Table columns are copied out**, as in `found["x_centroid"].copy()`. A column belongs to its
  table, and the compiler says where the copy is needed if you forget it. [Ownership errors and how
  to fix them](ownership-rules.md) explains the rule.
- **A list of places** is written as a loop in brackets, or as `list(zip(x, y))`.

## 5. Check the answer

With real data you would compare with a published catalog. Here the drawn stars are known, so the
check reads them back.

File `survey/check.byn`:

```python
"""Compare measured stars with the ones that were drawn."""

from stats import median

from stars import Stars


class Truth(Struct):
    """A row of `truth.csv`: a star that was drawn."""

    x: f64
    y: f64
    flux: f64


def compare(stars: Stars) -> Raises[None, OSError | ValueError]:
    """Prints how close `stars` come to the drawn stars of `truth.csv`."""
    truth: DataFrame[Truth] = DataFrame.read_csv("truth.csv")
    fit_off: list[f64] = []
    circle_off: list[f64] = []
    within = 0
    for k in range(len(stars.x)):
        for true in truth.itertuples():
            if (stars.x[k] - true.x) ** 2 + (stars.y[k] - true.y) ** 2 < 0.25:
                fit_off.append(abs(stars.flux[k] / true.flux - 1.0))
                circle_off.append(abs(stars.circle_flux[k] / true.flux - 1.0))
                if abs(stars.flux[k] - true.flux) < 2.0 * stars.flux_err[k]:
                    within += 1
    print(f"{len(fit_off)} of {len(stars.x)} are drawn stars, {within} within 2 sigma")
    print(f"typical error: fit {100.0 * median(Array(fit_off)):.1f}%, "
          f"circle {100.0 * median(Array(circle_off)):.1f}%")
```

File `survey/main.byn`:

```python
"""Measure every source of a frame."""

from astrobaryon.convolution import KernelSizeError
from astrobaryon.modeling.fitting import NonFiniteValueError
from check import compare
from prepare import prepare
from sources import measure_sources, print_bright
from stars import measure_stars, print_grouped


def main() -> Raises[
    None, IndexError | KernelSizeError | KeyError | NonFiniteValueError | OSError | RuntimeError
    | ValueError
]:
    image = prepare("frame.fits")
    print("bad pixels:", image.mask.sum())
    sources = measure_sources(image)
    if sources is None:
        print("nothing found")
        return
    print_bright(sources)
    sources.to_table().to_csv("sources.csv")
    stars = measure_stars(image)
    if stars is None:
        print("no stars")
        return
    print_grouped(stars)
    compare(stars)
```

```text
$ baryon run survey
sky 230.0, noise 16.05
bad pixels: 430
68 groups of pixels hold 73 sources
label      x      y  Kron flux    error  half-light  ellipticity
   29  194.6  159.1      13914      202        1.64         0.10
   45  131.0  292.5      23134      192        1.37         0.39
   48  359.4  313.2      10723      499        4.98         0.27
   53   98.7  349.9      13759      528        5.81         0.19
   54  341.1  351.6      12274      395        4.01         0.46
   62  176.0  390.1      37569      254        1.55         0.02
   64   47.4  115.2      12349      191        1.63         0.06
   66  322.5  159.6      13993      215        1.78         0.20
   68  255.9  177.4      11907      196        1.57         0.07
   70  355.8  236.8      11949      198        1.57         0.03
   72   50.7  273.2      12306      194        1.61         0.03
     x      y        fit    error     circle  neighbours  flags
  47.4  115.2      11956      140      12004           1      0
  53.4  118.2       5091      107       5260           1      0
 322.6  159.9      12200      144      12500           1      0
 328.7  162.8       4982      111       5030           1      0
 255.8  177.4      11921      143      11649           1      0
 261.9  180.4       5074      111       5086           1      0
 355.7  236.7      11875      143      11791           1      0
 361.7  239.7       4944      110       5034           1      0
  50.7  273.2      11946      142      11938           1      0
  56.6  276.2       5119      110       5057           1      0
 132.2  292.5      38843      280      28358           0      1
 176.0  390.1      37339      221      36917           0      0
49 of 53 are drawn stars, 45 within 2 sigma
typical error: fit 2.0%, circle 3.7%
```

- **The star on the dead column is right.** The fit gives 38,843 ± 280 where 38,931 were drawn, and
  the circle 28,358. Flag 1 says that some of its pixels were missing.
- **The pairs come out at 12,000 and 5,000** to within about two errors.
- **Four of the 53 are not stars.** They are the middles of four galaxies, which are bright enough
  for the finder. The half-light radii of step 3 tell them apart: 2.8 pixels or more for these,
  about 1.6 for a star.
- **45 of 49 stars are within two errors**, where perfect errors would give about 47. The errors
  count the noise of the pixels alone. They know nothing of a mistake in the sky's level, or of a
  star too faint to be found under a brighter one.

**Reading a table into a type.** `Truth` names the columns of `truth.csv` and their types, and
`read_csv` checks the file against it. A missing column is an error when the file is read, not a
surprise later on.

## 6. Look at one galaxy

A catalog gives a galaxy two numbers for its shape. Two tools say more. *Isophotes* are ellipses of
equal brightness, fitted one inside the other, and show how the shape changes from the middle
outward. A Sérsic profile is one formula for the whole galaxy, whose index says how steeply the
light falls: 1 for a disc, about 4 for an elliptical galaxy.

The galaxy is source 42, a flat one near column 291 and row 276. It was drawn with a half-light
radius of 5.0 pixels, index 1, ellipticity 0.57 and an angle of 32 degrees.

File `survey/galaxy.byn`:

```python
"""Look at one galaxy of a prepared image: its ellipses, and the Sersic profile that fits it."""

from math import pi

from astrobaryon import units as u
from astrobaryon.modeling.fitting import NonFiniteValueError, TRFLSQFitter
from astrobaryon.modeling.models import Sersic2D
from photutils.isophote import Ellipse, EllipseGeometry
from photutils.segmentation import SourceCatalog
from prepare import Prepared

HALF: Final = 40  # the cutout reaches this many pixels each way


def measure_galaxy(
    image: Prepared, sources: SourceCatalog, label: int,
) -> Raises[None, IndexError | NonFiniteValueError | ValueError]:
    """Prints the shape of the source `label`, which lies at least `HALF` pixels from the edges."""
    source = sources.select_label(label)
    x = source.x_centroid[0]
    y = source.y_centroid[0]
    left = int(x) - HALF
    bottom = int(y) - HALF
    data = image.data[bottom:bottom + 2 * HALF, left:left + 2 * HALF].copy()
    error = image.error[bottom:bottom + 2 * HALF, left:left + 2 * HALF].copy()
    angle = source.orientation[0]

    start = EllipseGeometry(x - f64(left), y - f64(bottom), 6.0, source.ellipticity[0], angle)
    rings = Ellipse(data, geometry=start).fit_image(min_sma=3.0, max_sma=20.0, step=0.4)
    table = rings.to_table()
    for ring in table.itertuples():
        print(f"{ring.sma:5.1f} px: brightness {ring.intensity:6.1f} "
              f"+/- {ring.intensity_err:3.1f}, "
              f"ellipticity {ring.ellipticity:.2f}, angle {ring.orientation:4.0f}")

    rows: Array[f64, 2] = Array.zeros((2 * HALF, 2 * HALF))
    columns: Array[f64, 2] = Array.zeros((2 * HALF, 2 * HALF))
    for i in range(2 * HALF):
        for j in range(2 * HALF):
            rows[i, j] = f64(i)
            columns[i, j] = f64(j)
    guess = Sersic2D(
        amplitude=50.0, r_eff=source.flux_radius(0.5)[0], n=1.5, x_0=start.x_center,
        y_0=start.y_center,
        ellip=source.ellipticity[0], theta=angle.to(u.rad).value,
    )
    fit = TRFLSQFitter()(guess, columns, rows, data, weights=1.0 / error)
    print(f"fit: half-light radius {fit.r_eff.value:.2f} px, index {fit.n.value:.2f}, "
          f"ellipticity {fit.ellip.value:.2f}, angle {fit.theta.value * 180.0 / pi:.0f}")
```

File `survey/main.byn`:

```python
"""Measure every source of a frame."""

from astrobaryon.convolution import KernelSizeError
from astrobaryon.modeling.fitting import NonFiniteValueError
from check import compare
from galaxy import measure_galaxy
from prepare import prepare
from sources import measure_sources, print_bright
from stars import measure_stars, print_grouped


def main() -> Raises[
    None, IndexError | KernelSizeError | KeyError | NonFiniteValueError | OSError | RuntimeError
    | ValueError
]:
    image = prepare("frame.fits")
    print("bad pixels:", image.mask.sum())
    sources = measure_sources(image)
    if sources is None:
        print("nothing found")
        return
    print_bright(sources)
    sources.to_table().to_csv("sources.csv")
    stars = measure_stars(image)
    if stars is None:
        print("no stars")
        return
    print_grouped(stars)
    compare(stars)
    measure_galaxy(image, sources, 42)
```

```text
$ baryon run survey
sky 230.0, noise 16.05
bad pixels: 430
68 groups of pixels hold 73 sources
label      x      y  Kron flux    error  half-light  ellipticity
   29  194.6  159.1      13914      202        1.64         0.10
   45  131.0  292.5      23134      192        1.37         0.39
   48  359.4  313.2      10723      499        4.98         0.27
   53   98.7  349.9      13759      528        5.81         0.19
   54  341.1  351.6      12274      395        4.01         0.46
   62  176.0  390.1      37569      254        1.55         0.02
   64   47.4  115.2      12349      191        1.63         0.06
   66  322.5  159.6      13993      215        1.78         0.20
   68  255.9  177.4      11907      196        1.57         0.07
   70  355.8  236.8      11949      198        1.57         0.03
   72   50.7  273.2      12306      194        1.61         0.03
     x      y        fit    error     circle  neighbours  flags
  47.4  115.2      11956      140      12004           1      0
  53.4  118.2       5091      107       5260           1      0
 322.6  159.9      12200      144      12500           1      0
 328.7  162.8       4982      111       5030           1      0
 255.8  177.4      11921      143      11649           1      0
 261.9  180.4       5074      111       5086           1      0
 355.7  236.7      11875      143      11791           1      0
 361.7  239.7       4944      110       5034           1      0
  50.7  273.2      11946      142      11938           1      0
  56.6  276.2       5119      110       5057           1      0
 132.2  292.5      38843      280      28358           0      1
 176.0  390.1      37339      221      36917           0      0
49 of 53 are drawn stars, 45 within 2 sigma
typical error: fit 2.0%, circle 3.7%
  3.1 px: brightness   93.4 +/- 2.1, ellipticity 0.57, angle   27
  4.3 px: brightness   59.4 +/- 1.7, ellipticity 0.54, angle   34
  6.0 px: brightness   39.5 +/- 2.2, ellipticity 0.59, angle   34
  8.4 px: brightness   14.2 +/- 2.2, ellipticity 0.56, angle   24
 11.8 px: brightness    4.6 +/- 1.7, ellipticity 0.56, angle   24
 16.5 px: brightness    3.9 +/- 1.4, ellipticity 0.56, angle   24
fit: half-light radius 5.26 px, index 1.08, ellipticity 0.59, angle 29
```

The profile finds the half-light radius and the ellipticity to within 6%, and the angle to 3 degrees.
The ellipses agree with it from 3 to 6 pixels. From 8 pixels outward their shape no longer changes:
the light there is as faint as the noise of one pixel, so each ellipse keeps the shape of the last
one that could be fitted.

- **The catalog gives the first guess**: the centre, the ellipticity and the angle. An ellipse fit
  needs a start that is roughly right, and a semimajor axis where the galaxy is well above the
  noise. Started at 20 pixels, it would find nothing.
- **`sources.select_label(42)`** is a catalog of one source, so its values are arrays of one number:
  `source.x_centroid[0]`.
- **`data[...].copy()`** cuts the galaxy out. A slice is a view of the image, and the fits need an
  image of their own.
- **`rows` and `columns`** hold the place of every pixel, which NumPy's `np.indices` gives in
  Python.

## 7. The same survey in Python

```python
import numpy as np
from astropy.convolution import convolve
from astropy.modeling.fitting import TRFLSQFitter
from astropy.modeling.models import Sersic2D
from astropy.nddata import CCDData
from astropy.stats import SigmaClip
from astropy.table import Table
from photutils.aperture import AperturePhotometry, ApertureStats, CircularAnnulus, CircularAperture
from photutils.background import Background2D, MedianBackground
from photutils.detection import DAOStarFinder
from photutils.isophote import Ellipse, EllipseGeometry
from photutils.psf import CircularGaussianPRF, PSFPhotometry, SourceGrouper
from photutils.segmentation import (
    SourceCatalog, deblend_sources, detect_sources, make_2dgaussian_kernel,
)
from photutils.utils import calc_total_error

frame = CCDData.read("frame.fits")
mask = frame.mask
sky = Background2D(frame.data, (50, 50), mask=mask, filter_size=(3, 3),
                   bkg_estimator=MedianBackground())
print(f"sky {sky.background_median:.1f}, noise {sky.background_rms_median:.2f}")
data = frame.data - sky.background
error = calc_total_error(data, sky.background_rms, 1.0)
smooth = convolve(data, make_2dgaussian_kernel(3.0, size=5), mask=mask)
print("bad pixels:", mask.sum())

found = detect_sources(smooth, 1.5 * sky.background_rms, 10, mask=mask)
split = deblend_sources(smooth, found, 10, n_levels=32, contrast=0.001)
print(f"{found.n_labels} groups of pixels hold {split.n_labels} sources")
sources = SourceCatalog(data, split, convolved_data=smooth, error=error, mask=mask,
                        local_bkg_width=24)
sources.to_table().write("sources.csv", overwrite=True)
bright = sources[sources.kron_flux > 10000.0]
half_light = bright.flux_radius(0.5)
print("label      x      y  Kron flux    error  half-light  ellipticity")
for k in range(len(bright.labels)):
    print(f"{bright.labels[k]:5d} {bright.x_centroid[k]:6.1f} {bright.y_centroid[k]:6.1f} "
          f"{bright.kron_flux[k]:10.0f} {bright.kron_flux_err[k]:8.0f} "
          f"{half_light[k].value:11.2f} {bright.ellipticity[k].value:12.2f}")

start = DAOStarFinder(80.0, 3.0, min_separation=4.0)(data, mask=mask)
places = np.transpose([start["x_centroid"], start["y_centroid"]])
ring = ApertureStats(data, CircularAnnulus(places, 8.0, 12.0), mask=mask,
                     sigma_clip=SigmaClip(3.0))
circle = AperturePhotometry(data, CircularAperture(places, 4.0), mask=mask)
circle_flux = circle.flux - ring.median * np.pi * 4.0 ** 2
photometry = PSFPhotometry(CircularGaussianPRF(fwhm=3.0), (5, 5), grouper=SourceGrouper(8.0),
                           aperture_radius=4.0)
init = Table({"x": start["x_centroid"], "y": start["y_centroid"]})
stars = photometry(data, error=error, mask=mask, init_params=init)
print("     x      y        fit    error     circle  neighbours  flags")
for row, light in zip(stars, circle_flux):
    if row["group_size"] > 1 or row["flux_fit"] > 20000.0:
        print(f"{row['x_fit']:6.1f} {row['y_fit']:6.1f} {row['flux_fit']:10.0f} "
              f"{row['flux_err']:8.0f} {light:10.0f} "
              f"{row['group_size'] - 1:11d} {row['flags']:6d}")

truth = Table.read("truth.csv")
fit_off, circle_off, within = [], [], 0
for row, light in zip(stars, circle_flux):
    for true in truth:
        if (row["x_fit"] - true["x"]) ** 2 + (row["y_fit"] - true["y"]) ** 2 < 0.25:
            fit_off.append(abs(row["flux_fit"] / true["flux"] - 1.0))
            circle_off.append(abs(light / true["flux"] - 1.0))
            within += abs(row["flux_fit"] - true["flux"]) < 2.0 * row["flux_err"]
print(f"{len(fit_off)} of {len(stars)} are drawn stars, {within} within 2 sigma")
print(f"typical error: fit {100.0 * np.median(fit_off):.1f}%, "
      f"circle {100.0 * np.median(circle_off):.1f}%")

source = sources.select_label(42)
half = 40  # the cutout reaches this many pixels each way
left, bottom = int(source.x_centroid) - half, int(source.y_centroid) - half
part = (slice(bottom, bottom + 2 * half), slice(left, left + 2 * half))
x, y, flat = source.x_centroid - left, source.y_centroid - bottom, source.ellipticity.value
angle = source.orientation.value * np.pi / 180.0
start = EllipseGeometry(x, y, 6.0, flat, source.orientation)
rings = Ellipse(data[part], geometry=start).fit_image(min_sma=3.0, max_sma=20.0, step=0.4)
for ring in rings.to_table():
    print(f"{ring['sma']:5.1f} px: brightness {ring['intensity']:6.1f} "
          f"+/- {ring['intensity_err']:3.1f}, "
          f"ellipticity {ring['ellipticity']:.2f}, angle {ring['orientation'].value:4.0f}")
rows, columns = np.indices((2 * half, 2 * half)).astype(float)
guess = Sersic2D(amplitude=50.0, r_eff=source.flux_radius(0.5).value, n=1.5, x_0=x, y_0=y,
                 ellip=flat, theta=angle)
fit = TRFLSQFitter()(guess, columns, rows, data[part], weights=1.0 / error[part])
print(f"fit: half-light radius {fit.r_eff.value:.2f} px, index {fit.n.value:.2f}, "
      f"ellipticity {fit.ellip.value:.2f}, angle {fit.theta.value * 180.0 / np.pi:.0f}")
```

The steps, names and arguments are the same. What a program moved from Photutils has to change:

| In Python | In Baryon |
| --- | --- |
| `import` from `astropy` | `import` from `astrobaryon`; `photutils` keeps its name |
| `detect_sources` may give `None`, and the program fails later | The compiler asks for the check |
| `half_light[k].value` | `half_light[k]`, a plain number in pixels |
| `Table({"x": x, "y": y})` as `init_params` | `PSFInitParams(x, y)` |
| `row["flux_fit"]` for each row of the results | The same column by name, `fitted["flux_fit"]`, then an index |
| `Table.read("truth.csv")` | `DataFrame.read_csv("truth.csv")` or `Table.read("truth.csv")`, with a type for the rows |

## 8. Run it on a large image

`baryon run` compiles quickly and leaves much of the speed behind. For real work build the program
once and run it as often as you like:

```sh
baryon build --release survey measure
./measure
```

The build takes about a minute, against 6 seconds for `baryon run` from start to finish. After that
this survey takes 0.08 s. The Python program takes 1.6 s, of which 0.9 s is its imports.

On a field of 2048 by 2048 pixels with 2,796 stars and 1,048 galaxies, the [survey
benchmark](../../bench/photutils/survey/README.md) takes the same steps in 0.95 s on four cores and
1.9 s on one, where Photutils takes 4.1 s, and compares every value the two measure. The loops
inside the library share the cores by themselves; the program needs no change.

## Where to go next

- [Choosing how to measure](astronomy-choices.md) helps with the numbers this page simply set: the
  size of the sky boxes, the way to centre a star, and when stars must be fitted together.
- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) covers the step before
  this page: from a camera's counts to electrons.
- [Photometry with Photutils-Baryon](astronomy-photometry.md) shows stars given by their place on
  the sky, and the ellipses of a galaxy.
- [Effective PSFs](../reference/photutils-epsf.md) builds the shape of a star from the image, for
  when a Gaussian is not close enough.
- [Source catalogs](../reference/photutils-catalog.md) and [PSF
  photometry](../reference/photutils-psf-photometry.md) list every measurement, option and flag.
