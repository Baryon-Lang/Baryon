# Five AstroPy data programs in Baryon

Five whole programs for images, headers, spectra and light curves, as astronomers write them with
AstroPy, each beside its Baryon version, which prints the same text. A test builds and runs every
one, and the AstroPy output comes from AstroPy 8.0.3. Each section ends with the lines that had to
change and why, so a program of your own can be moved the same way.

Two changes hold for all five. A program's statements go in `def main()`, whose return type names
the errors it can end with, such as `Raises[None, OSError | ValueError]`: the compiler says which
are missing ([errors](errors.md)). And the modules are `astrobaryon`'s, with AstroPy's names, while
`astropy.io.fits` is the module `fits`.

The files the programs read are made by
[`make_files.py`](../../crates/driver/tests/fixtures/astropy_data_programs/make_files.py). The files
the first two programs write are AstroPy's to the last byte. The other differences between the two
libraries are in [Moving from AstroPy](astropy-transition.md).

## Stacking images

Four exposures of one field, each with its sky taken off, are combined into one image without the
pixels that cosmic rays hit, and the image is written with a header that says how.

With AstroPy:

```python
import glob
import os

import numpy as np
from astropy.io import fits
from astropy.stats import sigma_clip, sigma_clipped_stats

files = sorted(glob.glob("raw/*.fits"))
frames = []
total = 0.0
for name in files:
    with fits.open(name) as hdul:
        data = hdul[0].data.astype(float)
        header = hdul[0].header
        mean, median, std = sigma_clipped_stats(data, sigma=3.0, maxiters=5)
        print(f"{os.path.basename(name)}: {header['EXPTIME']:.1f} s, sky {median:.2f} +/- {std:.2f}")
        frames.append(data - median)
        total += header["EXPTIME"]
cube = np.stack(frames)
clipped = sigma_clip(cube, sigma=3.0, cenfunc="median", stdfunc="mad_std", axis=0)
combined = clipped.mean(axis=0).filled(np.nan)
print("rejected", clipped.mask.sum(), "of", cube.size)
print("combined", combined.shape, f"{combined.max():.3f}", f"{combined.std():.3f}")

out = fits.getheader(files[0])
out["EXPTIME"] = (total, "total exposure")
out["NCOMBINE"] = (len(files), "frames combined")
out.add_history("combined with sigma clipping")
for name in files:
    out["HISTORY"] = os.path.basename(name)
del out["OBSERVER"]
hdu = fits.PrimaryHDU(combined.astype(np.float32), header=out)
hdu.writeto("stack.fits", overwrite=True)
fits.info("stack.fits")
print(repr(fits.getheader("stack.fits")))
```

With Baryon:

```python
import os
from math import isnan

import fits
from astrobaryon.stats import sigma_clip, sigma_clipped_stats


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    files = sorted(os.listdir("raw"))
    cube = Array.zeros((len(files), 60, 80))
    total = 0.0
    for index, name in enumerate(files):
        with fits.open(f"raw/{name}") as hdul:
            data = hdul[0].data.astype(float)
            exposure: float = hdul[0].header["EXPTIME"]
            mean, median, std = sigma_clipped_stats(data, sigma=3.0, maxiters=5)
            print(f"{name}: {exposure:.1f} s, sky {median:.2f} +/- {std:.2f}")
            cube[index, :, :] = data - median
            total += exposure
    clipped = sigma_clip(cube, sigma=3.0, cenfunc="median", stdfunc="mad_std", axis=0)
    combined, _, _ = sigma_clipped_stats(
        cube, sigma=3.0, cenfunc="median", stdfunc="mad_std", axis=0
    )
    print("rejected", isnan(clipped).sum(), "of", cube.size)
    print("combined", combined.shape, f"{combined.max():.3f}", f"{combined.std():.3f}")

    out = fits.getheader(f"raw/{files[0]}")
    out["EXPTIME"] = (total, "total exposure")
    out["NCOMBINE"] = (len(files), "frames combined")
    out.add_history("combined with sigma clipping")
    for name in files:
        out["HISTORY"] = name
    del out["OBSERVER"]
    hdu = fits.PrimaryHDU(combined.astype(f32), header=out)
    hdu.writeto("stack.fits", overwrite=True)
    fits.info("stack.fits")
    print(fits.getheader("stack.fits").tostring(sep="\n", endcard=False, padding=False))
```

