# Choosing how to measure

Most tasks in photometry can be done in several ways, and the numbers depend on which. This page
takes the choices one at a time: which point of an image a coordinate names, how to estimate the
sky, how to find a star's centre and its width, how to compare images of different sharpness, and
when stars must be fitted together. It ends with what makes a program fast. It follows
[Photometry with Photutils-Baryon](astronomy-photometry.md), which puts the steps together.

Each Baryon program builds and runs in CI exactly as shown, and each sits beside the Python
program that prints the same lines, run with AstroPy 8.0.3 and Photutils 3.1.1. Every image is
made by the program itself, with a small fixed ripple where a real one has noise, so that both
programs see the same pixels.

## 1. Which point does a coordinate name?

Half a pixel is a large error in photometry, and swapping x and y is a common one. This program
lights a single pixel and asks for it in every way.

File `pixels/main.byn`:

```python
"""Show which point of an image a pair of coordinates names."""

from astrobaryon.wcs import WCS
from photutils.aperture import AperturePhotometry, CircularAperture, RectangularAperture
from photutils.centroids import centroid_com


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((6, 9))
    image[2, 5] = 100.0  # row 2, column 5
    centre = centroid_com(image)
    print(f"centroid: x {centre[0]:.1f}, y {centre[1]:.1f}")

    pixel = RectangularAperture((5.0, 2.0), w=1.0, h=1.0)
    corner = RectangularAperture((5.5, 2.5), w=1.0, h=1.0)
    inside = AperturePhotometry(image, pixel).flux[0]
    quarter = AperturePhotometry(image, corner).flux[0]
    print(f"a pixel-sized box on it: {inside:.0f}, on its corner: {quarter:.0f}")

    for box in CircularAperture((5.0, 2.0), r=1.2).bbox:
        print(f"a circle's box: columns {box.ixmin} to {box.ixmax}, "
              f"rows {box.iymin} to {box.iymax}")
        light = image[box.iymin:box.iymax, box.ixmin:box.ixmax].sum()
        print(f"the light in it: {light:.0f}")

    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crpix = Array([6.0, 3.0])  # FITS counts from 1
    wcs.wcs.crval = Array([150.0, 2.0])
    wcs.wcs.cdelt = Array([-0.001, 0.001])
    ra, dec = wcs.pixel_to_world_values(5.0, 2.0)
    print(f"on the sky: {ra:.4f}, {dec:.4f}")
```

```text
$ baryon run pixels
centroid: x 5.0, y 2.0
a pixel-sized box on it: 100, on its corner: 25
a circle's box: columns 4 to 7, rows 1 to 4
the light in it: 100
on the sky: 150.0000, 2.0000
```

- **A whole number is the centre of a pixel.** The first pixel's centre is at 0, so it reaches from
  -0.5 to 0.5. A box one pixel wide at (5, 2) covers one pixel exactly; at (5.5, 2.5), the corner
  where four pixels meet, it covers a quarter of each.
- **Positions are `(x, y)`, and an image is read `image[y, x]`**, the row first. The pixel in row 2
  and column 5 has x 5 and y 2.
- **A bounding box ends one past its last pixel**, as a slice does, so its numbers go straight into
  `image[rows, columns]`.
- **FITS headers count from 1.** `crpix` 6 and 3 name the pixel that Baryon and Photutils call 5
  and 2. A position read from a FITS table made by another program, or off the screen in DS9,
  needs 1 taken away.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.wcs import WCS
from photutils.aperture import AperturePhotometry, CircularAperture, RectangularAperture
from photutils.centroids import centroid_com

image = np.zeros((6, 9))
image[2, 5] = 100.0  # row 2, column 5
x, y = centroid_com(image)
print(f"centroid: x {x:.1f}, y {y:.1f}")

pixel = RectangularAperture((5.0, 2.0), w=1.0, h=1.0)
corner = RectangularAperture((5.5, 2.5), w=1.0, h=1.0)
inside = AperturePhotometry(image, pixel).flux
quarter = AperturePhotometry(image, corner).flux
print(f"a pixel-sized box on it: {inside:.0f}, on its corner: {quarter:.0f}")

box = CircularAperture((5.0, 2.0), r=1.2).bbox
print(f"a circle's box: columns {box.ixmin} to {box.ixmax}, rows {box.iymin} to {box.iymax}")
print(f"the light in it: {image[box.iymin:box.iymax, box.ixmin:box.ixmax].sum():.0f}")

