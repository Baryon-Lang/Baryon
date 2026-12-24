# Comparing FITS files

`fits.FITSDiff` tells what differs between two FITS files, header by header, image by image and
table by table, as AstroPy's does. It answers whether a pipeline still gives the file it gave last
week, or what a tool changed. The module is `fits`, as for the rest of
[FITS files](data-files.md#fits-files).

```python
import fits


def main() -> Raises[None, OSError]:
    flat = Array.ones((3, 4))
    header = fits.Header([fits.Card("OBSERVER", "Vera"), fits.Card("EXPTIME", 30.0, "seconds")])
    fits.writeto("before.fits", flat, header, overwrite=True)
    flat[1, 2] = 1.5
    header["EXPTIME"] = 60.0
    fits.writeto("after.fits", flat, header, overwrite=True)

    diff = fits.FITSDiff("before.fits", "after.fits")
    print(diff.identical)
    print(diff.report())
    print(fits.FITSDiff("before.fits", "after.fits", ignore_keywords=["EXP*"], atol=1.0).identical)
```

prints

```text
False

 fitsdiff: 8.0.3
 a: before.fits
 b: after.fits
 Maximum number of different data values to be reported: 10
 Relative tolerance: 0.0, Absolute tolerance: 0.0

Primary HDU:

   Headers contain differences:
     Keyword EXPTIME  has different values:
        a> 30.0
         ? ^
        b> 60.0
         ? ^

   Data contains differences:
     Data differs at [3, 2]:
        a> 1.0
        b> 1.5
     1 different pixels found (8.33% different).
     Maximum relative difference: 0.3333333333333333
     Maximum absolute difference: 0.5

True
```

A pixel is named as FITS counts, from 1 and with `NAXIS1` first, so `[3, 2]` is `image[1, 2]`. The
first line has the version of AstroPy whose report this is.

## What there is

| Name | What it compares |
| --- | --- |
| `fits.FITSDiff(a, b)` | two files, by their names, or two `HDUList`s: the first HDU of each, the second of each and so on |
| `fits.HDUDiff(a, b)` | two HDUs, `hdul[1]` of each file for example: their names and types, headers, and images or tables |
| `fits.HeaderDiff(a, b)` | two `fits.Header`s |
| `fits.printdiff(a, b)` | the same as `FITSDiff`, or as `HDUDiff` for two HDUs, and prints the report. `printdiff(a, b, ext)` compares one HDU of each of two files, given by its number, its name or `(name, version)` |

Each of the three classes has:

- `identical`, whether nothing that is compared differs.
- `report()`, the text; `report(indent=2)` puts four spaces before each line, and
  `report("diff.txt", overwrite=True)` writes it to a file.

What differs can also be read by a program. An attribute is `None`, or empty, when nothing does:

| Class | Attribute | What it holds |
| --- | --- | --- |
| `FITSDiff` | `diff_hdu_count` | how many HDUs each file has, a tuple |
| | `diff_hdus` | a tuple for each HDU that differs: its place, its `HDUDiff`, its name and its version |
| `HDUDiff` | `diff_headers` | the `HeaderDiff` of the headers, always there |
| | `diff_extnames`, `diff_extvers`, `diff_extlevels`, `diff_extension_types` | the two `EXTNAME`s, `EXTVER`s, `EXTLEVEL`s or `XTENSION`s |
| `HeaderDiff` | `common_keywords` | the keywords both headers have |
| | `diff_keyword_count` | how many cards each header has |
| | `diff_keywords` | the keywords only the first has, and those only the second has |
| | `diff_duplicate_keywords` | for each keyword one header has more often, how often each has it |

## Options

| Option | Default | What it does |
| --- | --- | --- |
| `ignore_hdus` | `[]` | names of HDUs that are left out, of `FITSDiff` alone |
| `ignore_keywords` | `[]` | header keywords that are not compared, such as `["DATE", "CHECKSUM", "DATASUM"]` |
| `ignore_comments` | `[]` | header keywords whose comments are not compared |
| `ignore_fields` | `[]` | table columns that are not compared |
| `numdiffs` | `10` | how many pixels or table cells that differ the report shows for each HDU; all for a negative number |
| `rtol`, `atol` | `0.0` | two floats differ when `abs(a - b) > atol + rtol * abs(b)`, in headers, images and tables |
| `ignore_blanks` | `True` | taken as AstroPy takes it; the spaces at the end of a text are never compared, as neither a header's value nor a table's cell has them |
| `ignore_blank_cards` | `True` | cards of spaces alone are passed over |

Names are compared in any case. In the first three lists `*` stands for any text, `?` for one
character and `[AB]` for one of a set; `"*"` alone is every one.

## The rules

- **Images** are compared as `hdu.data` gives them, scaled by `BSCALE` and `BZERO`, a compressed image
  decoded. NaN is the same as NaN and as an infinity, and different from every number. Images of
  different shapes are not compared further.
- **Tables** are compared column by column. Two columns are the same when they have the same name, in
  any case, and the same format; their units and other properties, then their cells, are compared.
  Tables with different numbers of rows are not compared further.
- **Headers** are compared by keyword, not by the order of the cards. A keyword that stands in a header
  several times is compared in order: the first `HISTORY` with the first `HISTORY`. `2` and `2.0` are
  the same.
- **Data of a kind FITS does not define** is compared byte by byte.

`FITSDiff`, `HDUDiff` and `printdiff` raise `OSError` when a file cannot be read, is not FITS or is
damaged. **Cost:** the data of one HDU of each file is in memory at a time. Two images of 4000 by 4000
`f32`s take 0.3 s, where AstroPy takes 0.6 s, and two tables of a million rows and six columns 0.8 s, as
in AstroPy.

## Differences from AstroPy

- `diff_data` of an `HDUDiff`, and `diff_keyword_values` and `diff_keyword_comments` of a `HeaderDiff`,
  are not there, as they hold values whose types are known only when the program runs. The report shows
  them all. So are `ImageDataDiff`, `TableDataDiff` and `RawDataDiff`, the classes of `diff_data`.
- An attribute that says nothing differs is `None` where AstroPy's is an empty tuple.
- The largest difference of two images of whole numbers is the true one. AstroPy takes it in the images'
  own type, where 5 - 200 of two `uint8`s is 61.
- Rows of different lengths in a column of variable-length arrays differ, and so do texts there; AstroPy
  stops with an error.
- A `numdiffs` below 0 shows every difference, without AstroPy's last line of how many more there are.
- A list of HDUs that is not from a file is `<HDUList object>` in the report, without an address, and a
  card without a value is `Undefined`.
- An `OSError` for a file that cannot be opened says why after AstroPy's message.

The reports of 380 random pairs of files, of images, tables and headers of every kind, are otherwise
AstroPy 8.0.3's letter for letter.