Both print:

```text
img00.fits: 30.0 s, sky 100.06 +/- 5.04
img01.fits: 31.0 s, sky 99.97 +/- 5.08
img02.fits: 32.0 s, sky 100.01 +/- 5.06
img03.fits: 33.0 s, sky 100.29 +/- 5.06
rejected 1460 of 19200
combined (60, 80) 1476.725 81.776
Filename: stack.fits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 PrimaryHDU      30   (80, 60)   float32   
SIMPLE  =                    T / conforms to FITS standard                      
BITPIX  =                  -32 / array data type                                
NAXIS   =                    2 / number of array dimensions                     
NAXIS1  =                   80                                                  
NAXIS2  =                   60                                                  
WCSAXES =                    2 / Number of coordinate axes                      
CRPIX1  =                 40.5 / Pixel coordinate of reference point            
CRPIX2  =                 30.5 / Pixel coordinate of reference point            
CDELT1  =              -0.0002 / [deg] Coordinate increment at reference point  
CDELT2  =               0.0002 / [deg] Coordinate increment at reference point  
CUNIT1  = 'deg'                / Units of coordinate increment and value        
CUNIT2  = 'deg'                / Units of coordinate increment and value        
CTYPE1  = 'RA---TAN'           / Right ascension, gnomonic projection           
CTYPE2  = 'DEC--TAN'           / Declination, gnomonic projection               
CRVAL1  =                150.1 / [deg] Coordinate value at reference point      
CRVAL2  =                  2.2 / [deg] Coordinate value at reference point      
LONPOLE =                180.0 / [deg] Native longitude of celestial pole       
LATPOLE =                  2.2 / [deg] Native latitude of celestial pole        
MJDREF  =                  0.0 / [d] MJD of fiducial time                       
RADESYS = 'ICRS'               / Equatorial coordinate system                   
OBJECT  = 'M 101   '                                                            
EXPTIME =                126.0 / total exposure                                 
FILTER  = 'g       '                                                            
DATE-OBS= '2026-01-10T03:00:00'                                                 
NCOMBINE=                    4 / frames combined                                
HISTORY combined with sigma clipping                                            
HISTORY img00.fits                                                              
HISTORY img01.fits                                                              
HISTORY img02.fits                                                              
HISTORY img03.fits                                                              
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `glob.glob("raw/*.fits")` | `os.listdir("raw")` | `glob` is not built; the names come without their directory |
| `np.stack(frames)` | `cube[index, :, :] = ...` into an array made first | An `Array` has its size from the start, and an index for each dimension |
| `header['EXPTIME']` in an f-string | `exposure: float = hdul[0].header["EXPTIME"]` | A card's type comes from where its value goes ([decision 0044](../decisions/0044-fits-images-and-headers.md)) |
| `clipped.mask.sum()` | `isnan(clipped).sum()` | There are no masked arrays: a clipped value is NaN ([sigma clipping](astrobaryon-stats.md)) |
| `clipped.mean(axis=0).filled(np.nan)` | `sigma_clipped_stats(cube, ..., axis=0)` | It gives the mean, median and spread of the values kept, NaN where none is |
| `print(repr(header))` | `print(header.tostring(sep="\n", endcard=False, padding=False))` | The same text: there is no `repr` |

## Editing headers in a folder

Each file of a folder gets the cards an archive asks for, and is saved to another folder.

With AstroPy:

```python
from pathlib import Path

from astropy.io import fits