wcs = WCS(naxis=2)
wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
wcs.wcs.crpix = [6.0, 3.0]  # FITS counts from 1
wcs.wcs.crval = [150.0, 2.0]
wcs.wcs.cdelt = [-0.001, 0.001]
ra, dec = wcs.pixel_to_world_values(5.0, 2.0)
print(f"on the sky: {ra:.4f}, {dec:.4f}")
```

[Aperture photometry](../reference/photutils-aperture.md) has the masks and boxes of apertures, and
[World coordinate systems](../reference/astrobaryon-wcs.md) the way to the sky.

## 2. One number for the sky, or a map?

The sky under a star cannot be seen, so it is estimated from the pixels around it, and the light of
stars pulls every estimate up. The image here holds 100 stars on a sky of exactly 5.

File `skies/main.byn`:

```python
"""Estimate the sky of a crowded image in five ways, from the simplest to a map."""

from astrobaryon.stats import SigmaClip, sigma_clipped_stats
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_100gaussians_image
from photutils.segmentation import detect_sources
from stats import median


def main() -> Raises[None, ValueError]:
    image = make_100gaussians_image(noise=False)
    for i in range(300):
        for j in range(500):
            image[i, j] += 0.25 * f64((37 * i + 61 * j) % 23 - 11)  # standing in for noise
    print(f"median        {median(image.copy().reshape(150000).copy()):.4f}")
    mean, middle, noise = sigma_clipped_stats(image, sigma=3.0)
    print(f"clipped       {middle:.4f}, noise {noise:.4f}")

    found = detect_sources(image, middle + 2.0 * noise, 10)
    if found is None:
        print("no sources found")
        return
    stars = found.make_source_mask(size=11)
    mean, middle, noise = sigma_clipped_stats(image, mask=stars, sigma=3.0)
    print(f"stars masked  {middle:.4f}, noise {noise:.4f}")

    for i in range(300):
        for j in range(500):
            image[i, j] += 0.01 * f64(j)  # a sky that brightens by 5 across the image
    clip = SigmaClip(sigma=3.0)
    sky = Background2D(
        image, 50, sigma_clip=clip, mask=stars, filter_size=3, bkg_estimator=MedianBackground(),
        exclude_percentile=90.0,
    )
    level = sky.background
    print(f"a map         {level[150, 50]:.2f} at column 50, {level[150, 450]:.2f} at 450")
    single = sigma_clipped_stats(image, mask=stars, sigma=3.0)[1]
    print(f"one number    {single:.2f} everywhere")
```

```text
$ baryon run skies
median        5.2500
clipped       5.2500, noise 1.7632
stars masked  5.0000, noise 1.6599
a map         5.60 at column 50, 9.41 at 450
one number    7.49 everywhere
```

- **The median** of every pixel is 5% too high, because stars only ever add light.
- **Sigma clipping** drops the pixels more than 3 deviations from the median until none is left to
  drop. It is the usual next step, and here it is not enough: the faint wings of the stars stay
  below the limit.
- **Masking the stars first** gives 5.0000. `detect_sources` finds them, and
  `make_source_mask(size=11)` marks them and 5 pixels around each, where the wings are. The noise
  comes out lower too, so faint stars that were missed can be found on a second pass.
- **A map** is needed once the sky is not flat. With the sky rising by 5 across the image,
  `Background2D` is about 0.1 from the truth, 5.5 and 9.5, while one number is wrong by 2 at both
  places.
- **The box of the map is the choice that matters most.** It must be larger than the stars, or it
  takes their light for sky, and smaller than the changes in the sky, or it smooths them away.
  `exclude_percentile=90.0` measures a box if a tenth of it is left after masking; a box with
  less is filled from its neighbours.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.stats import SigmaClip, sigma_clipped_stats
from photutils.background import Background2D, MedianBackground
from photutils.datasets import make_100gaussians_image
from photutils.segmentation import detect_sources

image = make_100gaussians_image(noise=False)
i, j = np.indices(image.shape)
image += 0.25 * ((37 * i + 61 * j) % 23 - 11)  # standing in for noise
print(f"median        {np.median(image):.4f}")
mean, middle, noise = sigma_clipped_stats(image, sigma=3.0)
print(f"clipped       {middle:.4f}, noise {noise:.4f}")

stars = detect_sources(image, middle + 2.0 * noise, 10).make_source_mask(size=11)
mean, middle, noise = sigma_clipped_stats(image, mask=stars, sigma=3.0)
print(f"stars masked  {middle:.4f}, noise {noise:.4f}")

image += 0.01 * j  # a sky that brightens by 5 across the image
sky = Background2D(image, 50, mask=stars, sigma_clip=SigmaClip(sigma=3.0), filter_size=3,
                   bkg_estimator=MedianBackground(), exclude_percentile=90.0)
level = sky.background
print(f"a map         {level[150, 50]:.2f} at column 50, {level[150, 450]:.2f} at 450")
single = sigma_clipped_stats(image, mask=stars, sigma=3.0)[1]
print(f"one number    {single:.2f} everywhere")
```

