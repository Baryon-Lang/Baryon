# Calibrated frames, crowded stars and spectra

This page takes a raw camera frame to a measured light with an error for every pixel, measures
stars whose images overlap in it, fits the emission lines of a galaxy with a model of your own and
draws a chart of a field with its place on the sky along the edges. It carries on from [Photometry
with Photutils-Baryon](astronomy-photometry.md). Each Baryon program builds and runs in CI exactly
as shown, and each sits beside the Python program that prints the same lines, run with AstroPy
8.0.3 and Photutils 3.2.0.

The programs make their own data, so there is nothing to download, and a small fixed ripple stands
in for noise so that both languages see the same numbers.

## 1. Calibrate a camera frame

A camera adds a fixed offset, the *bias*, to every pixel, and its corners see less light than its
middle, which a picture of an evenly lit screen, the *flat field*, records. The program takes the
bias away, divides by the flat, turns counts into electrons with the camera's *gain* and divides by
the exposure time. `CCDData` carries the unit, the error of every pixel and the dead pixels through
each step.

File `calibrate/main.byn`:

```python
"""Turn a raw camera frame into light per second, with its uncertainty."""

from astrobaryon.nddata import CCDData, StdDevUncertainty, Uncertainty
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF

GAIN: Final = 1.6  # electrons for each count
READ_NOISE: Final = 5.0  # electrons
EXPOSURE: Final = 60.0  # seconds


def errors_of(spread: Uncertainty | None) -> Raises[Array[f64, 2], ValueError]:
    """The numbers an uncertainty holds."""
    if spread is None:
        raise ValueError("the image has no uncertainty")
    return spread.array.copy()


def main() -> Raises[None, OSError | ValueError]:
    # The sky: three stars that touch and one alone, in electrons.
    stars = {
        "x_0": Array([20.3, 24.6, 22.1, 61.8]),
        "y_0": Array([24.2, 25.9, 29.4, 30.5]),
        "flux": Array([60000.0, 24000.0, 9000.0, 36000.0]),
    }
    light = make_model_image((56, 80), CircularGaussianPRF(fwhm=3.2), stars, model_shape=(31, 31))
    # The camera: a bias of 300 counts, and corners that see less light than the middle.
    raw: Array[f64, 2] = Array.zeros((56, 80))
    response: Array[f64, 2] = Array.zeros((56, 80))
    for i in range(56):
        for j in range(80):
            dx = f64(j) - 39.5
            dy = f64(i) - 27.5
            response[i, j] = 1.0 - 0.0002 * (dx * dx + dy * dy)
            ripple = 8.0 * f64((7 * i + 3 * j) % 5 - 2)  # stands in for noise
            raw[i, j] = 300.0 + ((light[i, j] + 900.0) * response[i, j] + ripple) / GAIN
    dead = raw < 0.0
    dead[40, 33] = True  # a pixel known to be dead

    error = ((raw - 300.0) * GAIN + READ_NOISE ** 2) ** 0.5 / GAIN
    frame = CCDData(raw, StdDevUncertainty(error), dead, unit="adu")
    bias = CCDData(Array.ones((56, 80)) * 300.0, unit="adu")
    flat = CCDData(response, StdDevUncertainty(response * 0.004), unit="")
    gain = CCDData(Array([[GAIN]]), unit="electron/adu")
    seconds = CCDData(Array([[EXPOSURE]]), unit="s")
    science = frame.subtract(bias).divide(flat).multiply(gain).divide(seconds)

    print("unit:", science.unit)
    spread = errors_of(science.uncertainty)
    for name, y, x in [("sky, middle", 27, 40), ("sky, corner", 2, 2), ("bright star", 24, 20)]:
        counts = frame.data[y, x]
        rate = science.data[y, x]
        print(f"{name}: {counts:7.1f} adu, then {rate:6.2f} +/- {spread[y, x]:.2f}")
    science.write("science.fits", overwrite=True)
```