Path("edited").mkdir(exist_ok=True)
for path in sorted(Path("raw").glob("*.fits")):
    with fits.open(path) as hdul:
        header = hdul[0].header
        header.set("TELESCOP", "Keck I", "telescope", after="OBJECT")
        header["OBSERVER"] = header["OBSERVER"].strip()
        header.comments["FILTER"] = "filter name"
        if "LONPOLE" in header:
            header.remove("LONPOLE")
        latpole = header.pop("LATPOLE")
        header.rename_keyword("DATE-OBS", "DATE-BEG")
        exposure = header.get("EXPTIME", 0.0)
        header["AIRMASS"] = (1.0 + exposure / 100, "at the start")
        header.extend([("PROPID", "2026A-12"), ("SEMESTER", "2026A", "observing semester")])
        header.add_comment("edited by the archive")
        hdul.writeto(Path("edited") / path.name, overwrite=True)
        print(path.name, latpole, exposure, len(header))

first = fits.getheader("edited/img00.fits")
for card in first.cards[-9:]:
    print(card.keyword, "|", card.comment)
print(repr(first["CR*"]))
for keyword in first:
    if keyword.endswith("1"):
        print(keyword, end=" ")
print()
print(list(first["COMMENT"]))
```

With Baryon:

```python
import os

import fits


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    os.makedirs("edited", exist_ok=True)
    for name in sorted(os.listdir("raw")):
        with fits.open(f"raw/{name}") as hdul:
            header = hdul[0].header.copy()
            header.set("TELESCOP", "Keck I", "telescope", after="OBJECT")
            observer: str = header["OBSERVER"]
            header["OBSERVER"] = observer.strip()
            header.comments["FILTER"] = "filter name"
            if "LONPOLE" in header:
                header.remove("LONPOLE")
            latpole: float = header.pop("LATPOLE")
            header.rename_keyword("DATE-OBS", "DATE-BEG")
            exposure = header.get("EXPTIME", 0.0)
            header["AIRMASS"] = (1.0 + exposure / 100, "at the start")
            header.extend([
                fits.Card("PROPID", "2026A-12"),
                fits.Card("SEMESTER", "2026A", "observing semester"),
            ])
            header.add_comment("edited by the archive")
            hdul[0].header = header.copy()
            hdul.writeto(f"edited/{name}", overwrite=True)
            print(name, latpole, exposure, len(header))

    first = fits.getheader("edited/img00.fits")
    cards = first.cards
    for index in range(len(cards) - 9, len(cards)):
        print(cards[index].keyword, "|", cards[index].comment)
    places: fits.Header = first["CR*"]
    print(places.tostring(sep="\n", endcard=False, padding=False))
    for keyword in first:
        if keyword.endswith("1"):
            print(keyword, end=" ")
    print()
    notes: list[str] = first["COMMENT"]
    print(notes)
```

Both print:

```text
img00.fits 2.2 30.0 28
img01.fits 2.2 31.0 28
img02.fits 2.2 32.0 28
img03.fits 2.2 33.0 28
TELESCOP | telescope
EXPTIME | seconds
FILTER | filter name
DATE-BEG | 
OBSERVER | 
AIRMASS | at the start
PROPID | 
SEMESTER | observing semester
COMMENT | 
CRPIX1  =                 40.5 / Pixel coordinate of reference point            
CRPIX2  =                 30.5 / Pixel coordinate of reference point            
CRVAL1  =                150.1 / [deg] Coordinate value at reference point      
CRVAL2  =                  2.2 / [deg] Coordinate value at reference point      
NAXIS1 CRPIX1 CDELT1 CUNIT1 CTYPE1 CRVAL1 
['edited by the archive']
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `Path("edited").mkdir(exist_ok=True)` | `os.makedirs("edited", exist_ok=True)` | `Path` has no `mkdir` yet |
| `sorted(Path("raw").glob("*.fits"))` | `sorted(os.listdir("raw"))` | `Path` has no `glob` yet |
| `header = hdul[0].header`, changed in place | `header = hdul[0].header.copy()`, then `hdul[0].header = header.copy()` | A name owns its value, so two names never change one header. `hdul[0].header.set(...)` changes it in place without the copy ([values and references](values-and-references.md)) |
| `header.pop("LATPOLE")` | `latpole: float = header.pop("LATPOLE")` | The type comes from where the value goes |
| `header.extend([("PROPID", "2026A-12"), ...])` | `header.extend([fits.Card("PROPID", "2026A-12"), ...])` | The elements of a list have one type |
| `first["CR*"]` | `places: fits.Header = first["CR*"]` | Said to be a `Header`, a read takes every card the wildcard fits |
| `first["COMMENT"]` | `notes: list[str] = first["COMMENT"]` | Said to be a `list[str]`, it takes the text of each card |

