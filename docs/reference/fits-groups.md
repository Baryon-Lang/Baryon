# Random groups in FITS files

Radio interferometers wrote what they measured as *random groups* before FITS had binary tables,
and archives still hold such files, often with the ending `.uvfits`. The first HDU has many small
images of one shape, the *groups*, and beside each image a few numbers, its *parameters*: for a
pair of antennas at one moment, the distance between them, the time, and the pair's number.

`fits` reads and writes them with AstroPy's names, `fits.GroupsHDU`, `GroupData` and `Group`:

```python
import fits


def main() -> Raises[None, OSError | ValueError | KeyError | fits.VerifyError]:
    images: Array[f32, 3] = Array.arange(12).reshape(3, 2, 2).astype(f32)
    data = fits.GroupData(
        images,
        parnames=["BASELINE", "DATE", "DATE"],
        pardata=[Array([258.0, 259.0, 515.0]), Array.fill(3, 2446000.0), Array([0.0, 0.25, 0.5])],
    )
    fits.GroupsHDU(data).writeto("visibilities.uvfits", overwrite=True)

    with fits.open("visibilities.uvfits") as hdul:
        hdul.info()
        groups: fits.GroupData = hdul[0].data
        print(len(groups), groups.parnames)
        print(groups.par("baseline"))
        print(groups.par("DATE"))
        every: Array[f32, 3] = groups.data
        print(every.shape)
        last = groups[-1]
        image: Array[f32, 2] = last.data
        print(last.par("BASELINE"), image[0])
```

prints

```text
Filename: visibilities.uvfits
No.    Name      Ver    Type      Cards   Dimensions   Format
  0  PRIMARY       1 GroupsHDU       13   (2, 2)   float32   3 Groups  3 Parameters
3 ['BASELINE', 'DATE', 'DATE']
[258. 259. 515.]
[2446000.   2446000.25 2446000.5 ]
(3, 2, 2)
515.0 [8. 9.]
```

A file may hold a parameter as two of the same name, here `DATE`, because one `f32` has too few
digits for a time. `par("DATE")` gives their sum, in `f64`, so the digits are all there.

## What there is

The type of the variable says what is read, as for [an image](data-files.md#fits-files):
`groups: fits.GroupData = hdul[0].data`.

| Name | What it gives |
| --- | --- |
| `fits.GroupData(input, bitpix=None, pardata=None, parnames=None)` | groups made in the program: `input` is an array whose first axis counts them, `pardata` a list with an `f64` array for each parameter, one number for each group, and `parnames` their names |
| `len(groups)` | how many groups there are |
| `groups.parnames` | the names of the parameters, a `list[str]`, as the file has them |
| `groups.par(name)` | that parameter of every group, an `Array[f64, 1]`, scaled by `PSCALn` and `PZEROn`; names are found in any case, and parameters of one name are added |
| `groups.par(index)` | the same for a place, the first being 0, without adding any other |
| `groups.data` | the images of all groups, one after another along the first axis, scaled by `BSCALE` and `BZERO`; the variable's type says which, as for `hdu.data` |
| `groups[index]` | one `fits.Group`, counted from the end below 0 |
| `group.parnames`, `group.par(name)`, `group.par(index)`, `group.data` | the same of one group: a parameter is an `f64`, and the image has one axis less |
| `fits.GroupsHDU(data, header=None)` | the primary HDU of a `GroupData`, to write or to put first in a `fits.HDUList` |

All numbers of a file of groups have one type, `BITPIX`. It is that of `input`, or the one that
`bitpix` names: 8, 16, 32 or 64 for whole numbers, -32 for `f32` and -64 for `f64`. With one of the
whole numbers a parameter is cut to a whole number, so give `bitpix=-32` or `-64` for others.

**Errors.** `hdu.data` as a `fits.GroupData` raises `OSError` when the HDU holds an image or a
table, or the file is cut short. `fits.GroupData` raises `ValueError` when the names, the arrays and the
groups do not match in number, for a `bitpix` FITS does not have, and for unsigned numbers but `u8`.
`par` raises `KeyError` for a name that is not there, and panics for a place that is not.

**Cost.** Reading takes the whole HDU into memory once and copies it once, to put the images side by
side; `par` copies its column, and `groups[index]` its image. To go through many groups, take
`groups.data` and the parameters first and index those.

## Differences from AstroPy

- `par` gives `f64` always. AstroPy gives the file's own type for a parameter that is not scaled and
  whose name is there once.
- `BZERO` of the images is added. AstroPy looks for a card `BZEROS` instead, and leaves it out.
- A `Group` is a copy, so there is no `setpar`: change the arrays and make a new `GroupData`.
- `GroupData` is given no `parbscales`, `parbzeros`, `bscale` or `bzero`: it keeps the scales of a
  file it was read from, and new data is stored as it is.
- `fits.GroupsHDU(data, header)` leaves out the header's own names and scales of the parameters and
  images, which `data` brings.
- `fits.GroupsHDU` needs its `data`.