[Background estimation](../reference/photutils-background.md) lists the estimators, how to [give
one of your own](../reference/photutils-background.md#an-estimator-of-your-own) and
`LocalBackground`, which measures a ring about each star.

## 3. Which centre?

Five functions find the centre of a star. The program tries them on a star at x 10.3 and
y 9.6, first alone, then with a neighbour half as bright near the edge of the cutout.

File `centres/main.byn`:

```python
"""Centre a star in five ways, alone and beside a neighbour, then many stars at once."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.centroids import centroid_1dg, centroid_2dg, centroid_com, centroid_quadratic
from photutils.centroids import centroid_sources, centroid_symmetry
from photutils.psf import CircularGaussianPRF


def cutout(neighbour: f64) -> Array[f64, 2]:
    """A star at x 10.3, y 9.6 with a neighbour of flux `neighbour` near the cutout's edge."""
    star = CircularGaussianPRF(flux=1000.0, x_0=10.3, y_0=9.6, fwhm=3.0)
    other = CircularGaussianPRF(flux=neighbour, x_0=18.0, y_0=16.0, fwhm=3.0)
    image: Array[f64, 2] = Array.zeros((21, 21))
    for i in range(21):
        for j in range(21):
            image[i, j] = star(f64(j), f64(i)) + other(f64(j), f64(i))
            image[i, j] += 0.1 * f64((7 * i + 3 * j) % 5 - 2)  # standing in for noise
    return image


def shown(centre: Array[f64, 1]) -> str:
    """A centre to three decimals."""
    return f"({centre[0]:.3f}, {centre[1]:.3f})"


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    alone = cutout(0.0)
    pair = cutout(500.0)
    print(f"centre of light  {shown(centroid_com(alone))}  {shown(centroid_com(pair))}")
    print(f"quadratic        {shown(centroid_quadratic(alone))}  {shown(centroid_quadratic(pair))}")
    print(f"symmetry         {shown(centroid_symmetry(alone))}  {shown(centroid_symmetry(pair))}")
    print(f"two 1-D fits     {shown(centroid_1dg(alone))}  {shown(centroid_1dg(pair))}")
    print(f"one 2-D fit      {shown(centroid_2dg(alone))}  {shown(centroid_2dg(pair))}")

    x, y = centroid_sources(
        pair, Array([10.0, 18.0]), Array([10.0, 16.0]), box_size=7,
        centroid_func=centroid_2dg,
    )
    print(f"both, in boxes of 7: ({x[0]:.3f}, {y[0]:.3f}) and ({x[1]:.3f}, {y[1]:.3f})")
```

```text
$ baryon run centres
centre of light  (10.300, 9.600)  (12.798, 11.697)
quadratic        (10.237, 9.681)  (10.237, 9.681)
symmetry         (10.301, 9.599)  (10.301, 9.599)
two 1-D fits     (10.300, 9.600)  (10.301, 9.609)
one 2-D fit      (10.300, 9.600)  (10.300, 9.600)
both, in boxes of 7: (10.300, 9.600) and (18.001, 15.999)
```

- **`centroid_com`, the centre of light**, is exact for a star alone with the sky taken away, and
  needs no model. A neighbour, or sky left in the image, pulls it far off: here by 3 pixels.
- **`centroid_quadratic`** fits a curved surface to the 5 by 5 pixels about the brightest one. It
  is fast and never sees the neighbour, and it is the least exact of the five here, 0.1 pixels
  off for the star alone.
- **`centroid_symmetry`** finds the point about which the star's core looks the same turned by half
  a turn. It asks nothing of the star's shape except symmetry.
- **`centroid_1dg` and `centroid_2dg`** fit Gaussians, to the sums of the rows and columns or to the
  image itself, and can weigh the pixels by their errors. They are the most exact when the star
  looks like a Gaussian, and cost the most.
- **`centroid_sources`** centres a list of stars, each in a box of its own about a first guess. A
  small box is what keeps the neighbour out.

The Python program that prints the same lines:

```python
import numpy as np
from photutils.centroids import centroid_1dg, centroid_2dg, centroid_com, centroid_quadratic
from photutils.centroids import centroid_sources, centroid_symmetry
from photutils.psf import CircularGaussianPRF

i, j = np.indices((21, 21))
star = CircularGaussianPRF(flux=1000.0, x_0=10.3, y_0=9.6, fwhm=3.0)(j, i)
other = CircularGaussianPRF(flux=500.0, x_0=18.0, y_0=16.0, fwhm=3.0)(j, i)
alone = star + 0.1 * ((7 * i + 3 * j) % 5 - 2)  # standing in for noise
pair = alone + other
for name, centroid in (("centre of light", centroid_com), ("quadratic", centroid_quadratic),
                       ("symmetry", centroid_symmetry), ("two 1-D fits", centroid_1dg),
                       ("one 2-D fit", centroid_2dg)):
    (x, y), (x2, y2) = centroid(alone), centroid(pair)
    print(f"{name:15}  ({x:.3f}, {y:.3f})  ({x2:.3f}, {y2:.3f})")

x, y = centroid_sources(pair, [10.0, 18.0], [10.0, 16.0], box_size=7,
                        centroid_func=centroid_2dg)
print(f"both, in boxes of 7: ({x[0]:.3f}, {y[0]:.3f}) and ({x[1]:.3f}, {y[1]:.3f})")
```

[Centroids](../reference/photutils-centroids.md) lists them with their masks and errors.
[`find_peaks`](../reference/photutils-detection.md#a-centroid-beside-each-peak) can centre the stars
that it finds.

## 4. How wide, and how much of the light?

A radial profile gives the mean brightness in rings about a centre, and a curve of growth the
light inside each size. Here a star's profile carries its errors and is fitted for its width, and a
galaxy is measured in ellipses of its own shape.

File `widths/main.byn`:

```python
"""Fit the width of a star with its errors, and follow a tilted galaxy's light outward."""

from astrobaryon import units as u
from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.modeling.models import Gaussian2D, Sersic2D
from photutils.profiles import EllipticalCurveOfGrowth, RadialProfile


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    model = Gaussian2D(amplitude=80.0, x_mean=25.2, y_mean=24.7, x_stddev=2.5, y_stddev=2.5)
    shape = Sersic2D(
        amplitude=8.0, r_eff=9.0, n=1.0, x_0=50.0, y_0=50.0, ellip=0.4, theta=0.5,
    )
    star: Array[f64, 2] = Array.zeros((51, 51))
    for i in range(51):
        for j in range(51):
            star[i, j] = model(f64(j), f64(i)) + 0.5 * f64((7 * i + 3 * j) % 5 - 2)
    galaxy: Array[f64, 2] = Array.zeros((101, 101))
    for i in range(101):
        for j in range(101):
            galaxy[i, j] = shape(f64(j), f64(i))

    edges = Array([f64(k) for k in range(16)])
    errors = Array.fill((51, 51), 0.7)
    rings = RadialProfile(star, (25.2, 24.7), edges, error=errors)
    light = rings.profile
    spread = rings.profile_error
    for k in [0, 3, 6]:
        print(f"{rings.radius[k]:.1f} px: {light[k]:5.2f} +/- {spread[k]:.2f}")
    width = rings.gaussian_fwhm
    if width is not None:
        print(f"FWHM {width:.3f} px")

    sizes = Array([f64(k) for k in range(2, 50, 2)])
    growth = EllipticalCurveOfGrowth(galaxy, (50.0, 50.0), sizes, 0.6, theta=0.5 * u.rad)
    growth.normalize()
    half = growth.calc_radius_at_ee(0.5)
    print(f"half the light is within an ellipse of semimajor axis {half:.2f} px")
```

```text
$ baryon run widths
0.5 px: 75.63 +/- 0.32
3.5 px: 29.79 +/- 0.15
6.5 px:  2.90 +/- 0.11
FWHM 5.975 px
half the light is within an ellipse of semimajor axis 9.00 px
```

- **`error=` is an image**, the uncertainty of each pixel. `profile_error` is what it makes of each
  ring: outer rings hold more pixels, so their means are better known.
- **`gaussian_fwhm`** is the full width at half maximum of a Gaussian fitted to the profile. The
  star was drawn 5.89 pixels wide. The fit gives 5.98: square pixels and rings one pixel wide blur
  the star a little. It is `None` when no fit can be made, so the program
  checks.
- **An ellipse holds a tilted galaxy better than a circle.** The third number is the ratio of the
  axes, 0.6, and `theta` the tilt, with a unit or in radians. The galaxy was drawn with half of its
  light within 9 pixels.
- **`normalize()` takes the largest value for all the light**, so the largest size must reach the
  sky, and the sky must be taken away first.

The Python program that prints the same lines:

```python
import astropy.units as u
import numpy as np
from astropy.modeling.models import Gaussian2D, Sersic2D
from photutils.profiles import EllipticalCurveOfGrowth, RadialProfile

i, j = np.indices((51, 51))
star = Gaussian2D(80.0, x_mean=25.2, y_mean=24.7, x_stddev=2.5, y_stddev=2.5)(j, i)
star += 0.5 * ((7 * i + 3 * j) % 5 - 2)
i, j = np.indices((101, 101))
galaxy = Sersic2D(8.0, r_eff=9.0, n=1.0, x_0=50.0, y_0=50.0, ellip=0.4, theta=0.5)(j, i)

rings = RadialProfile(star, (25.2, 24.7), np.arange(16), error=np.full(star.shape, 0.7))
for k in (0, 3, 6):
    print(f"{rings.radius[k]:.1f} px: {rings.profile[k]:5.2f} +/- {rings.profile_error[k]:.2f}")
print(f"FWHM {rings.gaussian_fwhm:.3f} px")

growth = EllipticalCurveOfGrowth(galaxy, (50.0, 50.0), np.arange(2, 50, 2), axis_ratio=0.6,
                                 theta=0.5 * u.rad)
growth.normalize()
half = growth.calc_radius_at_ee(0.5)
print(f"half the light is within an ellipse of semimajor axis {half:.2f} px")
```

[Profiles](../reference/photutils-profiles.md) has the squares and the plots, and [section 3 of the
page before](astronomy-photometry.md#3-follow-a-stars-light-outward) follows a star whose wings are
not a Gaussian's.

## 5. Can these two images be compared?

The colour of a star is its light in one band over its light in another. When the air
was steadier in one of them, a circle of the same size holds a different share of the star in each,
and the colour comes out wrong. The cure is to blur the sharper image until both are alike.

File `colours/main.byn`:

```python
"""Compare a star's light in two bands of different sharpness, before and after matching."""

from math import log10

from astrobaryon.convolution import KernelSizeError, convolve
from photutils.aperture import AperturePhotometry, CircularAperture
from photutils.psf import CircularGaussianPRF
from photutils.psf_matching import make_kernel


def drawn(flux: f64, fwhm: f64, side: int) -> Array[f64, 2]:
    """A star at the centre of an image of `side` rows and columns."""
    middle = f64(side - 1) / 2.0
    star = CircularGaussianPRF(flux=flux, x_0=middle, y_0=middle, fwhm=fwhm)
    image: Array[f64, 2] = Array.zeros((side, side))
    for i in range(side):
        for j in range(side):
            image[i, j] = star(f64(j), f64(i))
    return image


def colour(blue: Array[f64, 2], red: Array[f64, 2]) -> Raises[f64, ValueError]:
    """Blue minus red, in magnitudes, through a circle of 3 pixels."""
    circle = CircularAperture((30.0, 30.0), r=3.0)
    in_blue = AperturePhotometry(blue, circle).flux[0]
    in_red = AperturePhotometry(red, circle).flux[0]
    return -2.5 * log10(in_blue / in_red)


def main() -> Raises[None, IndexError | KernelSizeError | ValueError]:
    blue = drawn(3600.0, 2.4, 61)
    red = drawn(3000.0, 4.0, 61)
    print(f"as taken: colour {colour(blue, red):+.4f}")
    kernel = make_kernel(drawn(1.0, 2.4, 25), drawn(1.0, 4.0, 25))
    matched = convolve(blue, kernel)
    print(f"matched:  colour {colour(matched, red):+.4f}")
```

```text
$ baryon run colours
as taken: colour -0.4571
matched:  colour -0.1980
```

The star's true colour is -2.5 log10(3600 / 3000), or -0.198. As taken it comes out at -0.457, a
quarter of a magnitude off, with nothing in either image to show for it.

- **`make_kernel(sharp, broad)`** finds the kernel that turns the first point spread function (PSF)
  into the second. Convolve the sharper image with it, never the other way round: sharpening
  divides by almost nothing and gives noise.
- **The PSFs need odd sides and the same pixel scale.** `resize_psf` brings one to the scale of the
  other.
- **PSFs measured from real stars are noisy**, and the noise is magnified at fine detail. Then use
  `make_wiener_kernel`, or give a window that fades the fine detail out, such as
  `window=CosineBellWindow(0.8)`. A window also blurs a little more than asked, so compare the
  matched PSF with the target before trusting a colour.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.convolution import convolve
from photutils.aperture import AperturePhotometry, CircularAperture
from photutils.psf import CircularGaussianPRF
from photutils.psf_matching import make_kernel


def drawn(flux, fwhm, side):
    """A star at the centre of an image of `side` rows and columns."""
    i, j = np.indices((side, side))
    middle = (side - 1) / 2
    return CircularGaussianPRF(flux=flux, x_0=middle, y_0=middle, fwhm=fwhm)(j, i)


def colour(blue, red):
    """Blue minus red, in magnitudes, through a circle of 3 pixels."""
    circle = CircularAperture((30.0, 30.0), r=3.0)
    in_blue, in_red = (AperturePhotometry(image, circle).flux for image in (blue, red))
    return -2.5 * np.log10(in_blue / in_red)


blue, red = drawn(3600.0, 2.4, 61), drawn(3000.0, 4.0, 61)
print(f"as taken: colour {colour(blue, red):+.4f}")
kernel = make_kernel(drawn(1.0, 2.4, 25), drawn(1.0, 4.0, 25))
print(f"matched:  colour {colour(convolve(blue, kernel), red):+.4f}")
```

[PSF matching](../reference/photutils-psf-matching.md) lists the windows and the penalties, and
[Effective PSFs](../reference/photutils-epsf.md) measures a PSF from the stars of an image.

## 6. Which stars must be fitted together?

Fitting the shape of a star to one star of a close pair gives it some of its neighbour's light.
`SourceGrouper` says which stars overlap, so that each group is fitted at once.

File `groups/main.byn`:

```python
"""Group stars whose light overlaps, and see what fitting them together changes."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.psf import CircularGaussianPRF, PSFInitParams, PSFPhotometry, SourceGrouper


def main() -> Raises[None, NonFiniteValueError | RuntimeError | ValueError]:
    x = Array([12.0, 15.1, 18.0, 38.0, 41.0, 30.0])
    y = Array([12.0, 13.2, 12.1, 30.0, 30.5, 8.0])
    flux = Array([900.0, 400.0, 700.0, 600.0, 600.0, 500.0])
    image: Array[f64, 2] = Array.zeros((45, 50))
    for k in range(6):
        star = CircularGaussianPRF(flux=flux[k], x_0=x[k], y_0=y[k], fwhm=3.2)
        for i in range(45):
            for j in range(50):
                image[i, j] += star(f64(j), f64(i))

    grouper = SourceGrouper(min_separation=5.0)
    print(f"groups: {grouper(x, y)}")
    model = CircularGaussianPRF(fwhm=3.2)
    start = PSFInitParams(x + 0.2, y - 0.2, flux=flux)
    alone = PSFPhotometry(model, (7, 7), aperture_radius=4.0)
    alone(image, init_params=start)
    together = PSFPhotometry(model, (7, 7), aperture_radius=4.0, grouper=grouper)
    together(image, init_params=start)
    one = alone.results
    many = together.results
    if one is None or many is None:
        return
    print("true   alone  together")
    for k in range(6):
        print(f"{flux[k]:.0f}  {one.flux_fit[k]:6.1f}  {many.flux_fit[k]:6.1f}")
```

```text
$ baryon run groups
groups: [1 1 1 2 2 3]
true   alone  together
900  1017.5   900.0
400   945.7   400.0
700   853.4   700.0
600   864.3   600.0
600   864.3   600.0
500   500.0   500.0
```

- **`SourceGrouper(min_separation=5.0)`** puts two stars in one group when they are within 5 pixels,
  and joins groups that share a star: the first and third stars are 6 pixels apart, but both are
  near the second. One and a half to two times the FWHM is a good first separation.
- **Alone, every crowded star is too bright**, the faint one in the middle by more than a factor of
  two. Together, all six come back.
- **A larger separation costs time**: a group of `n` stars is one fit of `3 n` numbers. In a dense
  field a large one joins everything into a single group. The separation should be the smallest
  beyond which stars stop changing each other's fits.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.table import QTable
from photutils.psf import CircularGaussianPRF, PSFPhotometry, SourceGrouper

x = np.array([12.0, 15.1, 18.0, 38.0, 41.0, 30.0])
y = np.array([12.0, 13.2, 12.1, 30.0, 30.5, 8.0])
flux = np.array([900.0, 400.0, 700.0, 600.0, 600.0, 500.0])
i, j = np.indices((45, 50))
image = sum(CircularGaussianPRF(flux=f, x_0=a, y_0=b, fwhm=3.2)(j, i)
            for a, b, f in zip(x, y, flux))

grouper = SourceGrouper(min_separation=5.0)
print(f"groups: {grouper(x, y)}")
model = CircularGaussianPRF(fwhm=3.2)
start = QTable({"x": x + 0.2, "y": y - 0.2, "flux": flux})
alone = PSFPhotometry(model, (7, 7), aperture_radius=4.0)(image, init_params=start)
together = PSFPhotometry(model, (7, 7), aperture_radius=4.0,
                         grouper=grouper)(image, init_params=start)
print("true   alone  together")
for k in range(6):
    print(f"{flux[k]:.0f}  {alone['flux_fit'][k]:6.1f}  {together['flux_fit'][k]:6.1f}")
```

[PSF photometry](../reference/photutils-psf-photometry.md) has the fitters, the finders and
`IterativePSFPhotometry`, which looks for fainter stars once the bright ones are taken away.

## 7. What makes it fast?

- **Build with `--release`.** `baryon run --release field` and `baryon build --release field` let
  the compiler optimize. Every time on these pages is for a release build.
- **Give a list of sources in one call.** One call that measures 100,000 circles shares them among
  the cores. A loop of 100,000 calls does not.
- **There is no `n_threads`.** `Background2D`, `LocalBackground`, the star finders,
  `detect_sources`, `deblend_sources`, `SourceCatalog`, `AperturePhotometry`, `ApertureStats` and
  PSF photometry use every core, and the answers have the same bits on any number of them. To hold a
  program to one core on Linux, run it as `taskset -c 0 ./field`.
- **Nothing needs installing or converting.** Photutils is faster with Bottleneck, and only for
  arrays in the processor's own byte order, which FITS files are not. Baryon converts a FITS image
  as it reads it.
- **Cut out what you need.** `ApertureStats` and `SourceCatalog` look only at the pixels near each
  source, but `Background2D`, `convolve` and the star finders read the whole image, so on a large
  frame with few stars, work on slices of it.

On an image of 4096 by 4096 pixels with 4 cores, seconds:

| Step | Photutils | Baryon |
| --- | --- | --- |
| Background and noise at every pixel | 2.16 | 0.91 |
| Find the stars, `DAOStarFinder` | 2.33 | 0.63 |
| 100,000 circles | 0.40 | 0.12 |
| Fit 1,000 stars, in groups | 1.95 | 0.16 |

[The benchmark](../../bench/photutils/README.md) says how these were timed, and runs them on your
own machine.

## Where to go next

- [Calibrated frames, crowded stars and spectra](astronomy-calibration.md) carries an error with
  every pixel from the camera to the answer.
- [Photutils coverage](../reference/photutils-coverage.md) lists every name in Photutils and where
  it is in Baryon.