## Fitting a spectral line

H alpha and a line of nitrogen on a sloped continuum, fitted together with one width, then the
strength of H alpha and its velocity.

With AstroPy:

```python
import numpy as np
from astropy import units as u
from astropy.constants import c
from astropy.io import fits
from astropy.modeling import fitting, models

with fits.open("spec.fits") as hdul:
    table = hdul["SPECTRUM"].data
    print(hdul[1].columns.names, hdul[1].columns["wavelength"].unit)
    wavelength = np.array(table["wavelength"])
    flux = np.array(table["flux"], dtype=float)

continuum = models.Polynomial1D(1, c0=1.0, c1=0.0)
halpha = models.Gaussian1D(amplitude=3, mean=6564, stddev=2, name="halpha")
nii = models.Gaussian1D(amplitude=1, mean=6585, stddev=2, name="nii")
start = continuum + halpha + nii
start.mean_1.bounds = (6555, 6575)
start.stddev_2.tied = lambda model: model.stddev_1
fitter = fitting.TRFLSQFitter()
fit = fitter(start, wavelength, flux)
print(list(fit.param_names))
print(np.round(fit.parameters, 4))
line = fit["halpha"]
print(f"{line.mean.value:.3f} {line.fwhm:.3f} {line.amplitude.value:.3f}")
area = line.amplitude.value * line.stddev.value * np.sqrt(2 * np.pi)
print(f"flux {area:.3f}")
velocity = ((line.mean.value * u.AA).to(u.um) / (0.65646 * u.um) - 1) * c.to(u.km / u.s)
print(f"{velocity:.2f}")
residual = flux - fit(wavelength)
reduced = (residual**2).sum() / 0.05**2 / (flux.size - 7)
print(f"rms {residual.std():.4f}, reduced chi2 {reduced:.3f}")
errors = np.sqrt(np.diag(fitter.fit_info["param_cov"]))
print(np.round(errors, 4))
```

With Baryon:

```python
from math import pi, sqrt

import fits
from astrobaryon import units as u
from astrobaryon.constants import c
from astrobaryon.modeling import fitting, models


class Point(Struct):
    """A row of the spectrum."""

    wavelength: f64  # in angstroms
    flux: f64  # as a fraction of the continuum


def same_width(model: InOut[models.CompoundModel1D]):
    """Gives the second line the width of the first."""
    model.set_value("stddev_2", model.value("stddev_1"))


def main() -> Raises[None, OSError | ValueError | KeyError | fitting.NonFiniteValueError]:
    with fits.open("spec.fits") as hdul:
        print(hdul[1].columns.names, hdul[1].columns["wavelength"].unit)
        table: DataFrame[Point] = hdul["SPECTRUM"].data
        wavelength = table["wavelength"].copy()
        flux = table["flux"].copy()

    continuum = models.Polynomial1D(1, coefficients=[1.0, 0.0])
    halpha = models.Gaussian1D(amplitude=3, mean=6564, stddev=2)
    nii = models.Gaussian1D(amplitude=1, mean=6585, stddev=2)
    start = continuum + halpha + nii
    mean = start.parameter("mean_1")
    mean.min = 6555.0
    mean.max = 6575.0
    start.set_parameter("mean_1", mean)
    width = start.parameter("stddev_2")
    width.tied = True
    start.set_parameter("stddev_2", width)
    fitter = fitting.TRFLSQFitter()
    fit = fitter(start, wavelength, flux, tied=same_width)
    print(fit.param_names)
    print(fit.parameters.round(4))
    line = models.Gaussian1D(
        fit.value("amplitude_1"), fit.value("mean_1"), fit.value("stddev_1")
    )
    print(f"{line.mean.value:.3f} {line.fwhm:.3f} {line.amplitude.value:.3f}")
    area = line.amplitude.value * line.stddev.value * sqrt(2 * pi)
    print(f"flux {area:.3f}")
    velocity = ((line.mean.value * u.AA).to(u.um) / (0.65646 * u.um) - 1) * c.to(u.km / u.s)
    print(f"{velocity:.2f}")
    residual = flux - fit(wavelength)
    reduced = (residual**2).sum() / 0.05**2 / (flux.size - 7)
    print(f"rms {residual.std():.4f}, reduced chi2 {reduced:.3f}")
    info = fitter.fit_info
    if info is not None:
        covariance = info.param_cov
        if covariance is not None:
            print(Array([sqrt(covariance[i, i]) for i in range(7)]).round(4))
```