```text
$ baryon run calibrate
unit: electron / s
sky, middle:   872.4 adu, then  15.27 +/- 0.51
sky, corner:   621.1 adu, then  14.55 +/- 0.66
bright star:  3579.1 adu, then  94.89 +/- 1.37
```

The corner of the raw frame is 251 counts darker than the middle, and after the flat both hold the
same sky to within the ripple. The corner's error is larger, as it should be: less light reached it.

- **`frame.subtract(bias).divide(flat)`** makes a new image at each step, with the errors of both
  images carried to first order. `bias` has no uncertainty here, so it counts as exact.
- **The gain and the exposure time are images of one pixel**, repeated over the frame as NumPy
  repeats them, because a plain number has no unit. The unit works itself out: `electron / s`.
- **`errors_of`** reads the error of each pixel. An image may have none, so the field is
  `Uncertainty | None`, and the function checks before it reads. It borrows the field, which leaves
  `science` whole for the lines after.
- **`GAIN: Final = 1.6`** is a constant: a name for a value that never changes.
- **`science.write`** writes the image, the dead pixels and the errors as three parts of one FITS
  file, which `CCDData.read` puts together again, in AstroPy too.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.nddata import CCDData, StdDevUncertainty
from astropy.table import Table
from photutils.datasets import make_model_image
from photutils.psf import CircularGaussianPRF

GAIN, READ_NOISE, EXPOSURE = 1.6, 5.0, 60.0  # electrons for each count, electrons, seconds

stars = Table({
    "x_0": [20.3, 24.6, 22.1, 61.8], "y_0": [24.2, 25.9, 29.4, 30.5],
    "flux": [60000.0, 24000.0, 9000.0, 36000.0],
})
light = make_model_image((56, 80), CircularGaussianPRF(fwhm=3.2), stars, model_shape=(31, 31))
i, j = np.indices(light.shape)
response = 1.0 - 0.0002 * ((j - 39.5) ** 2 + (i - 27.5) ** 2)
ripple = 8.0 * ((7 * i + 3 * j) % 5 - 2)  # stands in for noise
raw = 300.0 + ((light + 900.0) * response + ripple) / GAIN
dead = np.zeros(raw.shape, dtype=bool)
dead[40, 33] = True  # a pixel known to be dead

error = np.sqrt((raw - 300.0) * GAIN + READ_NOISE ** 2) / GAIN
frame = CCDData(raw, StdDevUncertainty(error), dead, unit="adu")
bias = CCDData(np.full(raw.shape, 300.0), unit="adu")
flat = CCDData(response, StdDevUncertainty(response * 0.004), unit="")
gain = CCDData([[GAIN]], unit="electron/adu")
seconds = CCDData([[EXPOSURE]], unit="s")
science = frame.subtract(bias).divide(flat).multiply(gain).divide(seconds)

print("unit:", science.unit)
for name, y, x in [("sky, middle", 27, 40), ("sky, corner", 2, 2), ("bright star", 24, 20)]:
    print(f"{name}: {frame.data[y, x]:7.1f} adu, then {science.data[y, x]:6.2f} "
          f"+/- {science.uncertainty.array[y, x]:.2f}")
science.write("science.fits", overwrite=True)
```

[Cutouts and image containers](../reference/astrobaryon-nddata.md) has the formulas for the errors
and says what happens to the mask and the header.

## 2. Measure stars that overlap

Three of the four stars in that image touch, so an aperture round one takes in light of the others.
Fitting the shape of a star to the pixels, *PSF photometry*, shares the light out. This program
reads the file the last one wrote.

File `crowded/main.byn`:

```python
"""Measure stars whose images overlap, with errors, by fitting them together."""

from astrobaryon.modeling.fitting import NonFiniteValueError
from astrobaryon.nddata import CCDData, Uncertainty
from math import log, log10
from photutils.background import MedianBackground
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, SourceGrouper


