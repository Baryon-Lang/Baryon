# Cutouts and image containers: `astrobaryon.nddata`

`astrobaryon.nddata` is AstroPy's `astropy.nddata` with AstroPy's names (roadmap 4.2.15.1): its
cutouts, the image containers `NDData` and `CCDData` with their uncertainties
([below](#nddata-and-ccddata)), and its blocks of pixels and data quality flags
([below](#blocks-and-flags)). `Cutout2D` cuts a rectangle out of an image about a position
given in pixels or on the sky, with a size in pixels or angles, and says where the rectangle
lies on the image. With a world coordinate system it carries a copy moved to match, so the
cutout's pixels map to the same places on the sky as the image's.

```python
from astrobaryon.coordinates import SkyCoord
from astrobaryon.nddata import Cutout2D, NoOverlapError, PartialOverlapError
from astrobaryon.units import arcsec, deg
from astrobaryon.wcs import WCS, NoConvergence

# What a cutout raises.
OverlapErrors = ValueError | NoOverlapError | PartialOverlapError


def main() -> Raises[None, OverlapErrors]:
    image: Array[f64, 2] = Array.zeros((8, 10))
    for i in range(8):
        for j in range(10):
            image[i, j] = float(10 * i + j)
    cutout = Cutout2D(image, (2.0, 6.0), (3, 4))
    print(cutout.data)
    print(cutout.bbox_original, cutout.origin_original)
    print(cutout.to_original_position((1.0, 1.0)), cutout.to_cutout_position((3.0, 7.0)))
    edge = Cutout2D(image, (9.2, 0.3), 3, mode="partial", fill_value=-1.0)
    print(edge.data)
    try:
        Cutout2D(image, (25.0, 0.0), 3)
    except NoOverlapError as error:
        print(error.message)
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([5.5, 4.5])
    w.wcs.crval = Array([150.0, 2.0])
    w.wcs.cdelt = Array([-0.5 / 3600.0, 0.5 / 3600.0])
    try:
        sky = Cutout2D(image, SkyCoord(150.0 * deg, 2.0 * deg), 2.0 * arcsec, wcs=w)
        x, y = sky.input_position_cutout
        print(sky.shape, f"({x:.6f}, {y:.6f})")
        wide = Cutout2D(image, (4.5, 3.5), (1.0 * arcsec, 3.0 * arcsec), wcs=w)
        print(wide.shape)
        moved = sky.wcs
        if moved is not None:
            print(moved.wcs.crpix)
    except NoConvergence:
        print("no convergence")
```

It prints, as AstroPy does:

```text
[[50. 51. 52. 53.]
 [60. 61. 62. 63.]
 [70. 71. 72. 73.]]
((5, 7), (0, 3)) (0, 5)
(1.0, 6.0) (3.0, 2.0)
[[-1. -1. -1.]
 [ 8.  9. -1.]
 [18. 19. -1.]]
Arrays do not overlap.
(4, 4) (1.500000, 1.500000)
(2, 6)
[2.5 2.5]
```

Pixel `(x, y)` is column `x` and row `y`, so the first cutout, 3 rows by 4 columns about
`(2, 6)`, holds rows 5 to 7 and columns 0 to 3. The second leaves the image at its top right;
in `"partial"` mode it keeps its 3 by 3 shape, with `fill_value` outside. The third is off the
image, which is `NoOverlapError`. The fourth is 2 arcseconds on a side, 4 pixels at half an
arcsecond each, about the reference point of the sky, and its system's reference pixel moves from
`(5.5, 4.5)` to `(2.5, 2.5)` with it. The last is 1 arcsecond high and 3 wide.

## Cutout2D

`Cutout2D(data, position, size, wcs=None, mode="trim", fill_value=nan, copy=False)`:

- `position` is `(x, y)` in pixels, or a `SkyCoord`, placed through `wcs` with its distortion.
- `size` is `(rows, columns)` or one number for a square: whole pixels, numbers of pixels,
  which are rounded half to even, or angles, such as `2.0 * arcsec`, which become pixels through
  `wcs`'s pixel scales. A pair may be in any units of angle, `(1.0 * arcmin, 30.0 * arcsec)`; one
  held in a variable is in degrees, `size: tuple[Quantity[deg], Quantity[deg]] = (1.0 * arcmin,
  30.0 * arcsec)`.
- `mode` is `"trim"`, which cuts a cutout that leaves the image to the image, `"partial"`, which
  keeps its shape and puts `fill_value` outside the image, or `"strict"`, which raises unless it
  lies wholly inside.

A cutout's first pixel on an axis is `ceil(p - n / 2)` for a side of `n` pixels about `p`, so
an odd side is centred on the pixel nearest the position and an even side starts half a pixel
before it, as AstroPy rounds it. AstroPy divides the rows' angle by the first axis's pixel scale
and the columns' by the second's, the reverse of the image's axes; the same is done here, so the
two agree when a system's pixels are not square.

| Attribute | Holds |
| --- | --- |
| `data`, `shape` | The cutout and its shape, `(rows, columns)` |
| `wcs` | A copy of the system with `crpix`, and the distortion's, moved by the cutout's origin, and `pixel_shape` the cutout's; None without one |
| `shape_input` | The shape asked for, in pixels |
| `input_position_original`, `input_position_cutout` | The position, `(x, y)`, on the image and in the cutout |
| `position_original`, `position_cutout` | The same, rounded half up to whole pixels |
| `origin_original`, `origin_cutout` | The first overlapping pixel, `(x, y)`, on the image and in the cutout |
| `center_original`, `center_cutout` | The centre of the overlapping pixels, `(x, y)` |
| `bbox_original`, `bbox_cutout` | The overlapping pixels as `((ymin, ymax), (xmin, xmax))`, both ends included |
| `xmin_original`, `xmax_original`, `ymin_original`, `ymax_original` | The ends of `bbox_original` one at a time |
| `xmin_cutout`, `xmax_cutout`, `ymin_cutout`, `ymax_cutout` | The ends of `bbox_cutout` |
| `slices_original`, `slices_cutout` | The overlapping rows and columns, as an `ObjectSlice` |

`cutout.to_original_position((x, y))` maps a cutout position to the image, and
`to_cutout_position` back. `overlap_slices(large_shape, small_shape, position, mode="partial")`
and `extract_array(array, shape, position, mode="partial", fill_value=nan)` are the steps
under `Cutout2D`, with `position` as `(y, x)`, as AstroPy has them.

Errors are AstroPy's, with its messages:

| Error | Raised for |
| --- | --- |
| `NoOverlapError` | A cutout that lies wholly off the image: `Arrays do not overlap.` |
| `PartialOverlapError` | A cutout partly off the image in `"strict"` mode: `Arrays overlap only partially.` |
| `ValueError` | No `wcs` for a sky position or an angle, an unknown mode, a position that is not finite, and a size that is NaN, infinite or too large (AstroPy raises `OverflowError` for the last two) |
| `NoConvergence` | A sky position the distortion cannot place |

The two overlap errors are kinds of `ValueError` in AstroPy. Baryon has no errors within errors, so
`except ValueError` does not catch them: name them, as `except (NoOverlapError,
PartialOverlapError):` to skip a star at the edge, and list them in `Raises`, as the example does
once under a name of its own. `Cutout2D`, `overlap_slices`, `extract_array`, `add_array` and
Photutils' `CutoutImage` all declare the three. A negative side gives a cutout with no pixels, or
`ValueError` in `"partial"` mode, as in AstroPy.

### Cost

A cutout copies its pixels, `O(rows * columns)`, and nothing more; with a `wcs`, one copy of
the system's keywords.

## NDData and CCDData

`NDData` holds an image with what describes it: its pixels, their uncertainty, a mask of the
pixels to leave out, their unit, a world coordinate system and the cards of `meta`. `CCDData`
holds the same, with a unit it must have, and reads and writes FITS files as AstroPy does.

```python
from astrobaryon.nddata import CCDData, NDData, StdDevUncertainty
import fits


def main() -> Raises[None, OSError | ValueError | KeyError]:
    image: Array[f64, 2] = Array.ones((2, 3)) * 100.0
    flux = NDData(image, unit="erg/s/cm2")
    print(flux.unit)
    meta = fits.Header()
    meta["EXPTIME"] = (30.0, "seconds")
    ccd = CCDData(image, StdDevUncertainty(image * 0.1), image > 150.0, None, meta, unit="adu")
    ccd.meta["FILTER"] = ("r", "the filter used")
    ccd.write("frame.fits", overwrite=True)
    again = CCDData.read("frame.fits")
    print(again.unit, "FILTER" in again.meta, again.meta.keys())
    spread = again.uncertainty
    if spread is not None:
        print(spread.uncertainty_type, spread.unit, spread.array[0, 0])
```

```text
erg / (s cm2)
adu True ['SIMPLE', 'BITPIX', 'NAXIS', 'NAXIS1', 'NAXIS2', 'EXTEND', 'EXPTIME', 'FILTER', 'BUNIT']
std adu 10.0
```

`NDData(data, uncertainty=None, mask=None, wcs=None, meta=None, unit=None)` and
`CCDData(data, uncertainty=None, mask=None, wcs=None, meta=None, *, unit)` take the image as an
`Array[f64, 2]`, a mask as an `Array[bool, 2]` of its shape, a `WCS` from `astrobaryon.wcs` and a
`fits.Header`. The attributes have the same names, and `shape` is the image's.

### Units are text

A unit is text in AstroPy's spelling, as the chief designer chose on card 204: `"adu"`,
`"electron / s"`, `"erg/s/cm2"`. It is read as AstroPy's `Unit(text)` reads it and kept as
AstroPy's `str(unit)` writes it, so `"erg/s/cm2"` and `"erg s-1 cm-2"` are both kept as
`"erg / (s cm2)"`, and two units are the same when their texts are. As in AstroPy, a product that
is exactly 1 leaves the unit it multiplies as it is: `"beam.s.Hz"` is kept as `"beam"`, and
`"s.Hz"` alone as `"Hz s"`. Every name in AstroPy's unit
registry is known, from a table generated from AstroPy itself; products are written with spaces,
`*` or `.`, powers as `m2`, `s-1`, `m**2`, `m^2` or `m(1/2)`, and a number may come first,
`10**-17 erg/s/cm2/Angstrom` or `.5 m`. A unit AstroPy does not know raises its `ValueError`, and
so does text its grammar refuses, such as `0 m`, `(m / s)` or `1/m/s`, and a power past the
largest `f64`, `10**400 m`:

```text
'counts' did not parse as unit: At col 0, counts is not a valid unit.  If this is meant ...
```

A power is a fraction whose numerator and denominator are at most 2,147,483,647, so that adding
and multiplying powers stays exact; a larger one, written or reached by a product, a power or a
variance's square, raises `ValueError`. A decimal power must be a fraction with a denominator up
to 100, `m(0.5)` or `m(0.3333333333333333)`; another, `m(0.123456)`, raises `ValueError`.

### Uncertainties

`StdDevUncertainty(array, unit=None)`, `VarianceUncertainty(array, unit=None)` and
`InverseVariance(array, unit=None)` make an `Uncertainty`: its `array`, its `unit` and its
`uncertainty_type`, AstroPy's `"std"`, `"var"` or `"ivar"`. On an image with a unit, an
uncertainty without one takes the unit the image gives it: the same unit, its square, or one over
its square, `adu`, `adu2` or `1 / adu2`. One with a unit must have that one, or the container
raises AstroPy's `ValueError`, `Unit s of uncertainty incompatible with unit adu of data`.

`uncertainty.represent_as(VarianceUncertainty)` gives the same uncertainty as another of the three
kinds, its unit with it: a standard deviation in `adu` becomes a variance in `adu2`.

`UnknownUncertainty(array, unit=None)`, of the type `"unknown"`, holds numbers whose meaning
AstroBaryon does not know, such as a quality from 0 to 1. An image carries it and a slice cuts it,
but arithmetic, `represent_as` and writing a file raise `ValueError`, since there is no rule for
it; `propagate_uncertainties=False` keeps it as it is and `None` leaves it out.

### Arithmetic

`ccd.add(operand)`, `subtract`, `multiply` and `divide` are AstroPy's: each makes a new `CCDData`
from this image and another, an array or a number, with the unit, the uncertainty and the mask
worked out along with the pixels. A camera frame less its bias, over its flat field, times the
gain, per second of exposure:

```python
from astrobaryon.nddata import CCDData, StdDevUncertainty


def main() -> Raises[None, ValueError]:
    raw: Array[f64, 2] = Array([[1100.0, 1400.0], [2300.0, 900.0]])
    bias: Array[f64, 2] = Array([[100.0, 100.0], [100.0, 100.0]])
    flat: Array[f64, 2] = Array([[1.0, 0.8], [1.1, 0.5]])
    frame = CCDData(raw, StdDevUncertainty(raw * 0.03), raw > 2000.0, unit="adu")
    offset = CCDData(bias, StdDevUncertainty(bias * 0.04), unit="adu")
    response = CCDData(flat, StdDevUncertainty(flat * 0.01), unit="")
    gain = CCDData(Array([[1.5]]), unit="electron/adu")
    science = frame.subtract(offset).divide(response).multiply(gain).divide(30.0)
    print(science.unit)
    print(science.data)
    spread = science.uncertainty
    if spread is not None:
        print(spread.uncertainty_type, spread.unit)
        print(spread.array)
```

It prints what AstroPy does:

```text
electron
[[ 50.    81.25]
 [100.    80.  ]]
std electron
[[1.7356555  2.75921751]
 [3.29694324 2.84429253]]
```

| Part of the result | Is |
| --- | --- |
| `unit` | For `add` and `subtract` the unit of this image, to which the other image is converted, `mJy` to `Jy`; for `multiply` and `divide` their product or quotient, `"electron / s"`. An array or a number has no unit, so it can be added only to an image with `unit=""` |
| `uncertainty` | Both images' uncertainties carried to first order, below, of the kind they have |
| `mask` | True where either image's is |
| `wcs` | This image's, or the operand's when this one has none |
| `meta` | Empty, or with `handle_meta="first_found"` this image's cards, or the operand's when this one has none |

An image of one row, one column or one pixel is repeated over the other, as NumPy broadcasts, so
an overscan column of shape `(rows, 1)` can be subtracted from a frame.

With `A` and `B` the pixels, `sA` and `sB` their standard deviations and `rho` the
`uncertainty_correlation`, from -1 to 1 and 0 by default, the variance of the result is

| Operation | Variance |
| --- | --- |
| `A + B` | `sA**2 + sB**2 + 2 * rho * sA * sB` |
| `A - B` | `sA**2 + sB**2 - 2 * rho * sA * sB` |
| `A * B` | `(B * sA)**2 + (A * sB)**2 + 2 * rho * sA * sB * A * B` |
| `A / B` | `((B * sA)**2 + (A * sB)**2 - 2 * rho * sA * sB * A * B) / B**4` |

An image without an uncertainty counts as exact. First order means that the errors are small next
to the pixels: where `B` is a few `sB` from 0, a quotient's uncertainty is not to be trusted. Two
images made from the same frame have errors that are not independent, and the formulas do not
know it: `ccd.subtract(ccd)` is 0 with the uncertainty of a difference of two separate exposures
unless `uncertainty_correlation=1.0` says otherwise.

`propagate_uncertainties=False` keeps the first uncertainty found as it is, in the unit of the
result, and `None` leaves it out. A sum or a difference of images whose units are of two kinds, such
as `adu` and `electron`, two kinds of uncertainty, and shapes that do not broadcast raise
`ValueError`.

### Images without a unit

`NDDataRef(data, uncertainty=None, mask=None, wcs=None, meta=None, unit=None)` does the arithmetic
and the slices of a `CCDData` for an image that may have no unit (roadmap 4.2.15.9). An image
without one counts as plain numbers: a product with one in `adu` is in `adu`, and a sum with it
raises `ValueError`.

```python
from astrobaryon.nddata import NDDataRef, StdDevUncertainty, VarianceUncertainty


def main() -> Raises[None, ValueError]:
    counts: Array[f64, 2] = Array([[900.0, 400.0], [100.0, 2500.0]])
    image = NDDataRef(counts, StdDevUncertainty(Array([[30.0, 20.0], [10.0, 50.0]])))
    ratio = image.divide(100.0)
    print(ratio.data)
    print(ratio.unit is None, ratio.shape)
    rate = image.divide(NDDataRef(Array([[50.0]]), unit="s"))
    print(rate.unit)
    spread = rate.uncertainty
    if spread is not None:
        variance = spread.represent_as(VarianceUncertainty)
        print(variance.uncertainty_type, variance.array)
```

```text
[[ 9.  4.]
 [ 1. 25.]]
True (2, 2)
1 / s
var [[0.36 0.16]
 [0.04 1.  ]]
```

It has no `read` or `write`, as AstroPy's has none: make a `CCDData` of its parts for a file.
Photometry takes an `NDData` or a `CCDData`.

### Slices

`ccd[10:50, 20:]` is the frame's rows 10 to 49 and its columns from 20 on, a `CCDData` with the
pixels, the uncertainty and the mask there, all the cards, and the world coordinate system moved so
that every pixel keeps its place on the sky:

```python
from astrobaryon.nddata import CCDData


def main() -> Raises[None, ValueError]:
    ccd = CCDData(Array.fill((4, 6), 300.0), unit="adu")
    overscan = ccd[:, 4:]
    overscan.data[0, 0] = 7.0
    print(overscan.shape, overscan.unit, ccd.data[0, 4])
```

```text
(4, 2) adu 300.0
```

**It is a copy**: writing to the part never changes the frame, where AstroPy's slice shares its
pixels and the example would end with 7.0. To change a part of a frame, write to its pixels,
`ccd.data[:, 4:] = 0.0`. Both a range of rows and one of columns are given, `ccd[10:50, :]`. A range
past the frame's edge ends the program, as an array's does. A step other than 1, `ccd[::2, ::2]`,
raises `ValueError` when the frame has a world coordinate system.

### Reading and writing FITS files

`ccd.write(filename, hdu_mask="MASK", hdu_uncertainty="UNCERT", overwrite=False, *,
key_uncertainty_type="UTYPE")` writes what AstroPy's `CCDData.write` writes, byte for byte: the
image as the primary HDU with `meta`'s cards, `BUNIT` (left out for the plain number, `unit=""`)
and the world coordinate system's cards from `to_header(relax=True)`; the mask as bytes in the
extension `MASK`; and the uncertainty in `UNCERT`, after a `UTYPE` card naming its kind. A name
of None or `""` leaves its part out. A world coordinate system's cards carry AstroBaryon's own
comments ([card 203](astrobaryon-wcs.md#writing-a-header)), so with one the file differs from
AstroPy's in those comments, and in the spaces that pad the text of the `CUNIT` and `RADESYS`
cards, `'deg     '` for AstroPy's `'deg'`, which every FITS reader drops.

`CCDData.read(filename, hdu=0, unit=None, hdu_uncertainty="UNCERT", hdu_mask="MASK", *,
key_uncertainty_type="UTYPE")` reads such a file as AstroPy's `CCDData.read` does: the unit
`unit`, or else `BUNIT`, with AstroPy's corrections of `ADU`, `ELECTRONS/S`, `ELECTRONS` and
`electrons`; the uncertainty and the mask from their extensions, a mask of any number type, true
where it is not 0; and the world coordinate system, whose cards it takes out of `meta`. With
`hdu=0` and no image in the primary HDU, it reads the first image extension, with the primary
HDU's cards that it lacks after its own. When two extensions have the same name, the first is
read. `hdu` may be a name, `CCDData.read("hst.fits", hdu="SCI")`, which raises `KeyError` when
the file has no such HDU. A blank `BUNIT` is a plain number, `unit=""`; a `BUNIT` that is not a
unit, or no unit at all, raises AstroPy's `ValueError`.

A world coordinate system that `astrobaryon.wcs` does not build yet, such as a conic
projection, does not stop the read: `wcs` is None and its cards stay in `meta`. So does a
file with no such system give None. To tell them apart, look for `CTYPE1` in `meta`, which is there
only when the file has a system that was not read. `WCS(fits.getheader(filename))` maps no points
for one, and its `ValueError` says what is not built.

Taking the mask, the uncertainty or the world coordinate system out of a container moves the
container, `spread = again.uncertainty` above. To keep both, look at the attribute where it is and
copy what is there, `match again.uncertainty:` with `case None:` and `case value:`, and
`spread = value.copy()` in the second.

### The header and the HDUs

`ccd.header` gives the cards of `ccd.meta`, as AstroPy's does, and `ccd.to_hdu()` the HDUs that
`write` writes, as a [`fits.HDUList`](data-files.md#writing-a-file-of-several-hdus): add a card or
another image, then write them (roadmap 4.2.19.30).

```python
from astrobaryon.nddata import CCDData, StdDevUncertainty
import fits


def main() -> Raises[None, KeyError | OSError | ValueError | fits.VerifyError]:
    image: Array[f64, 2] = Array.ones((2, 3)) * 100.0
    ccd = CCDData(image, StdDevUncertainty(image * 0.1), unit="adu")
    ccd.meta["EXPTIME"] = (30.0, "seconds")
    exposure: float = ccd.header["EXPTIME"]
    print(exposure, ccd.header.comments["EXPTIME"], "FILTER" in ccd.header, ccd.size)
    hdul = ccd.to_hdu()
    hdul[0].header["OBSERVER"] = "Hubble"
    hdul.append(fits.ImageHDU(image * 0.5, name="FLAT"))
    hdul.writeto("night.fits", overwrite=True)
    flat = CCDData.read("night.fits", hdu="FLAT", unit="adu")
    print([hdu.name for hdu in hdul], flat.data[0, 0])
```

```text
30.0 seconds False 6
['PRIMARY', 'UNCERT', 'FLAT'] 50.0
```

- **`ccd.header` is to read.** Each use copies the cards, so a change to it would be lost, and
  `ccd.header["FILTER"] = "r"` is a compile error that says to change `ccd.meta`. In a loop of many
  reads use `ccd.meta`, which copies nothing.
- **`ccd.to_hdu(hdu_mask="MASK", hdu_uncertainty="UNCERT", *, wcs_relax=True,
  key_uncertainty_type="UTYPE", as_image_hdu=False)`** copies the pixels into new HDUs. A name of
  None or `""` leaves its part out; `key_uncertainty_type` names the card that holds the
  uncertainty's kind; and with `as_image_hdu=True` the image is an extension, to follow a primary
  HDU of your own: `hdul.insert(0, fits.PrimaryHDU())`.
- **`ccd.shape`, `ccd.size` and `ccd.ndim`** are the image's shape, its number of pixels and its
  number of axes.

### Cost

Each container holds its own copy of the image and the mask; the uncertainty, the world
coordinate system and the cards are moved in. A unit's text is read once, when the container
is made, in about 2 µs; a name that is not among the fifty met most is looked for in a table of
36,000 characters, 10 to 20 µs more. `write` builds the whole
file in memory, the size of its images, and writes it in one call: a 2048 by 2048 image with an
uncertainty and a mask, 71 MB, takes 0.05 s, where
AstroPy takes 0.04 s. `read` takes 0.03 s for it on one core and 0.02 on four, AstroPy 0.02. Arithmetic makes one new
array each for the pixels, the uncertainty and the mask, and works the uncertainty out on every
core: 0.02 s for a 2048 by 2048 image over a flat, both with uncertainties, on four.

## Blocks and flags

`block_reduce` makes an image smaller by adding up blocks of pixels, as a camera bins them, and
`block_replicate` makes one larger. A data quality image holds, in each pixel, the sum of a power
of two for each thing wrong with it; `bitfield_to_boolean_mask` turns it into a mask (roadmap
4.2.15.6).

```python
from astrobaryon.nddata import (
    bitfield_to_boolean_mask, block_reduce, block_replicate, interpret_bit_flags,
)


def brightest(block: Array[f64, 1]) -> f64:
    """The largest value of a block."""
    return block.max()


def main() -> Raises[None, ValueError | KeyError]:
    image = Array.linspace(0.0, 15.0, 16).reshape((4, 4)).copy()
    print(block_reduce(image, 2))
    print(block_reduce(image, (1, 4), brightest))
    print(block_replicate(block_reduce(image, 4), 2))
    names = {"CR": 1, "CLOUDY": 4, "RAINY": 8}
    print(interpret_bit_flags("CR,RAINY", flag_name_map=names))
    quality = Array([[0, 1, 4], [8, 5, 0]])
    print(bitfield_to_boolean_mask(quality))
    print(bitfield_to_boolean_mask(quality, "CLOUDY", flag_name_map=names))
```

It prints, as AstroPy does:

```text
[[10. 18.]
 [42. 50.]]
[[ 3.]
 [ 7.]
 [11.]
 [15.]]
[[30. 30.]
 [30. 30.]]
9
[[False  True  True]
 [ True  True False]]
[[False  True False]
 [ True  True False]]
```

| Name | What it does |
| --- | --- |
| `block_reduce(data, block_size)`, `block_reduce(data, block_size, func)` | The sum of each block of an image or a line, or `func` of its pixels, one array filled anew for each block; rows and columns past the last whole block are left out. `block_size` is a side in pixels, or `(rows, columns)` |
| `block_replicate(data, block_size, conserve_sum=True)` | Each pixel repeated over a block, and divided by the block's number of pixels, so the total stays the same, unless `conserve_sum=False` |
| `reshape_as_blocks(data, block_size)` | The image as a four-dimensional array: `[i, j, k, l]` is row `k`, column `l` of block `(i, j)`. The block must divide the image evenly |
| `add_array(array_large, array_small, position)` | Adds the small image to the large one in place, centred at `position` as `(y, x)`; what falls outside is left out |
| `subpixel_indices(position, subsampling)` | Which of the `subsampling` equal parts of its pixel each position falls in |
| `interpret_bit_flags(bit_flags, flip_bits=None, *, flag_name_map=None)` | One bit mask from a number, a list of flags, a list of names, or text such as `"4,8"`, `"CR+RAINY"` or `"~(1\|4)"`, where `~` turns every bit over; None for `""` and `"None"` |
| `bitfield_to_boolean_mask(bitfield, ignore_flags=0, flip_bits=None, good_mask_value=False, *, flag_name_map=None)` | True where a pixel holds a flag that `ignore_flags` does not list. `ignore_flags` takes what `interpret_bit_flags` takes but a list of names, and None ignores every flag; `good_mask_value=True` marks the good pixels instead |
| `fits_ccddata_reader(filename, ...)`, `fits_ccddata_writer(ccd_data, filename, ...)` | `CCDData.read` and `CCDData.write` as functions |

`func` gets each block's pixels as one line, row after row, and returns one number. The sums are
added in NumPy's order, so they have AstroPy's bits.

The names of flags are a `dict[str, int]`, passed by name. Flags are 64-bit integers: read a data
quality image as an `Array[i64, 2]`, or convert it with `.astype(i64)`. Text takes no
`flip_bits=`, since a `~` does its work.

Errors are AstroPy's `ValueError` messages: a block side below 1, a block that does not divide the
image, a small array larger than the large one, a flag that is not a power of two, and
text that is not a list of flags. A name the map does not hold raises `KeyError`. A flag given
twice counts once, with AstroPy's warning. A small array off the large one is `NoOverlapError`. Each function makes one pass over its image.

### Flags by name

`FlagCollection` keeps an array for each kind of flag instead, each under its name and all of the
image's shape (roadmap 4.2.15.10):

```python
from astrobaryon.nddata import FlagCollection


def main() -> Raises[None, ValueError]:
    flags = FlagCollection(shape=(2, 3))
    flags["saturated"] = Array([[False, True, False], [False, False, False]])
    flags["cosmic"] = Array([[True, True, False], [False, False, True]])
    print(len(flags), "cosmic" in flags, flags.shape)
    print(flags["saturated"] | flags["cosmic"])
    for name in flags.keys():
        print(name, flags[name].sum())
    try:
        flags["line"] = Array([[False, True]])
    except ValueError as error:
        print(error)
```

```text
2 True (2, 3)
[[ True  True False]
 [False False  True]]
saturated 1
cosmic 3
flags array shape (1, 2) does not match data shape (2, 3)
```

The arrays are true or false, or of the type the collection is declared with:
`grades: FlagCollection[i64] = FlagCollection(shape=(2, 3))`. It copies each array it is given.
`flags["cosmic"]` can be changed in place, `flags.get(name)` gives a copy or `None`, and
`del flags[name]` removes one. An array of another shape is AstroPy's `ValueError`.

## Covariance

Smoothing or rebinning mixes neighbouring pixels, so their errors go up and down together, and a
variance for each pixel no longer says how sure a sum of them is. `Covariance` holds the covariance
of each pair of values (roadmap 4.2.15.11):

```python
from astrobaryon.nddata import Covariance


def main() -> Raises[None, ValueError]:
    # Six pixels with independent errors, each new value the mean of three neighbours.
    weights: Array[f64, 2] = Array.zeros((4, 6))
    for i in range(4):
        weights[i, i : i + 3] = 1.0 / 3.0
    cov = Covariance.from_matrix_multiplication(weights, Array.ones(6), unit="adu2")
    print(cov.to_dense(correlation=True))
    print(cov.variance.sum(), cov.to_dense().sum())
    print(cov.nnz, cov.stored_nnz, cov.unit)
```

```text
[[1.         0.66666667 0.33333333 0.        ]
 [0.66666667 1.         0.66666667 0.33333333]
 [0.33333333 0.66666667 1.         0.66666667]
 [0.         0.33333333 0.66666667 1.        ]]
1.3333333333333333 3.1111111111111107
14 9 adu2
```

The variances alone would give the sum of the four new values a variance of 1.33; with the
covariances it is 3.11, so its error is 1.5 times as large.

| Name | What it does |
| --- | --- |
| `Covariance(array, data_shape=None, assume_symmetric=False, unit=None)` | The square matrix `array`. For an image, `data_shape` is its shape, and value `k` its pixel `k`, counted row by row |
| `Covariance.from_matrix_multiplication(T, covar)` | The covariance of `T @ x`, for values `x` with the covariance matrix `covar`, or with the variances `covar` and independent |
| `Covariance.from_variance(variance)` | Independent values |
| `Covariance.from_samples(samples)` | From many draws, `samples[i, k]` the value `i` of draw `k` |
| `Covariance.from_array(covar, cov_tol=None, rho_tol=None)` | `covar` without its small covariances, or small correlations |
| `cov.variance`, `cov.shape`, `cov.unit`, `cov.data_shape` | The diagonal, the matrix's shape, the unit and the image's shape |
| `cov.nnz`, `cov.stored_nnz` | How many elements are not 0, and how many of them are kept |
| `cov.to_dense(correlation=False)` | The whole matrix, or the correlations |
| `cov.find(correlation=False)`, `cov.coordinate_data()` | The rows, columns and values of the elements that are not 0: all, or the upper triangle's |
| `cov.apply_new_variance(var)` | The same correlations with other variances |
| `cov.data_index_map`, `cov.match_to_data_slice(places)` | The place of each pixel in the matrix, and the covariance of a part: `cov.match_to_data_slice(cov.data_index_map[:, 1])` |
| `cov.covariance_to_data_indices(i, j)`, `cov.data_to_covariance_indices(i, j)` | From an element to its two pixels, and back |
| `Covariance.to_correlation(cov)`, `Covariance.revert_correlation(var, rho)` | From a matrix to its variances and correlations, and back |

Every `from_` function takes `data_shape=` and `unit=` too. Only the elements of the upper triangle
that are not 0 are kept, so the memory grows with those; `to_dense` makes the whole matrix, and
`from_matrix_multiplication` an array of the old values by the new ones on the way. A matrix that
is not symmetric gives an `AstropyUserWarning` and its upper triangle counts, unless
`assume_symmetric=True`.

## For AstroPy users

| AstroPy | AstroBaryon | Differences |
| --- | --- | --- |
| `from astropy.nddata import Cutout2D` | `from astrobaryon.nddata import Cutout2D` | None |
| `Cutout2D(data, ..., wcs=WCS(header, hdul))` of a Hubble image with [lookup tables](astrobaryon-wcs.md#lookup-tables) | The same, with other numbers | The cutout's pixels keep the positions they had in the image. AstroPy leaves the tables where they were, so its cutout's positions are off by up to twice the tables' largest shift: 0.15 pixels in AstroPy's sample image, whose shifts reach 0.073 |
| `Cutout2D(data, ...)` with `copy=False` | The same | The cutout is always a copy: writing to it does not change the image |
| `size=(3, 4.5)`, a list or an array | `(3, 4)`, `(3.0, 4.5)` or `3.5` | Whole numbers or floats, not mixed |
| `size=[2, 3] * u.arcsec`, a pixel quantity | Two angles, or numbers of pixels | One quantity of two angles and `u.pixel` are not built |
| `slices_original` | An `ObjectSlice` | A struct of the row and column starts and stops, not a tuple of slices |
| `except ValueError` around a cutout | `except (ValueError, NoOverlapError, PartialOverlapError)` | The overlap errors are not kinds of `ValueError` |
| `limit_rounding_method=` | Not built | Always `ceil`, AstroPy's default |
| `data` an `NDData` or a lazily read FITS section | Not built | An array of floats; give its `wcs` |
| `plot_on_original` | Not built | Draw a rectangle from `bbox_original` with byplot |
| `extract_array(..., return_position=True)` | Not built | `Cutout2D.input_position_cutout` gives the position |
| `NDData(data, ...)` of any shape and type, `copy=False` | An `Array[f64, 2]`, always copied | Other shapes, other element types and sharing the array are not built |
| `unit=u.adu`, `unit="adu"` | The same | Kept as AstroPy's `str(unit)`; compared as text, so `km` and `m` are different units |
| `CCDData(data)` with no unit | A compile error | AstroPy raises `ValueError` when the program runs |
| `StdDevUncertainty` and the others as classes | Functions that make one `Uncertainty` | No `isinstance`; `uncertainty_type` tells them apart |
| An uncertainty in a unit convertible to the image's, `km` on `m` | `ValueError` | Its unit must be the one the image gives it (card 204) |
| An uncertainty of another shape | `ValueError`, `dimensions of uncertainty ... do not match` | AstroPy lets it through |
| `Unit(text)` suggesting a near name | Never suggests | The rest of the message is AstroPy's; `mag(AB)` is read, `sqrt(m)` is not |
| `m**2147483648`, `m(0.123456)` | `ValueError` | A power's parts are at most 2,147,483,647, and a decimal power is a fraction with a denominator up to 100 |
| `ccd.header["FILTER"] = "r"` | `ccd.meta["FILTER"] = "r"` | `ccd.header` is to read; the compiler names the line |
| `CCDData.read(name, hdu=("SCI", 2))` | Not built | Give the HDU's number, or its name for the first of a name |
| `ccd.write(name, as_image_hdu=True)` | `to_hdu(as_image_hdu=True)`, then `insert(0, fits.PrimaryHDU())` and `writeto` | |
| `flags`, `psf`, `hdu_flags`, `hdu_psf` | Not built | They wait for 4.2.15 |
| `CCDData.read` of an image with a projection not built yet gives its `wcs` | `wcs` is None | The cards stay in `meta`, `CTYPE1` among them; AstroPy takes them out |
| `CCDData.read` of an image with a `wcs` takes its auxiliary cards out of `meta` | They stay in `meta` | Every auxiliary card of the system, among them `WCSNAME`, `CNAMEi`, `CRDERi`, `CSYERi`, `RESTFRQ`, `RESTWAV`, `SPECSYS`, `VELOSYS`, `ZSOURCE`, `TIMESYS`, `DATEREF`, `MJDREFI`, `MJDREFF`, `DATE-BEG`, `DATE-AVG`, `DATE-END`, `MJD-BEG`, `MJD-AVG`, `MJD-END`, `TSTART`, `TSTOP`, `XPOSURE`, `TELAPSE`, `BEPOCH`, `JEPOCH` and `OBSGEO-X`, `-Y` and `-Z`; positions are the same |
| `CCDData.read` takes a whole `MJDREF` out of `meta`, and `write` writes the reference time its `wcs` holds | An `MJDREF` other than 0, or a 0 beside `MJDREFI`, `MJDREFF` or `DATEREF`, stays in `meta`, and `write` writes `meta`'s cards | A `WCS` does not hold the reference time; `write` adds AstroPy's `MJDREF` of 0 only when `meta` has no `MJDREF`, `MJDREFI`, `MJDREFF` or `DATEREF` |
| `CCDData.read` takes `BSCALE`, `BZERO` and `BLANK` out of `meta` when the image is scaled, holds signed bytes, or holds unsigned integers with a `BLANK`; it keeps them for other unsigned integers, and `BLANK` for an integer image without `BSCALE` and `BZERO` | They stay in `meta` whenever the file has them | They say how the file stored the pixels, which are scaled already, with NaN for a missing one; `write` leaves them out, so the values are the same after another read. AstroPy's `write` puts a `BLANK` it kept in an image of floats, where the FITS standard forbids it |
| `ccd.add(other, propagate_uncertainties=False)` where `other` alone has an uncertainty, in another unit | Its numbers are converted | AstroPy keeps the numbers of the other unit and calls them the unit of the result: 100 mJy becomes 100 Jy |
| `IncompatibleUncertaintiesException` | `ValueError` | For two kinds of uncertainty, whose message AstroPy leaves empty, and for an unknown one |
| `uncertainty.represent_as(StdDevUncertainty)` | The same | `ValueError` for an `UnknownUncertainty`, where AstroPy raises `TypeError` |
| `NDDataRef(NDData(...))`, `NDDataRef.add(a, b)` | `NDDataRef(data, ...)`, `a.add(b)` | An array goes in, and the operations are methods of an image |
| `NDData(data, uncertainty=array)` | `NDData(data, UnknownUncertainty(array))` | AstroPy makes the unknown uncertainty of a plain array itself |
| `multiply` or `divide` with a correlation when one image has no uncertainty | The correlation changes nothing | AstroPy stops with `UnboundLocalError` |
| A smaller image's mask or uncertainty in a sum with a larger one | Repeated with its pixels | AstroPy raises for the mask, and keeps the uncertainty in the smaller shape |
| `handle_mask`, `compare_wcs`, a function as `handle_meta`, an array as `uncertainty_correlation`, a `Quantity` or an `NDData` operand | Not built | The masks are joined and the first `wcs` kept, AstroPy's defaults |
| `ccd.sum()`, `mean`, `min`, `max` | Not built | `ccd.data.sum()` adds every pixel, the masked ones too |
| `block_reduce(data, 2, func=np.mean)` | `block_reduce(data, 2, mean)`, with your own `mean` | `func` gets one block at a time, not every block with an `axis=` |
| `reshape_as_blocks(data, 2)` is a view | A copy | Writing to it does not change the image |
| `new = add_array(large, small, (1, 2))` | `add_array(large, small, (1.0, 2.0))` | It changes `large`, as AstroPy's does, and returns nothing |
| The block functions on an `NDData`, or on more than two dimensions | Not built | Give them `ccd.data` |
| `FlagCollection({"cosmic": array}, shape=(2, 3))`, arrays of different types in one | `flags["cosmic"] = array`, one type of array for each collection | Images have two dimensions |
| `cov.match_to_data_slice(np.s_[:, 1])` | `cov.match_to_data_slice(cov.data_index_map[:, 1])` | The part's places; it keeps the unit, which AstroPy drops, as `apply_new_variance` does |
| `cov.to_sparse()`, a sparse matrix in `Covariance(...)`, `to_table`, `from_table`, `quantity` | Not built | `to_dense`, and `coordinate_data` for the three columns of the table |
| `cov.data_shape` of values in a line is `(n,)` | `None` | Images have two dimensions |
| `coordinate_data(reshape=True)`, arrays in `covariance_to_data_indices` | One pair at a time | |
| `ccd.uncertainty = cov` | Not built | Keep the covariance beside the image: AstroPy's arithmetic does not carry it on either |
| `extend_bit_flag_map("ST", CR=1)`, a `BitFlagNameMap` | `{"CR": 1}` | A `dict[str, int]`, which AstroPy's functions take too |
| `bitfield_to_boolean_mask(dq, dtype=np.uint8)`, a `dq` of any integer type | An `Array[i64, 1]` or `Array[i64, 2]`; the mask is always `bool` | Convert before or after with `.astype` |
| `interpret_bit_flags(None)` | Does not compile | AstroPy returns None; `bitfield_to_boolean_mask` takes None |

## Validation

`crates/driver/tests/build/astrobaryon_nddata.rs` checks `Cutout2D` against 240 random cutouts that
`tests/fixtures/nddata/cutouts.py` recorded with AstroPy 8.0.3: images of 3 to 13 pixels a side,
positions on, near and off them and on half-pixel ties, sizes of every kind with ties for the
rounding half to even, the three modes and three fill values, and TAN systems with and without SIP
distortions for half of them. Everything has AstroPy's bits, the errors' messages included; a sky
position's pixel, which AstroBaryon's world coordinate system finds within rounding errors of
wcslib's, is within 1e-8 pixels, the bound the chief designer approved (2026-12-20). The errors and
the page's example are checked too.

`tests/fixtures/nddata/containers.py` recorded the containers with AstroPy 8.0.3: 5,584 unit
texts (hand-picked ones, every name in AstroPy's unit registry, 400 random products, quotients
and powers, and 431 products that hold units whose own product is 1 or near it) with what AstroPy
writes or raises for each; 60 random uncertainties on images in seven units; three files
`CCDData.write` wrote, which AstroBaryon writes again byte for byte; and six files `CCDData.read`
read, with a world coordinate system, AstroPy's `BUNIT` corrections, a bad `BUNIT`, none, and an
image after an empty primary HDU. AstroBaryon matches every one.

`tests/fixtures/nddata/arithmetic.py` recorded 400 random `add`, `subtract`, `multiply` and
`divide` calls with AstroPy 8.0.3: the three kinds of uncertainty, one of them or none, five
correlations, masks, eight units, plain arrays and numbers, repeated rows and columns, pixels of 0
and of 1e-6 to 1e9, and pairs of units and kinds that AstroPy refuses. Units, masks, pixels and
uncertainties all have AstroPy's bits.

`tests/fixtures/astrobaryon_nddata_tools/record.py` recorded 24 cases each of the block functions,
`block_replicate`, `add_array`, `subpixel_indices` and the bit flags with AstroPy 8.0.3, on images
over six powers of ten: every value, mask and message matches to the last bit.