Both print:

```text
['wavelength', 'flux'] Angstrom
['c0_0', 'c1_0', 'amplitude_1', 'mean_1', 'stddev_1', 'amplitude_2', 'mean_2', 'stddev_2']
[-5.2379000e+00  9.0000000e-04  3.1897000e+00  6.5646221e+03
  2.1088000e+00  1.0736000e+00  6.5852473e+03  2.1088000e+00]
6564.622 4.966 3.190
flux 16.861
1.01 km / s
rms 0.0540, reduced chi2 1.194
[5.305e-01 1.000e-04 2.460e-02 1.870e-02 1.900e-02 2.070e-02 5.550e-02]
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `table["wavelength"]` | `table: DataFrame[Point] = hdul["SPECTRUM"].data`, then `table["wavelength"]` | A struct names the columns read and their types ([tables](fits-tables.md)) |
| `Polynomial1D(1, c0=1.0, c1=0.0)` | `Polynomial1D(1, coefficients=[1.0, 0.0])` | One list of coefficients ([polynomials](astrobaryon-modeling.md)) |
| `start.mean_1.bounds = (6555, 6575)` | `mean = start.parameter("mean_1")`, its `min` and `max`, then `set_parameter` | A compound's parameters are found by name at run time ([compound models](astrobaryon-modeling.md#compound-models)) |
| `start.stddev_2.tied = lambda ...` | `width.tied = True`, and `tied=same_width` in the call | The fitter takes the function ([tied parameters](astrobaryon-fitting.md#tied-parameters)) |
| `fit["halpha"]` | A `Gaussian1D` of `fit.value("mean_1")` and the others | Models have no names; `fit.submodel(1)` gives the leaf as a union of every model |
| `fitter.fit_info["param_cov"]` | `info.param_cov`, after `if info is not None:` | Before the first fit there is none |
| `print(fit)` | `print(fit.param_names)` and `print(fit.parameters)` | `print` shows a Baryon model's fields, not AstroPy's table |

## A cutout saved to a file

A piece of an image around a position on the sky, saved with its own world coordinates, then read
back to find its brightest pixel.

With AstroPy:

```python
import numpy as np
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.nddata import Cutout2D
from astropy.stats import sigma_clipped_stats
from astropy.wcs import WCS

hdu = fits.open("raw/img01.fits")[0]
wcs = WCS(hdu.header)
position = SkyCoord(150.0961 * u.deg, 2.2020 * u.deg, frame="icrs")
size = u.Quantity((12, 16), u.arcsec)
cutout = Cutout2D(hdu.data, position, size, wcs=wcs)
print(cutout.data.shape, cutout.origin_original, cutout.bbox_original)
hdu.data = cutout.data
hdu.header.update(cutout.wcs.to_header())
hdu.header["HISTORY"] = "cut out"
hdu.writeto("cutout.fits", overwrite=True)

with fits.open("cutout.fits") as hdul:
    header = hdul[0].header
    print(header["NAXIS1"], header["NAXIS2"], header["CRPIX1"], header["CRPIX2"])
    small = WCS(header)
    data = hdul[0].data
    row, column = np.unravel_index(np.argmax(data), data.shape)
    where = small.pixel_to_world(column, row)
    print(row, column, f"{where.ra.deg:.6f} {where.dec.deg:.6f}")
    print(f"{where.separation(position).deg * 3600:.3f} arcsec from the position")
    mean, median, std = sigma_clipped_stats(data, sigma=3)
    print(f"{mean:.2f} {median:.2f} {std:.2f}")