def errors_of(spread: Uncertainty | None) -> Raises[Array[f64, 2], ValueError]:
    """The numbers an uncertainty holds."""
    if spread is None:
        raise ValueError("the image has no uncertainty")
    return spread.array.copy()


def main() -> Raises[None, KeyError | NonFiniteValueError | OSError | RuntimeError | ValueError]:
    science = CCDData.read("science.fits")
    image = science.data - MedianBackground()(science.data)
    model = CircularGaussianPRF(fwhm=3.2)
    photometry = IterativePSFPhotometry(
        model, (5, 5), DAOStarFinder(4.0, 3.2), grouper=SourceGrouper(10.0), mode="all",
        aperture_radius=4.0,
    )
    stars = photometry(image, error=errors_of(science.uncertainty), mask=science.mask)
    if stars is None:
        print("no stars found")
        return
    for star in stars.itertuples():
        magnitude = 25.0 - 2.5 * log10(star.flux_fit)
        error = 2.5 / log(10.0) * star.flux_err / star.flux_fit
        print(f"({star.x_fit:5.2f}, {star.y_fit:5.2f})  {star.flux_fit:7.1f} e/s  "
              f"mag {magnitude:.3f} +/- {error:.3f}  pass {star.iter_detected}")
    left = photometry.make_residual_image(image)
    print(f"brightest pixel: {image.max():.1f} before, {left.max():.1f} after")
```

```text
$ baryon run crowded
(20.30, 24.20)   1000.2 e/s  mag 17.500 +/- 0.006  pass 1
(61.80, 30.50)    599.9 e/s  mag 18.055 +/- 0.009  pass 1
(24.60, 25.90)    399.8 e/s  mag 18.495 +/- 0.012  pass 2
(22.10, 29.40)    150.1 e/s  mag 19.559 +/- 0.025  pass 3
brightest pixel: 79.9 before, 0.5 after
```

The stars were made with 60,000, 36,000, 24,000 and 9,000 electrons in 60 seconds: 1000, 600, 400
and 150 a second. All four come back within a tenth of a percent, the faint one beside two
brighter ones included.

- **`IterativePSFPhotometry`** finds stars, fits them, takes them out of the image and looks again.
  The first pass sees only two; the second and third find the faint ones in what is left, which the
  last column shows. `mode="all"` fits every star found so far again on each pass.
- **`SourceGrouper(10.0)`** fits stars within 10 pixels of each other together.
- **`error=`** gives each pixel its weight and each star its error. The magnitudes' errors follow
  from the calibration, without another line of code.
- **`stars` may be `None`**, when nothing stands out; the program says so instead of failing.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.nddata import CCDData
from photutils.background import MedianBackground
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, SourceGrouper

science = CCDData.read("science.fits")
image = science.data - MedianBackground()(science.data)
model = CircularGaussianPRF(fwhm=3.2)
photometry = IterativePSFPhotometry(
    model, (5, 5), DAOStarFinder(4.0, 3.2), grouper=SourceGrouper(10.0), mode="all",
    aperture_radius=4.0,
)
stars = photometry(image, error=science.uncertainty.array, mask=science.mask)
for star in stars:
    magnitude = 25 - 2.5 * np.log10(star["flux_fit"])
    error = 2.5 / np.log(10) * star["flux_err"] / star["flux_fit"]
    print(f"({star['x_fit']:5.2f}, {star['y_fit']:5.2f})  {star['flux_fit']:7.1f} e/s  "
          f"mag {magnitude:.3f} +/- {error:.3f}  pass {star['iter_detected']}")
left = photometry.make_residual_image(image)
print(f"brightest pixel: {image.max():.1f} before, {left.max():.1f} after")
```

[PSF photometry](../reference/photutils-psf-photometry.md) lists every setting and column.

## 3. Fit emission lines with a model of your own

