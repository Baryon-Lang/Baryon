# Reducing a night of frames, in Python and in Baryon

The [CCD Data Reduction Guide](https://www.astropy.org/ccd-reduction-and-photometry-guide/) of Matt
Craig and Lauren Chambers teaches how to turn a camera's raw frames into pictures whose pixels
measure light, with AstroPy and ccdproc. Its steps were run in Python and in Baryon, and so were the
examples of ccdproc's own documentation (roadmap 4.2.12.4, December 2026, on Linux). Every number
printed is the same. This page shows the guide's two whole reductions side by side, then the lines
that read differently, and what each chapter needs. The functions are described under
[Reducing camera frames](ccdproc.md).

The guide's own frames are large files on another site, so both versions make small ones first, with
a pattern in place of noise. For your own frames leave out `expose` and `exposure`.

Python ran ccdproc 2.5.1, astroscrappy 1.3.0, AstroPy 8.0.3 and NumPy 2.5.5.

## With an overscan

The guide's first example, a camera cooled with liquid nitrogen. Each frame has 48 columns of light
and 8 of overscan, which show the bias, so no bias frames are needed. The darks and the flats are
calibrated and written, then combined from their files without the values far off, and the frame of
a star is calibrated with both.

With Python:

```python
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.io import fits
from astropy.nddata import CCDData
from astropy.stats import mad_std
import ccdproc


def expose(name, kind, seconds, light, k):
    """Writes a made raw frame: 48 columns of light, then 8 of overscan."""
    rows, columns = np.indices((40, 56))
    frame = 1000.0 + (rows * 7 + columns * 13 + k * 29) % 11
    frame[:, :48] += 0.1 * seconds + light * (1.0 - 0.004 * columns[:, :48])
    if kind == "LIGHT":
        frame[20, 30] += 9000.0
    header = fits.Header()
    header["IMAGETYP"] = kind
    header["EXPTIME"] = seconds
    fits.writeto(f"raw/{name}", frame, header, overwrite=True)


def calibrated(name):
    """The raw frame `name` without its overscan."""
    ccd = CCDData.read(f"raw/{name}", unit="adu")
    ccd = ccdproc.subtract_overscan(ccd, overscan=ccd[:, 49:], median=True)
    return ccdproc.trim_image(ccd[:, :48])


def inv_median(a):
    return 1 / np.median(a)


Path("raw").mkdir(exist_ok=True)
Path("reduced").mkdir(exist_ok=True)
for k in range(5):
    expose(f"dark{k}.fits", "DARK", 60.0, 0.0, k)
    expose(f"flat{k}.fits", "FLAT", 60.0, 9000.0 + 500.0 * k, 10 + k)
expose("star.fits", "LIGHT", 60.0, 200.0, 20)

raw = ccdproc.ImageFileCollection("raw")
for name in raw.files_filtered(imagetyp="DARK"):
    calibrated(name).write(f"reduced/{name}", overwrite=True)

reduced = ccdproc.ImageFileCollection("reduced")
dark = ccdproc.combine(
    reduced.files_filtered(imagetyp="DARK", include_path=True),
    method="average",
    sigma_clip=True, sigma_clip_low_thresh=5, sigma_clip_high_thresh=5,
    sigma_clip_func=np.ma.median, sigma_clip_dev_func=mad_std,
    mem_limit=350e6,
)
dark.meta["combined"] = True
dark.write("reduced/combined_dark.fits", overwrite=True)
print(f"dark: {dark.data.mean():.6f} {dark.unit}")

for name in raw.files_filtered(imagetyp="FLAT"):
    ccd = ccdproc.subtract_dark(
        calibrated(name), dark, exposure_time="exptime", exposure_unit=u.second
    )
    ccd.write(f"reduced/{name}", overwrite=True)

reduced.refresh()
flat = ccdproc.combine(
    reduced.files_filtered(imagetyp="FLAT", include_path=True),
    method="average", scale=inv_median,
    sigma_clip=True, sigma_clip_low_thresh=5, sigma_clip_high_thresh=5,
    sigma_clip_func=np.ma.median, sigma_clip_dev_func=mad_std,
    mem_limit=350e6,
)
print(f"flat: {flat.data.min():.6f} to {flat.data.max():.6f}")

for name in raw.files_filtered(imagetyp="LIGHT"):
    ccd = ccdproc.subtract_dark(
        calibrated(name), dark, exposure_time="exptime", exposure_unit=u.second
    )
    ccd = ccdproc.flat_correct(ccd, flat)
    ccd.write(f"reduced/{name}", overwrite=True)
    print(f"{name}: sky {np.median(ccd.data):.6f}, star {ccd.data[20, 30]:.6f}")
    print(ccd.meta["SUBDARK"])
```

With Baryon:

```python
import os
from astrobaryon import units as u
from astrobaryon.nddata import CCDData
import ccdproc
import fits
from stats import median


def expose(
    name: str, kind: str, seconds: f64, light: f64, k: int
) -> Raises[None, OSError | ValueError]:
    """Writes a made raw frame: 48 columns of light, then 8 of overscan."""
    frame: Array[f64, 2] = Array.zeros((40, 56))
    for row in range(40):
        for column in range(56):
            frame[row, column] = 1000.0 + float((row * 7 + column * 13 + k * 29) % 11)
            if column < 48:
                frame[row, column] += 0.1 * seconds + light * (1.0 - 0.004 * float(column))
    if kind == "LIGHT":
        frame[20, 30] += 9000.0
    header = fits.Header()
    header["IMAGETYP"] = kind
    header["EXPTIME"] = seconds
    fits.writeto(f"raw/{name}", frame, header, overwrite=True)


def calibrated(name: str) -> Raises[CCDData, OSError | ValueError | KeyError]:
    """The raw frame `name` without its overscan."""
    ccd = CCDData.read(f"raw/{name}", unit="adu")
    ccd = ccdproc.subtract_overscan(ccd, overscan=ccd[:, 49:], median=True)
    return ccdproc.trim_image(ccd[:, :48])


def inv_median(a: Array[f64, 2]) -> f64:
    return 1 / median(a.flatten())


def files_filtered(folder: str, imagetyp: str) -> Raises[list[str], OSError | KeyError]:
    """The FITS files in `folder` whose card IMAGETYP is `imagetyp`, in order."""
    found: list[str] = []
    for name in sorted(os.listdir(folder)):
        if name.endswith(".fits"):
            kind: str = fits.getheader(f"{folder}/{name}")["IMAGETYP"]
            if kind == imagetyp:
                found.append(name.copy())
    return found


def main() -> Raises[None, OSError | ValueError | KeyError]:
    os.makedirs("raw", exist_ok=True)
    os.makedirs("reduced", exist_ok=True)
    for k in range(5):
        expose(f"dark{k}.fits", "DARK", 60.0, 0.0, k)
        expose(f"flat{k}.fits", "FLAT", 60.0, 9000.0 + 500.0 * float(k), 10 + k)
    expose("star.fits", "LIGHT", 60.0, 200.0, 20)

    for name in files_filtered("raw", "DARK"):
        calibrated(name).write(f"reduced/{name}", overwrite=True)

    dark = ccdproc.combine(
        [f"reduced/{name}" for name in files_filtered("raw", "DARK")],
        method="average",
        sigma_clip=True, sigma_clip_low_thresh=5, sigma_clip_high_thresh=5,
        sigma_clip_func="median", sigma_clip_dev_func="mad_std",
        mem_limit=350e6,
    )
    dark.meta["combined"] = True
    dark.write("reduced/combined_dark.fits", overwrite=True)
    print(f"dark: {dark.data.mean():.6f} {dark.unit}")

    for name in files_filtered("raw", "FLAT"):
        ccd = ccdproc.subtract_dark(calibrated(name), dark, exposure_time="exptime")
        ccd.write(f"reduced/{name}", overwrite=True)

    flat = ccdproc.combine(
        [f"reduced/{name}" for name in files_filtered("raw", "FLAT")],
        method="average", scale=inv_median,
        sigma_clip=True, sigma_clip_low_thresh=5, sigma_clip_high_thresh=5,
        sigma_clip_func="median", sigma_clip_dev_func="mad_std",
        mem_limit=350e6,
    )
    print(f"flat: {flat.data.min():.6f} to {flat.data.max():.6f}")

    for name in files_filtered("raw", "LIGHT"):
        ccd = ccdproc.subtract_dark(calibrated(name), dark, exposure_time="exptime")
        ccd = ccdproc.flat_correct(ccd, flat)
        ccd.write(f"reduced/{name}", overwrite=True)
        print(f"{name}: sky {median(ccd.data.flatten()):.6f}, star {ccd.data[20, 30]:.6f}")
        step: str = ccd.meta["SUBDARK"]
        print(step)
```

Both print:

```text
dark: 5.995000 adu
flat: 0.896228 to 1.104029
star.fits: sky 181.001304, star 9452.592590
ccd=<CCDData>, master=<CCDData>, exposure_time=exptime
```

Only the last line differs in Python: ccdproc's card has `, exposure_unit=s` at its end.

## Without an overscan

The guide's second example, a camera with a thermoelectric cooler. Its bias comes from bias
frames, its darks are scaled to the flats' shorter exposure, and hot pixels are masked by their dark
current. The frame of a star gets an uncertainty for every pixel, and a cosmic ray is removed from
it.

With Python:

```python
import numpy as np
from astropy import units as u
from astropy.nddata import CCDData
import ccdproc


def exposure(seconds, light, k):
    """A made frame in counts: bias, dark current with three hot pixels, and light that falls off
    from the centre."""
    rows, columns = np.indices((60, 80))
    away = (rows - 30.0) ** 2 + (columns - 40.0) ** 2
    image = 300.0 + 0.1 * seconds + light * (1.0 - away / 10000.0)
    image += (rows * 7 + columns * 13 + k * 29) % 11 - 5.0
    for row, column in [(5, 9), (22, 61), (47, 30)]:
        image[row, column] += 40.0 * seconds
    ccd = CCDData(image, unit="adu")
    ccd.meta["exposure"] = seconds
    return ccd


def inv_median(a):
    return 1 / np.median(a)


gain = 1.5 * u.electron / u.adu
bias = ccdproc.combine([exposure(0.0, 0.0, k) for k in range(5)], method="median")
dark = ccdproc.combine(
    [ccdproc.subtract_bias(exposure(90.0, 0.0, 10 + k), bias) for k in range(5)],
    method="median",
)

flats = []
for k in range(5):
    ccd = ccdproc.subtract_bias(exposure(1.5, 9000.0 + 700.0 * k, 20 + k), bias)
    flats.append(ccdproc.subtract_dark(
        ccd, dark, exposure_time="exposure", exposure_unit=u.second, scale=True
    ))
flat = ccdproc.combine(flats, scale=inv_median)

current = ccdproc.gain_correct(dark, gain).divide(90 * u.second)
hot = current.data > 4
bad = ccdproc.ccdmask(flats[0].divide(flats[4]))
print("hot pixels:", hot.sum(), "bad pixels:", bad.sum())

raw = exposure(90.0, 300.0, 30)
for k in range(6):
    raw.data[33 + k // 2, 12 + k] += 900.0
star = ccdproc.create_deviation(raw, gain=gain, readnoise=10 * u.electron)
star = ccdproc.subtract_bias(star, bias)
star = ccdproc.subtract_dark(star, dark, exposure_time="exposure", exposure_unit=u.second)
star = ccdproc.flat_correct(star, flat)
star = ccdproc.gain_correct(star, gain)
star.mask = hot | bad
clean = ccdproc.cosmicray_lacosmic(star, readnoise=10, sigclip=7)
error = clean.uncertainty.array
print(f"before: {star.data[33, 13]:.3f} {star.unit}")
print(f"after: {clean.data[33, 13]:.3f} +- {error[33, 13]:.3f} {clean.unit}")
print("masked:", clean.mask.sum())
```

With Baryon:

```python
from astrobaryon import units as u
from astrobaryon.nddata import CCDData
import ccdproc
from stats import median


def exposure(seconds: f64, light: f64, k: int) -> Raises[CCDData, ValueError]:
    """A made frame in counts: bias, dark current with three hot pixels, and light that falls off
    from the centre."""
    image: Array[f64, 2] = Array.zeros((60, 80))
    for row in range(60):
        for column in range(80):
            away = (float(row) - 30.0) ** 2 + (float(column) - 40.0) ** 2
            image[row, column] = 300.0 + 0.1 * seconds + light * (1.0 - away / 10000.0)
            image[row, column] += float((row * 7 + column * 13 + k * 29) % 11) - 5.0
    for row, column in [(5, 9), (22, 61), (47, 30)]:
        image[row, column] += 40.0 * seconds
    ccd = CCDData(image, unit="adu")
    ccd.meta["exposure"] = seconds
    return ccd


def inv_median(a: Array[f64, 2]) -> f64:
    return 1 / median(a.flatten())


def main() -> Raises[None, OSError | ValueError]:
    gain = 1.5 * u.electron / u.adu
    bias = ccdproc.combine([exposure(0.0, 0.0, k) for k in range(5)], method="median")
    dark = ccdproc.combine(
        [ccdproc.subtract_bias(exposure(90.0, 0.0, 10 + k), bias) for k in range(5)],
        method="median",
    )

    flats: list[CCDData] = []
    for k in range(5):
        ccd = ccdproc.subtract_bias(exposure(1.5, 9000.0 + 700.0 * float(k), 20 + k), bias)
        flats.append(ccdproc.subtract_dark(ccd, dark, exposure_time="exposure", scale=True))
    flat = ccdproc.combine(flats, scale=inv_median)

    current = ccdproc.gain_correct(dark, gain).divide(90.0)  # electrons a second
    hot = current.data > 4.0
    bad = ccdproc.ccdmask(flats[0].divide(flats[4]))
    print("hot pixels:", hot.sum(), "bad pixels:", bad.sum())

    raw = exposure(90.0, 300.0, 30)
    for k in range(6):
        raw.data[33 + k // 2, 12 + k] += 900.0
    star = ccdproc.create_deviation(raw, gain=gain, readnoise=10 * u.electron)
    star = ccdproc.subtract_bias(star, bias)
    star = ccdproc.subtract_dark(star, dark, exposure_time="exposure")
    star = ccdproc.flat_correct(star, flat)
    star = ccdproc.gain_correct(star, gain)
    star.mask = hot | bad
    clean = ccdproc.cosmicray_lacosmic(star, readnoise=10, sigclip=7)
    print(f"before: {star.data[33, 13]:.3f} {star.unit}")
    match clean.uncertainty:
        case None:
            pass
        case spread:
            print(f"after: {clean.data[33, 13]:.3f} +- {spread.array[33, 13]:.3f} {clean.unit}")
    match clean.mask:
        case None:
            pass
        case mask:
            print("masked:", mask.sum())
```

Both print:

```text
hot pixels: 3 bad pixels: 0
before: 1750.035 electron
after: 412.852 +- 47.958 electron
masked: 9
```

The guide's loop over the flats of this example subtracts the scaled dark but no bias, though the
text before it subtracts both from one flat. Both versions above subtract the bias from every flat.

## Finding the files

`ImageFileCollection` is not in 1.0.0. `files_filtered` in the first program does what the guide
uses it for: it lists a folder, reads each file's header and keeps the names whose card matches. In
a real folder some files are damaged, or lack the card. This version tells about them and goes on:

```python
import fits
import os


def files_filtered(folder: str, imagetyp: str) -> Raises[list[str], OSError]:
    """The FITS files in `folder` whose card IMAGETYP is `imagetyp`, in order."""
    found: list[str] = []
    for name in sorted(os.listdir(folder)):
        try:
            kind: str = fits.getheader(f"{folder}/{name}")["IMAGETYP"]
            if kind.lower() == imagetyp.lower():
                found.append(name.copy())
        except OSError as error:
            print("skipped:", name, "-", error.strerror)
        except KeyError:
            print("skipped:", name, "- it has no IMAGETYP")
    return found


def main() -> Raises[None, OSError | ValueError]:
    os.makedirs("night", exist_ok=True)
    for k in range(3):
        header = fits.Header()
        if k > 0:
            header["IMAGETYP"] = "Bias Frame" if k == 1 else "BIAS"
        fits.writeto(f"night/{k}.fits", Array.fill((4, 5), 300.0), header, overwrite=True)
    with open("night/notes.txt", "w") as notes:
        notes.write("clouds after midnight")
    names = files_filtered("night", "bias")
    print(names)
    if len(names) == 0:
        print("there are no bias frames")
```

```text
skipped: 0.fits - it has no IMAGETYP
skipped: notes.txt - the file is not a FITS file: it does not start with SIMPLE
['2.fits']
```

Cameras do not agree on the words: `BIAS`, `Bias Frame` and `bias` all occur, so print the types of
a new camera's files once before you trust a loop. `combine` raises `ValueError` for an empty list.

## Lines that read differently

| In the guide | In Baryon |
| --- | --- |
| `CCDData.read(path, unit="adu")` with a `Path` | `CCDData.read(str(path), unit="adu")`, or keep the names as text |
| `for ccd, name in files.ccds(imagetyp="BIAS", return_fname=True)` | `for name in files_filtered(folder, "BIAS")`, then `CCDData.read` |
| `{ccd.header["exptime"]: ccd for ccd in ...}`, the darks by exposure time | A list of the times and a list of the darks. A `dict` cannot have floats as keys |
| `ccd.header` | `ccd.meta` |
| `exposure_time="exptime", exposure_unit=u.second` | `exposure_time="exptime"` |
| `sigma_clip_func=np.ma.median, sigma_clip_dev_func=mad_std` | `sigma_clip_func="median", sigma_clip_dev_func="mad_std"` |
| `1 / np.median(a)` | `1 / median(a.flatten())`, with `median` from `stats` |
| `dark.multiply(1.5 * u.electron / u.adu).divide(90 * u.second)` | `ccdproc.gain_correct(dark, 1.5 * u.electron / u.adu).divide(90.0)` |
| `mask.astype("uint8")` in a `CCDData`, to keep a mask in a file | Set it as `ccd.mask`: `ccd.write` keeps it in the extension `MASK` |
| `ccd.mask = ccd.mask \| more` | `ccd.mask` may be `None`, so take it out with `match`, as above |

The guide writes `signma_clip_dev_func` in several calls of `combine`. ccdproc does not complain
about the misspelt name and clips by the standard deviation. Baryon refuses to compile it. The
programs above spell it right in both languages.

## The guide's chapters

| Chapter | What it computes | In Baryon |
| --- | --- | --- |
| 1, about CCD images | Made frames, histograms, averages and medians | [`random`](array-functions.md), [`photutils.datasets`](photutils-datasets.md) for stars and noise, [`stats`](statistics.md); its random draws are not seeded, so there are no numbers to compare |
| 2, overscan and bias | Overscan, trimming, combined bias | Both programs above |
| 3, dark current | Dark frames, combined by exposure time | Both programs above |
| 5, flats | Flats calibrated and combined with a scale | Both programs above |
| 6, science frames | All of it applied | Both programs above |
| 7, combining | A sky flat, from frames with their stars set to NaN | [`detect_sources`](photutils-segmentation.md), set the stars' pixels to NaN, then `combine` with `scale`, one over `median(a[isfinite(a)])` |
| 7, aligning | Two empty chapters | [Aligning pictures](image-transforms.md), then [`stack`](image-stacking.md) |
| 8, masks | Hot pixels, `ccdmask`, cosmic rays | The second program above |
| Pictures of the frames | `imshow` with a stretch | [Images on axes](astrobaryon-visualization.md) |
