# The Learn AstroPy tutorials in Baryon

[Learn AstroPy](https://learn.astropy.org) teaches the library with 28 tutorials. This page says how
far each one goes in Baryon, and then shows four whole programs that follow their steps, each beside
its AstroPy version. A test builds and runs the four, and their output comes from AstroPy 8.0.3.
They make their own data, so they can be copied and run as they are.

Three changes hold for all of them. A program's statements go in `def main()`, whose return type
names the errors it can end with, such as `Raises[None, OSError | ValueError]`: the compiler says
which are missing ([errors](errors.md)). The modules are `astrobaryon`'s, with AstroPy's names,
while `astropy.io.fits` is the module `fits`. And plots are made with [`byplot`](plotting.md), which
has matplotlib's names but not all of them. [Moving from AstroPy](astropy-transition.md) lists the
other differences.

## Which tutorials run

"Runs" means that the tutorial's calculations were written in Baryon and print AstroPy's numbers,
the last digits of a fit aside. A star's altitude in *Astronomical coordinates 2* differs by 0.1
milliarcseconds, since AstroPy reads the Earth's rotation from another column of the same table.
Where the tutorial downloads its data, data of the same form was made. The figures were not compared.

| Tutorial | In Baryon | What it needs that is not built |
| --- | --- | --- |
| Viewing and manipulating FITS headers | Runs, [shown below](#reading-and-changing-a-header) | |
| Viewing and manipulating FITS images | Runs | |
| Viewing and manipulating data from FITS tables | Runs, its 2-D histogram written as a loop | `hist2d`, `histogram2d` |
| Create a very large FITS file from scratch | In part: a program writes a table or an image whole | Files grown byte by byte, and data changed through a memory map |
| Modeling 1: Make a quick fit | Runs, [shown below](#fitting-models-to-data) | |
| Modeling 2: Create a user defined model | Runs, [shown below](#fitting-models-to-data) | `@custom_model` |
| Spectroscopic data reduction 1 to 3 | All three run on the tutorials' own pictures, [shown below](#from-a-picture-of-a-spectrum-to-a-speed) | The line lists of NIST, from the network |
| Analyzing UVES spectroscopy | Runs | `drawstyle="steps-mid"`, a table written as LaTeX |
| Making plots with both redshift and age axes | Runs, [shown below](#distance-against-redshift) | `twiny`, the second axis above the plot |
| Units and integration | Runs | `trapezoid` of quantities: integrate the values, then give the unit |
| Using quantities for astrophysical calculations | Runs, its cube filled by a loop | `meshgrid` of quantities |
| Astronomical coordinates 1 to 4 | All four run, with the files that come with them | Points coloured by a value in `scatter`, `aitoff` maps, lookups by name and address |
| Celestial coordinates of an image, WCS | Runs | `print` of a `WCS`, `get_coords_overlay` |
| Synthetic images from simulations | Runs | `quiver`, for the arrows |
| Reading and plotting a catalog | Runs | `mollweide` maps |
| Visualizing Gaia's stars | No | `aitoff` maps, `hexbin`, plots in three dimensions, animations |
| Spectral cubes, cube reprojection, position-velocity diagrams | No | The packages `spectral-cube`, `reproject` and `pvextractor` |
| Orbits of Gaia's stars | No | The package `gala` |
| Color excess | No | The packages `synphot` and `dust_extinction` |
| Cone searches, a catalog over an image | No | `astroquery` and `pyvo`, which search archives over the network |

## Reading and changing a header

A small image is written, its header read and added to, the image saved under another name, and two
cards of that file changed in place, the steps of the tutorial *Viewing and manipulating FITS
headers*.

With AstroPy:

```python
import numpy as np
from astropy.io import fits

fits.writeto("field.fits", np.arange(12.0).reshape(3, 4), overwrite=True)

data, header = fits.getdata("field.fits", header=True)
print(data.shape, len(header))
header["OBJECT"] = "M31"
header["EXPTIME"] = (120.0, "[s] time the shutter was open")
fits.writeto("named.fits", data, header, overwrite=True)

with fits.open("named.fits", mode="update", memmap=True) as hdul:
    hdul[0].header["OBSERVER"] = "Hubble"
    hdul[0].header["EXPTIME"] = 90.0

print(repr(fits.getheader("named.fits")))
print(fits.getval("named.fits", "OBSERVER"))
```

With Baryon:

```python
import fits


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    fits.writeto("field.fits", Array.arange(12.0).reshape(3, 4), overwrite=True)

    data: Array[f64, 2] = fits.getdata("field.fits")
    header = fits.getheader("field.fits")
    print(data.shape, len(header))
    header["OBJECT"] = "M31"
    header["EXPTIME"] = (120.0, "[s] time the shutter was open")
    fits.writeto("named.fits", data, header, overwrite=True)

    with fits.open("named.fits", mode="update", memmap=True) as hdul:
        hdul[0].header["OBSERVER"] = "Hubble"
        hdul[0].header["EXPTIME"] = 90.0

    print(f"{fits.getheader('named.fits')!r}")
    observer: str = fits.getval("named.fits", "OBSERVER")
    print(observer)
```

Both print:

```text
(3, 4) 6
SIMPLE  =                    T / conforms to FITS standard                      
BITPIX  =                  -64 / array data type                                
NAXIS   =                    2 / number of array dimensions                     
NAXIS1  =                    4                                                  
NAXIS2  =                    3                                                  
OBJECT  = 'M31     '                                                            
EXPTIME =                 90.0 / [s] time the shutter was open                  
OBSERVER= 'Hubble  '                                                            
Hubble
```

- `getdata(name, header=True)` gives a pair in AstroPy. Here `getdata` and `getheader` are two
  calls, and the array's type is written, since the file decides it only when the program runs.
- `memmap=` is accepted and changes nothing: `fits.open` reads the headers, and an image when it is
  used. [`hdu.section`](data-files.md#reading-a-part-of-an-image) reads a part of a large one.
- `repr(header)` is `f"{header!r}"`.

## Fitting models to data

A line, a spectral line on a continuum with its place free, held and kept in a range, the same line
by `curve_fit`, and a model of the program's own: the steps of the tutorials *Modeling 1: Make a
quick fit using astropy.modeling* and *Modeling 2: Create a user defined model*. The scatter comes
from a formula, so both programs fit the same numbers.

With AstroPy:

```python
import numpy as np
from astropy.modeling import Fittable1DModel, Parameter, fitting, models
from scipy.optimize import curve_fit


def scatter(n):
    return np.sin(37.0 * np.arange(n) ** 2)


def show(model):
    for name, value in zip(model.param_names, model.parameters):
        print(f"  {name} = {value:.6f}")


def reduced_chi_square(residual, error, free):
    return ((residual / error) ** 2).sum() / (len(residual) - free)


# A straight line, the brightness of Cepheids against the logarithm of their period.
log_period = np.linspace(-0.5, 0.4, 40)
magnitude = 7.0 - 2.4 * log_period + 0.05 * scatter(40)
line = fitting.LinearLSQFitter()(models.Linear1D(), log_period, magnitude)
show(line)
residual = line(log_period) - magnitude
print(f"  reduced chi-square {reduced_chi_square(residual, 0.035, 2):.6f}")

# A spectral line on a sloping continuum, its place free, held, and kept in a range.
wavelength = np.linspace(6500.0, 6640.0, 141)
flux = 3.0 + 0.002 * (wavelength - 6500.0) + 0.1 * scatter(141)
flux += 12.0 * np.exp(-((wavelength - 6564.6) ** 2) / (2.0 * 8.0**2))
fitter = fitting.LevMarLSQFitter()
free = models.Gaussian1D(10.0, 6563.0, 10.0) + models.Polynomial1D(degree=1)
print("free")
show(fitter(free, wavelength, flux))
held = free.copy()
held.mean_0.fixed = True
print("held")
show(fitter(held, wavelength, flux))
bounded = free.copy()
bounded.mean_0.min = 6562.5
bounded.mean_0.max = 6563.5
print("bounded")
show(fitter(bounded, wavelength, flux))


# The same line by `curve_fit`, without the continuum.
def bell(x, a, b, c):
    return a * np.exp(-((x - b) ** 2) / (2.0 * c**2))


best, covariance = curve_fit(bell, wavelength, flux - 3.1, p0=[10.0, 6563.0, 10.0])
print(f"curve_fit {best[0]:.4f} {best[1]:.4f} {best[2]:.4f} +- {np.sqrt(covariance[1, 1]):.4f}")


# A model of the program's own.
class Wave(Fittable1DModel):
    height = Parameter(default=1.0)
    rate = Parameter(default=1.0)
    level = Parameter(default=0.0)

    @staticmethod
    def evaluate(x, height, rate, level):
        return height * np.sin(rate * x) + level

    @staticmethod
    def fit_deriv(x, height, rate, level):
        return [np.sin(rate * x), height * x * np.cos(rate * x), np.ones(len(x))]


x = np.linspace(0.0, 6.0, 80)
y = 3.0 * np.sin(2.0 * x) + 1.0 + 0.2 * scatter(80)
print("own")
show(fitter(Wave(height=4.0, rate=1.9), x, y))
```

With Baryon:

```python
from astrobaryon.modeling import fitting, models
from astrobaryon.modeling.models import Fittable1DModel, Parameter
from linalg import LinAlgError
from math import cos, exp, sin, sqrt
from optimize import curve_fit


def scatter(n: int) -> Array[f64, 1]:
    return sin(37.0 * Array.arange(0.0, f64(n)) ** 2)


def show(names: list[str], values: Array[f64, 1]) -> None:
    for name, value in zip(names, values):
        print(f"  {name} = {value:.6f}")


def reduced_chi_square(residual: Array[f64, 1], error: f64, free: int) -> f64:
    return ((residual / error) ** 2).sum() / (len(residual) - free)


def bell(x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
    return p[0] * exp(-((x - p[1]) ** 2) / (2.0 * p[2] ** 2))


class Wave(Struct, Fittable1DModel):
    """`height * sin(rate * x) + level`."""

    height: Parameter
    rate: Parameter
    level: Parameter

    def __init__(self, height: f64 = 1.0, rate: f64 = 1.0, level: f64 = 0.0):
        self.height = Parameter("height", height)
        self.rate = Parameter("rate", rate)
        self.level = Parameter("level", level)

    def fit_parameters(self) -> list[Parameter]:
        return [self.height.copy(), self.rate.copy(), self.level.copy()]

    def with_parameters(self, values: Array[f64, 1]) -> Wave:
        return Wave(values[0], values[1], values[2])

    def fit_evaluate(self, x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 1]:
        return p[0] * sin(p[1] * x) + p[2]

    def fit_derivatives(self, x: Array[f64, 1], p: Array[f64, 1]) -> Array[f64, 2] | None:
        rows: Array[f64, 2] = Array.ones((3, len(x)))
        rows[0, :] = sin(p[1] * x)
        rows[1, :] = p[0] * x * cos(p[1] * x)
        return rows


def main() -> Raises[
    None, ValueError | KeyError | LinAlgError | RuntimeError | fitting.NonFiniteValueError
]:
    # A straight line, the brightness of Cepheids against the logarithm of their period.
    log_period = Array.linspace(-0.5, 0.4, 40)
    magnitude = 7.0 - 2.4 * log_period + 0.05 * scatter(40)
    line = fitting.LinearLSQFitter()(models.Linear1D(), log_period, magnitude)
    show(line.param_names, line.parameters)
    residual = line(log_period) - magnitude
    print(f"  reduced chi-square {reduced_chi_square(residual, 0.035, 2):.6f}")

    # A spectral line on a sloping continuum, its place free, held, and kept in a range.
    wavelength = Array.linspace(6500.0, 6640.0, 141)
    flux = 3.0 + 0.002 * (wavelength - 6500.0) + 0.1 * scatter(141)
    flux += 12.0 * exp(-((wavelength - 6564.6) ** 2) / (2.0 * 8.0**2))
    fitter = fitting.LevMarLSQFitter()
    free = models.Gaussian1D(10.0, 6563.0, 10.0) + models.Polynomial1D(degree=1)
    print("free")
    fitted = fitter(free, wavelength, flux)
    show(fitted.param_names, fitted.parameters)
    held = free.copy()
    mean = held.parameter("mean_0")
    mean.fixed = True
    held.set_parameter("mean_0", mean)
    print("held")
    fitted = fitter(held, wavelength, flux)
    show(fitted.param_names, fitted.parameters)
    bounded = free.copy()
    mean = bounded.parameter("mean_0")
    mean.min = 6562.5
    mean.max = 6563.5
    bounded.set_parameter("mean_0", mean)
    print("bounded")
    fitted = fitter(bounded, wavelength, flux)
    show(fitted.param_names, fitted.parameters)

    # The same line by `curve_fit`, without the continuum.
    best, covariance = curve_fit(bell, wavelength, flux - 3.1, p0=Array([10.0, 6563.0, 10.0]))
    print(f"curve_fit {best[0]:.4f} {best[1]:.4f} {best[2]:.4f} +- {sqrt(covariance[1, 1]):.4f}")

    # A model of the program's own.
    x = Array.linspace(0.0, 6.0, 80)
    y = 3.0 * sin(2.0 * x) + 1.0 + 0.2 * scatter(80)
    print("own")
    own = fitter(Wave(height=4.0, rate=1.9), x, y)
    show(["height", "rate", "level"], Array([own.height.value, own.rate.value, own.level.value]))
```

Both print:

```text
  slope = -2.423216
  intercept = 6.991395
  reduced chi-square 0.879514
free
  amplitude_0 = 12.042219
  mean_0 = 6564.615287
  stddev_0 = 7.989762
  c0_1 = -11.220869
  c1_1 = 0.002185
held
  amplitude_0 = 11.813073
  mean_0 = 6563.000000
  stddev_0 = 8.169858
  c0_1 = -22.329535
  c1_1 = 0.003875
bounded
  amplitude_0 = 12.258670
  mean_0 = 6563.500000
  stddev_0 = 7.849910
  c0_1 = -11.194024
  c1_1 = 0.002181
curve_fit 12.0571 6564.6482 8.0097 +- 0.0290
own
  height = 2.986980
  rate = 1.997420
  level = 0.988309
```

- A compound model's parameter is taken out by name, changed and put back:
  `held.parameter("mean_0")`, then `held.set_parameter("mean_0", mean)`. A single model's is changed
  where it is, `line.slope.fixed = True`, as in AstroPy.
- `curve_fit` passes the parameters as one array, `p[0]` to `p[2]`, and needs `p0`.
- A model of the program's own names its trait and has four methods
  ([a model of your own](astrobaryon-fitting.md#a-model-of-your-own)). `@custom_model` is not built.
- `show` takes the names and values, since the models it is given are of two types.

## From a picture of a spectrum to a speed

A star's spectrum lies along a curve on a detector. The program finds the curve, adds up the light
along it, finds the wavelength of each pixel from three lines of a lamp, and measures the strength
and the speed of the star's hydrogen line: the steps of the three tutorials *Spectroscopic Data
Reduction Basics*, which use photographs of real spectra.

With AstroPy:

```python
import numpy as np
from astropy import constants
from astropy import units as u
from astropy.modeling.fitting import LevMarLSQFitter, LinearLSQFitter
from astropy.modeling.models import Gaussian1D, Linear1D, Polynomial1D


def picture(brightness):
    """A spectrum on a detector 80 pixels high, along a curve that sinks to the right."""
    y, x = np.mgrid[0:80, 0:400]
    centre = 45.0 - 0.03 * x + 2e-5 * x**2
    return np.round(20.0 + brightness[x] * np.exp(-((y - centre) ** 2) / (2.0 * 2.5**2)))


def extract(image, trace, weights):
    """The brightness along `trace`, each column's pixels weighted by the profile."""
    columns = [image[int(trace[i]) - 8 : int(trace[i]) + 8, i] for i in range(image.shape[1])]
    return np.array([np.average(column, weights=weights) for column in columns])


pixels = np.arange(400.0)
true_wavelength = 520.0 - 0.1 * pixels
star = picture(180.0 - 60.0 * np.exp(-((true_wavelength - 486.4) ** 2) / (2.0 * 0.8**2)))
lamp = picture(sum(200.0 * np.exp(-((pixels - p) ** 2) / 4.5) for p in (50.0, 188.0, 353.0)))

# The trace: where the light falls, column by column.
background = np.median(star)
rows = np.repeat(np.arange(20, 60)[:, None], 400, axis=1)
centres = np.average(rows, axis=0, weights=star[20:60, :] - background)
trace = LinearLSQFitter()(Polynomial1D(degree=2), pixels, centres)(pixels)
print(f"background {background}, trace {trace[0]:.4f} to {trace[-1]:.4f}")

# The profile across it, and the two spectra.
cutouts = np.array([star[int(trace[i]) - 8 : int(trace[i]) + 8, i] for i in range(400)])
profile = (cutouts - background).mean(axis=0)
across = np.arange(-8.0, 8.0)
shape = LevMarLSQFitter()(Gaussian1D(profile.max(), 0.0, 2.0), across, profile)
print(f"profile {shape.amplitude.value:.4f} {shape.mean.value:.4f} {shape.stddev.value:.4f}")
spectrum = extract(star, trace, shape(across))
lines = extract(lamp, trace, shape(across))

# The lamp's three known lines give the wavelength of each pixel.
known = [515.0, 501.2, 484.7]
found = []
for guess in (52, 186, 355):
    near = slice(guess - 8, guess + 8)
    found.append(np.average(pixels[near], weights=lines[near] - np.median(lines)))
scale = LinearLSQFitter()(Linear1D(), found, known)
print(f"scale {scale.slope.value:.6f} {scale.intercept.value:.4f}")
print("500 nm falls on pixel", f"{scale.inverse(500.0):.3f}")
wavelength = scale(pixels)

# The star's hydrogen line: its strength and its speed.
near = (wavelength > 482.0) & (wavelength < 492.0)
guess = Linear1D(0.0, 90.0) + Gaussian1D(-30.0, 486.0, 1.0)
fitted = LevMarLSQFitter()(guess, wavelength[near], spectrum[near])
continuum, line = fitted
width = -line(wavelength[near]).sum() * 0.1 / continuum(line.mean.value) * u.nm
print(f"equivalent width {width:.4f}")
rest = 486.135 * u.nm
speed = (line.mean.value * u.nm - rest) / rest * constants.c
print(f"speed {speed.to(u.km / u.s):.3f}")
```

With Baryon:

```python
import astrobaryon.units as u
from astrobaryon import constants
from astrobaryon.modeling.fitting import LevMarLSQFitter, LinearLSQFitter, NonFiniteValueError
from astrobaryon.modeling.models import Gaussian1D, Linear1D, Polynomial1D
from linalg import LinAlgError
from math import exp
from stats import average, median


def picture(brightness: Array[f64, 1]) -> Array[f64, 2]:
    """A spectrum on a detector 80 pixels high, along a curve that sinks to the right."""
    out: Array[f64, 2] = Array.zeros((80, 400))
    for x in range(400):
        centre = 45.0 - 0.03 * x + 2e-5 * x**2
        for y in range(80):
            light = brightness[x] * exp(-((y - centre) ** 2) / (2.0 * 2.5**2))
            out[y, x] = f64(round(20.0 + light))
    return out


def across_trace(image: Array[f64, 2], trace: Array[f64, 1]) -> Array[f64, 2]:
    """The 16 pixels across `trace` in each column, one row a column."""
    out: Array[f64, 2] = Array.zeros((400, 16))
    for i in range(400):
        middle = int(trace[i])
        out[i, :] = image[middle - 8:middle + 8, i]
    return out


def extract(
    image: Array[f64, 2], trace: Array[f64, 1], weights: Array[f64, 1]
) -> Array[f64, 1]:
    """The brightness along `trace`, each column's pixels weighted by the profile."""
    cutouts = across_trace(image, trace)
    return Array([average(cutouts[i, :].copy(), weights) for i in range(400)])


def main() -> Raises[
    None, ValueError | KeyError | LinAlgError | NonFiniteValueError | u.UnitConversionError
]:
    pixels = Array.arange(0.0, 400.0)
    true_wavelength = 520.0 - 0.1 * pixels
    star = picture(180.0 - 60.0 * exp(-((true_wavelength - 486.4) ** 2) / (2.0 * 0.8**2)))
    peaks = Array.zeros(400)
    for p in [50.0, 188.0, 353.0]:
        peaks += 200.0 * exp(-((pixels - p) ** 2) / 4.5)
    lamp = picture(peaks)

    # The trace: where the light falls, column by column.
    background = median(star.copy().reshape(80 * 400))
    rows = Array.arange(20.0, 60.0)
    centres = Array([average(rows, star[20:60, i] - background) for i in range(400)])
    trace = LinearLSQFitter()(Polynomial1D(degree=2), pixels, centres)(pixels)
    print(f"background {background}, trace {trace[0]:.4f} to {trace[-1]:.4f}")

    # The profile across it, and the two spectra.
    profile = (across_trace(star, trace) - background).mean(axis=0)
    across = Array.arange(-8.0, 8.0)
    shape = LevMarLSQFitter()(Gaussian1D(profile.max(), 0.0, 2.0), across, profile)
    print(f"profile {shape.amplitude.value:.4f} {shape.mean.value:.4f} {shape.stddev.value:.4f}")
    spectrum = extract(star, trace, shape(across))
    lines = extract(lamp, trace, shape(across))

    # The lamp's three known lines give the wavelength of each pixel.
    known = Array([515.0, 501.2, 484.7])
    floor = median(lines)
    found = Array(
        [average(pixels[g - 8:g + 8], lines[g - 8:g + 8] - floor) for g in [52, 186, 355]]
    )
    scale = LinearLSQFitter()(Linear1D(), found, known)
    print(f"scale {scale.slope.value:.6f} {scale.intercept.value:.4f}")
    back = scale.inverse
    print("500 nm falls on pixel", f"{back(500.0):.3f}")
    wavelength = scale(pixels)

    # The star's hydrogen line: its strength and its speed.
    near = (wavelength > 482.0) & (wavelength < 492.0)
    guess = Linear1D(0.0, 90.0) + Gaussian1D(-30.0, 486.0, 1.0)
    fitted = LevMarLSQFitter()(guess, wavelength[near], spectrum[near])
    continuum = Linear1D(fitted.value("slope_0"), fitted.value("intercept_0"))
    mean = fitted.value("mean_1")
    line = Gaussian1D(fitted.value("amplitude_1"), mean, fitted.value("stddev_1"))
    width = -line(wavelength[near]).sum() * 0.1 / continuum(mean) * u.nm
    print(f"equivalent width {width:.4f}")
    rest = 486.135 * u.nm
    speed = (mean * u.nm - rest) / rest * constants.c
    print(f"speed {speed.to(u.km / u.s):.3f}")
```

Both print:

```text
background 20.0, trace 45.0003 to 36.2138
profile 175.8837 0.5117 2.5159
scale -0.100000 519.9999
500 nm falls on pixel 200.000
equivalent width 0.5826 nm
speed 154.474 km / s
```

- `np.average` along an axis, with weights, is a loop over the columns with
  [`stats.average`](statistics.md#average).
- An array of a sliced column is a copy: `cutouts[i, :].copy()`.
- `scale.inverse(500.0)` takes two steps, since a property's value is called from a variable.
- `continuum, line = fitted` is written out: a fitted compound model gives its values by name, and
  the two models are made from them.
- The tutorial reads its pictures with Pillow. [`Image.open`](images.md) reads the same files:
  `Image.open("star.bmp").to_array(u8)`.

## Distance against redshift

How far away a galaxy looks by its size, in two cosmologies, and the redshift at five ages of the
universe: the numbers of the tutorial *Make a plot with both redshift and universe age axes using
astropy.cosmology*.

With AstroPy:

```python
import astropy.units as u
import numpy as np
from astropy.cosmology import FlatLambdaCDM, Planck13, z_at_value

cosmo = FlatLambdaCDM(H0=70 * u.km / u.s / u.Mpc, Om0=0.3)
redshift = np.arange(0.0, 6.0, 0.1)
distance = cosmo.angular_diameter_distance(redshift)
planck = Planck13.angular_diameter_distance(redshift)
farthest = distance.argmax()
print(f"farthest at redshift {redshift[farthest]:.1f}, {distance[farthest]:.3f}")
for z in (10, 30, 50):
    print(f"{redshift[z]:.1f} {distance[z]:.3f} {planck[z]:.3f}")

for age in [13.0, 10.0, 6.0, 3.0, 1.0] * u.Gyr:
    print(f"{age.value:g} billion years: redshift {z_at_value(cosmo.age, age).value:.6f}")
```

With Baryon:

```python
import astrobaryon.units as u
from astrobaryon.cosmology import CosmologyError, FlatLambdaCDM, Planck13
from integrate import IntegrationError


def main() -> Raises[None, CosmologyError | IntegrationError | ValueError]:
    cosmo = FlatLambdaCDM(H0=70 * u.km / u.s / u.Mpc, Om0=0.3)
    redshift = Array.arange(0.0, 6.0, 0.1)
    distance = cosmo.angular_diameter_distance(redshift)
    planck = Planck13().angular_diameter_distance(redshift)
    farthest = distance.value.argmax()
    print(f"farthest at redshift {redshift[farthest]:.1f}, {distance[farthest]:.3f}")
    for z in [10, 30, 50]:
        print(f"{redshift[z]:.1f} {distance[z]:.3f} {planck[z]:.3f}")

    for age in [13.0, 10.0, 6.0, 3.0, 1.0]:
        when = cosmo.z_at_value("age", age * u.Gyr)
        print(f"{age:g} billion years: redshift {when:.6f}")
```

Both print:

```text
farthest at redshift 1.6, 1747.567 Mpc
1.0 1651.914 Mpc 1697.579 Mpc
3.0 1588.921 Mpc 1627.325 Mpc
5.0 1295.895 Mpc 1325.833 Mpc
13 billion years: redshift 0.034265
10 billion years: redshift 0.305300
6 billion years: redshift 0.939431
3 billion years: redshift 2.153211
1 billion years: redshift 5.606047
```

- `Planck13()` is a function, and `z_at_value` a method that names what it inverts,
  `cosmo.z_at_value("age", age)`, which gives a plain number.
- An array of quantities is compared by its values, `distance.value.argmax()`.
- A loop's variable keeps one type for the whole function, so the second loop's result has a name of
  its own.