A galaxy's spectrum here is a smooth continuum with three lines of gas on it. Dust dims the
continuum, more so in the blue, and no model in the library is a power law behind dust, so the
program writes one and joins it to the library's Gaussians with `+`. Two of the lines are a pair
from the same oxygen atoms: physics fixes their brightness ratio and their spacing, so the fit
moves one and *ties* the other to it.

File `spectrum/main.byn`:

```python
"""Fit a galaxy's emission lines on a continuum dimmed by dust."""

from astrobaryon.modeling.fitting import LevMarLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import CompoundModel1D, Fittable1DModel, Gaussian1D, Parameter
from math import pi


class DustyPowerLaw(Struct, Fittable1DModel):
    """A power law through `flux` at 5000 angstrom, behind dust that takes `dust` magnitudes
    away at 5000 angstrom and more of bluer light."""

    flux: f64
    slope: f64
    dust: f64

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter("flux", self.flux), Parameter("slope", self.slope),
            Parameter("dust", self.dust, fixed=True),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> DustyPowerLaw:
        return DustyPowerLaw(values[0], values[1], values[2])

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        out: Array[f64, 1] = Array.zeros(len(x))
        for k in range(len(x)):
            ratio = x[k] / 5000.0
            out[k] = values[0] * ratio ** values[1] * 10.0 ** (-0.4 * values[2] / ratio)
        return out

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        return None  # the fitter estimates them


def oxygen(model: InOut[CompoundModel1D[DustyPowerLaw]]):
    """Ties the weaker [O III] line to the stronger: 2.98 times fainter, at the ratio of their
    wavelengths, and as wide in velocity."""
    ratio = 4958.911 / 5006.843
    model.set_value("amplitude_2", model.value("amplitude_3") / 2.98)
    model.set_value("mean_2", model.value("mean_3") * ratio)
    model.set_value("stddev_2", model.value("stddev_3") * ratio)


def main() -> Raises[None, KeyError | NonFiniteValueError | ValueError]:
    # The spectrum: H beta and the [O III] pair, all moved redward by z = 0.0043.
    wave = Array.linspace(4800.0, 5100.0, 301)
    stretch = 1.0043
    truth = CompoundModel1D(DustyPowerLaw(12.0, -1.2, 0.6)) + Gaussian1D(
        6.0, 4861.333 * stretch, 2.1
    ) + Gaussian1D(15.0 / 2.98, 4958.911 * stretch, 1.8) + Gaussian1D(
        15.0, 5006.843 * stretch, 1.8
    )
    flux = truth(wave)
    for k in range(len(flux)):
        flux[k] += 0.05 * f64((7 * k) % 11 - 5)  # stands in for noise

    guess = CompoundModel1D(DustyPowerLaw(10.0, 0.0, 0.6)) + Gaussian1D(4.0, 4880.0, 3.0)
    guess = guess + Gaussian1D(3.0, 4980.0, 3.0) + Gaussian1D(10.0, 5030.0, 3.0)
    for name in ["amplitude_2", "mean_2", "stddev_2"]:
        parameter = guess.parameter(name)
        parameter.tied = True
        guess.set_parameter(name, parameter)
    fitted = LevMarLSQFitter()(guess, wave, flux, tied=oxygen)

    print(f"continuum: {fitted.value('flux_0'):.3f}, slope {fitted.value('slope_0'):.2f}")
    names = ["H beta", "[O III] 4959", "[O III] 5007"]
    rest = [4861.333, 4958.911, 5006.843]
    for k in range(3):
        mean = fitted.value(f"mean_{k + 1}")
        width = fitted.value(f"stddev_{k + 1}")
        light = fitted.value(f"amplitude_{k + 1}") * width * (2.0 * pi) ** 0.5
        speed = 299792.458 * width / mean
        print(f"{names[k]:12}  z {mean / rest[k] - 1.0:.5f}  flux {light:5.2f}  "
              f"width {speed:5.1f} km/s")
```

```text
$ baryon run spectrum
continuum: 12.002, slope -1.19
H beta        z 0.00430  flux 31.68  width 128.2 km/s
[O III] 4959  z 0.00430  flux 22.48  width 107.3 km/s
[O III] 5007  z 0.00430  flux 67.63  width 107.3 km/s
```