```

With Baryon:

```python
import fits
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from astrobaryon.stats import sigma_clipped_stats
from astrobaryon.wcs import WCS, NoConvergence


def main() -> (
    Raises[
        None,
        OSError | ValueError | KeyError | fits.VerifyError | NoConvergence | NoOverlapError
        | PartialOverlapError,
    ]
):
    hdu = fits.open("raw/img01.fits")[0].copy()
    wcs = WCS(hdu.header)
    position = SkyCoord(150.0961 * u.deg, 2.2020 * u.deg, frame="icrs")
    size = ((12 * u.arcsec).to(u.deg), (16 * u.arcsec).to(u.deg))
    cutout = Cutout2D(hdu.data.astype(float), position, size, wcs=wcs)
    print(cutout.data.shape, cutout.origin_original, cutout.bbox_original)
    hdu.data = cutout.data.astype(f32)
    solution = cutout.wcs
    if solution is not None:
        hdu.header.update(solution.to_header())
    hdu.header["HISTORY"] = "cut out"
    hdu.writeto("cutout.fits", overwrite=True)

    with fits.open("cutout.fits") as hdul:
        header = hdul[0].header.copy()
        width: int = header["NAXIS1"]
        height: int = header["NAXIS2"]
        across: float = header["CRPIX1"]
        up: float = header["CRPIX2"]
        print(width, height, across, up)
        small = WCS(header)
        data = hdul[0].data.astype(float)
        row, column = Array.unravel_index(data.argmax(), data.shape)
        where = small.pixel_to_world(float(column), float(row))
        print(row, column, f"{where.ra.deg:.6f} {where.dec.deg:.6f}")
        print(f"{where.separation(position).deg * 3600:.3f} arcsec from the position")
        mean, median, std = sigma_clipped_stats(data, sigma=3)
        print(f"{mean:.2f} {median:.2f} {std:.2f}")
```

Both print:

```text
(17, 22) (48, 32) ((32, 48), (48, 69))
22 17 -7.5 -1.5
9 8 150.096698 2.202300
2.406 arcsec from the position
103.79 101.04 10.83
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `hdu = fits.open(path)[0]` | `hdu = fits.open(path)[0].copy()` | The HDU outlives its list |
| `u.Quantity((12, 16), u.arcsec)` | A tuple of two quantities | Each quantity is a value of its own |
| `cutout.wcs.to_header()` | The same after `if solution is not None:` | A cutout made without a `wcs` has none |
| `Cutout2D(...)`, which can raise | `NoOverlapError` and `PartialOverlapError` in `Raises` | They are not kinds of `ValueError` here ([cutouts](astrobaryon-nddata.md)) |
| `Cutout2D(hdu.data, ...)` | `Cutout2D(hdu.data.astype(float), ...)`, and `.astype(f32)` to save it | A cutout holds `f64` |
| `np.unravel_index(np.argmax(data), data.shape)` | `Array.unravel_index(data.argmax(), data.shape)` | None |
| `small.pixel_to_world(column, row)` | `small.pixel_to_world(float(column), float(row))` | A pixel's place is a `float` |

## A periodogram

The period of a variable star, how sure it is, the light curve folded into five bins, and the
periodogram saved as a table.

With AstroPy:

```python
import numpy as np
from astropy import units as u
from astropy.io import fits
from astropy.stats import sigma_clip
from astropy.timeseries import LombScargle

with fits.open("lc.fits") as hdul:
    data = hdul["LC"].data
    t = data["time"] * u.day
    mag = data["mag"] * u.mag
    err = data["err"] * u.mag

ls = LombScargle(t, mag, err)
frequency, power = ls.autopower(minimum_frequency=0.05 / u.day, maximum_frequency=2 / u.day)
best = frequency[np.argmax(power)]
period = (1 / best).to(u.day)
print(len(frequency), f"{period:.4f}", f"{power.max():.4f}")
print(f"{ls.false_alarm_probability(power.max()):.3e}")
print(f"{ls.false_alarm_level(0.01):.4f}")
phase = (t.value / period.value) % 1
model = ls.model(np.linspace(0, period.value, 5) * u.day, best)
print(np.round(model, 4))
print(np.round(ls.model_parameters(best), 4))
bins = np.linspace(0, 1, 6)
for low, high in zip(bins[:-1], bins[1:]):
    chosen = (phase >= low) & (phase < high)
    print(f"{low:.1f}-{high:.1f} {chosen.sum():3d} {mag[chosen].mean():.4f}")
residual = mag - ls.model(t, best)
print(f"{residual.std():.4f}", sigma_clip(residual.value, sigma=3).mask.sum())
fits.BinTableHDU.from_columns([
    fits.Column(name="frequency", format="D", unit="1/d", array=frequency.value),
    fits.Column(name="power", format="D", array=power.value),
]).writeto("periodogram.fits", overwrite=True)
```

With Baryon:

```python
import fits
from astrobaryon import units as u
from astrobaryon.stats import sigma_clip
from astrobaryon.timeseries import LombScargle
from linalg import LinAlgError
from math import isnan


class Point(Struct):
    """A row of the light curve."""

    time: f64  # in days
    mag: f64  # in magnitudes
    err: f64  # in magnitudes


def main() -> (
    Raises[None, OSError | ValueError | KeyError | fits.VerifyError | LinAlgError | RuntimeError]
):
    with fits.open("lc.fits") as hdul:
        data: DataFrame[Point] = hdul["LC"].data
        t = data["time"].copy()
        mag = data["mag"].copy()
        err = data["err"].copy()

    ls = LombScargle(t, mag, err)
    frequency, power = ls.autopower(minimum_frequency=0.05, maximum_frequency=2.0)
    best = frequency[power.argmax()]
    period = (1 / (best / u.day)).to(u.day)
    print(len(frequency), f"{period:.4f}", f"{power.max():.4f}")
    print(f"{ls.false_alarm_probability(power.max()):.3e}")
    print(f"{ls.false_alarm_level(0.01):.4f}")
    phase = (t / period.value) % 1
    model = ls.model(Array.linspace(0, period.value, 5), best)
    print(model.round(4) * u.mag)
    print(ls.model_parameters(best).round(4) * u.mag)
    bins = Array.linspace(0, 1, 6)
    for low, high in zip(bins[:-1], bins[1:]):
        chosen = (phase >= low) & (phase < high)
        print(f"{low:.1f}-{high:.1f} {chosen.sum():3d} {mag[chosen].mean() * u.mag:.4f}")
    residual = mag - ls.model(t, best)
    print(f"{residual.std() * u.mag:.4f}", isnan(sigma_clip(residual, sigma=3)).sum())
    fits.BinTableHDU.from_columns([
        fits.Column(name="frequency", format="D", unit="1/d", array=frequency),
        fits.Column(name="power", format="D", array=power),
    ]).writeto("periodogram.fits", overwrite=True)
```

Both print:

```text
388 3.2041 d 0.9719
9.325e-188
0.0953
[14.2738 14.4989 14.1411 13.916  14.2738] mag
[-0.0117  0.2914  0.0664] mag
0.0-0.2  49 14.3956 mag
0.2-0.4  56 14.4563 mag
0.4-0.6  58 14.1357 mag
0.6-0.8  42 13.9327 mag
0.8-1.0  45 14.1068 mag
0.0348 mag 0
```

| AstroPy | Baryon | Why |
| --- | --- | --- |
| `LombScargle(t, mag, err)` of quantities | The same of plain arrays, the unit put on the results | `LombScargle` takes numbers: the frequencies are in one over the unit of the times ([periodograms](astrobaryon-lombscargle.md)) |
| `sigma_clip(...).mask.sum()` | `isnan(sigma_clip(...)).sum()` | A clipped value is NaN |
| `np.linspace(0, 1, 6)` | `Array.linspace(0, 1, 6)` | The functions NumPy has for arrays belong to `Array` ([arrays](array-functions.md)) |