The fit finds the redshift the lines were made with, 0.0043, and the flat ripple moves the
continuum by less than 0.02%.

- **`DustyPowerLaw(Struct, Fittable1DModel)`** is a struct with the four methods a fitter asks for.
  `fit_parameters` names the parameters, and `fixed=True` holds the dust, which this short stretch
  of spectrum cannot tell from the slope.
- **`CompoundModel1D(DustyPowerLaw(...)) + Gaussian1D(...)`** joins your model to the library's. Its
  parameters are named as in AstroPy, with the number of the model they belong to: `mean_3` is the
  centre of the third Gaussian.
- **`oxygen`** sets the tied parameters from the free ones. The fitter calls it after every step.
  In AstroPy each tied parameter holds its own small function; here one function sets them all, and
  each is flagged with `tied = True`.
- **The width in kilometres per second** is the line's width over its centre, times the speed of
  light. The two oxygen lines share it, since the same gas makes both.

The Python program that prints the same lines:

```python
import numpy as np
from astropy.modeling import custom_model
from astropy.modeling.fitting import LevMarLSQFitter
from astropy.modeling.models import Gaussian1D


@custom_model
def DustyPowerLaw(x, flux=10.0, slope=0.0, dust=0.6):
    """A power law through `flux` at 5000 angstrom, behind dust that takes `dust` magnitudes
    away at 5000 angstrom and more of bluer light."""
    ratio = x / 5000.0
    return flux * ratio ** slope * 10.0 ** (-0.4 * dust / ratio)


# The spectrum: H beta and the [O III] pair, all moved redward by z = 0.0043.
wave = np.linspace(4800.0, 5100.0, 301)
stretch = 1.0043
truth = (DustyPowerLaw(12.0, -1.2, 0.6) + Gaussian1D(6.0, 4861.333 * stretch, 2.1)
         + Gaussian1D(15.0 / 2.98, 4958.911 * stretch, 1.8)
         + Gaussian1D(15.0, 5006.843 * stretch, 1.8))
flux = truth(wave) + 0.05 * ((7 * np.arange(301)) % 11 - 5)  # stands in for noise

guess = (DustyPowerLaw(10.0, 0.0, 0.6, fixed={"dust": True}) + Gaussian1D(4.0, 4880.0, 3.0)
         + Gaussian1D(3.0, 4980.0, 3.0) + Gaussian1D(10.0, 5030.0, 3.0))
ratio = 4958.911 / 5006.843
guess.amplitude_2.tied = lambda m: m.amplitude_3 / 2.98
guess.mean_2.tied = lambda m: m.mean_3 * ratio
guess.stddev_2.tied = lambda m: m.stddev_3 * ratio
fitted = LevMarLSQFitter()(guess, wave, flux)

print(f"continuum: {fitted.flux_0.value:.3f}, slope {fitted.slope_0.value:.2f}")
lines = [("H beta", 4861.333), ("[O III] 4959", 4958.911), ("[O III] 5007", 5006.843)]
for k, (name, rest) in enumerate(lines, start=1):
    line = fitted[k]
    light = line.amplitude * line.stddev * np.sqrt(2.0 * np.pi)
    speed = 299792.458 * line.stddev / line.mean
    print(f"{name:12}  z {line.mean / rest - 1.0:.5f}  flux {light:5.2f}  "
          f"width {speed:5.1f} km/s")
```

[Models](../reference/astrobaryon-modeling.md#compound-models) lists what a compound can do, and
[Fitting](../reference/astrobaryon-fitting.md#tied-parameters) the rules for tied parameters.

## 4. Draw a finding chart

An observer at the telescope needs a picture with right ascension and declination along its edges
and the target marked. The image's *world coordinate system*, its `WCS`, says which position each
pixel looks at, and `WCSAxes` draws a plot from it.

File `finder/main.byn`:

```python
"""Draw a finding chart: an image with its place on the sky along the edges."""

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS
from math import exp


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = Array([202.47, 47.195])
    wcs.wcs.crpix = Array([150.5, 100.5])
    wcs.wcs.cdelt = Array([-0.0005, 0.0005])

    stars = SkyCoord(
        ra=Array([202.450, 202.500, 202.420]) * u.deg,
        dec=Array([47.200, 47.180, 47.170]) * u.deg,
    )
    x, y = wcs.world_to_pixel(stars)
    image: Array[f64, 2] = Array.zeros((200, 300))
    for k in range(len(x)):
        print(f"star {k + 1}: pixel ({x[k]:6.2f}, {y[k]:6.2f})")
        for i in range(200):
            for j in range(300):
                far = (float(j) - x[k]) ** 2.0 + (float(i) - y[k]) ** 2.0
                image[i, j] += exp(-far / 50.0)

    ax = WCSAxes(wcs)
    ax.imshow(image, cmap="gray")
    ax.grid(color="w", linestyle="dotted")
    ax.scatter_coord(stars, s=200.0, color="r", marker="+")
    ax.coords[0].set_axislabel("Right ascension")
    ax.coords[1].set_axislabel("Declination")
    ax.savefig("finder.svg")
    print("wrote finder.svg")
```

```text
$ baryon run finder
star 1: pixel (176.68, 109.50)
star 2: pixel (108.72,  69.51)
star 3: pixel (217.48,  49.52)
wrote finder.svg
```

- **`WCSAxes(wcs)`** takes the place of AstroPy's `plt.subplot(projection=wcs)`: a plot with sky
  axes is a class of its own. It has every method of byplot's `Axes` as well, which draw in pixels.
- **`ax.scatter_coord(stars, ...)`** marks positions on the sky, in whatever frame they are, so the
  crosses fall on the stars without a pixel being worked out.
- **`ax.grid(...)`** follows the sky: on a turned field its lines slant.

The Python program that prints the same lines:

```python
import matplotlib.pyplot as plt
import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.wcs import WCS

wcs = WCS(naxis=2)
wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
wcs.wcs.crval = [202.47, 47.195]
wcs.wcs.crpix = [150.5, 100.5]
wcs.wcs.cdelt = [-0.0005, 0.0005]

stars = SkyCoord(ra=[202.450, 202.500, 202.420] * u.deg, dec=[47.200, 47.180, 47.170] * u.deg)
x, y = wcs.world_to_pixel(stars)
rows, columns = np.mgrid[:200, :300]
image = np.zeros((200, 300))
for k in range(len(x)):
    print(f"star {k + 1}: pixel ({x[k]:6.2f}, {y[k]:6.2f})")
    image += np.exp(-((columns - x[k]) ** 2 + (rows - y[k]) ** 2) / 50.0)

ax = plt.subplot(projection=wcs)
ax.imshow(image, origin="lower", cmap="gray")
ax.grid(color="w", linestyle="dotted")
ax.scatter_coord(stars, s=200, color="r", marker="+")
ax.coords[0].set_axislabel("Right ascension")
ax.coords[1].set_axislabel("Declination")
plt.savefig("finder.svg")
print("wrote finder.svg")
```

[Plots with sky axes](../reference/astrobaryon-sky-axes.md) lists the label formats, how many ticks
to ask for and how to put a sky plot beside others.

## Where to go next

- [From a raw frame to a catalog](astronomy-survey.md) measures a calibrated frame from its sky to
  its fitted stars.
- [Effective PSFs](../reference/photutils-epsf.md) builds the shape of a star from the image's own
  stars, for when a Gaussian is not close enough.
- [Profiles](../reference/photutils-profiles.md) and [Isophotes](../reference/photutils-isophote.md)
  measure galaxies.
- [Coming from AstroPy](../reference/astropy-transition.md) lists where each part of AstroPy is.
