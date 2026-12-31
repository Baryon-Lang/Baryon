# FITS compressed images and checksums

Two parts of Baryon's [FITS files](data-files.md#fits-files) support: images stored as
compressed tiles, and the checksum cards that let a reader find a damaged file. Both work through
`fits.getdata` and `fits.writeto` as described there.

## Compressed images

A tile-compressed image is how surveys ship big images: the image is cut into tiles, each tile
is compressed on its own, and each is stored as one row of a binary table whose header says
`ZIMAGE = T`, under the tiled-image convention of the FITS standard 4.0, section 10. AstroPy
writes one with `fits.CompImageHDU(data, compression_type="RICE_1")`, and `fits.getdata` reads
it into an array as it reads a plain image, with the same types, shape and conversions:

```python
import fits


def main() -> Raises[None, OSError]:
    image: Array[f32, 2] = fits.getdata("survey_field.fits.fz")
    print(image.shape[0], image.shape[1], image.max())
```

A compressed image is never the primary HDU, which holds no data, so `getdata` with no `ext`
reads HDU 1, as AstroPy does.

| Codec (`ZCMPTYPE`) | How a tile is stored |
| --- | --- |
| `RICE_1` | Rice's code of the differences between neighbouring pixels, AstroPy's default; whole numbers of 1, 2 or 4 bytes |
| `GZIP_1` | the pixels big-endian, gzipped |
| `GZIP_2` | the same with each pixel's bytes shuffled first, most significant bytes together |
| `PLIO_1` | IRAF's run-length code for masks: whole numbers from 0 to 16,777,215 |
| `NOCOMPRESS` | the pixels big-endian, as they are |
| `HCOMPRESS_1` | sums and differences of ever larger blocks of pixels, a bit plane at a time: small for smooth sky, and smaller still when a scale above 1 drops detail |

- **Floats are quantized**: a tile of floats is stored as whole numbers,
  `round((F - ZZERO) / ZSCALE)`, with the tile's `ZSCALE` and `ZZERO`, and read back as
  `I * ZSCALE + ZZERO`. With `ZQUANTIZ = 'SUBTRACTIVE_DITHER_1'` or `'SUBTRACTIVE_DITHER_2'` a
  random number from the standard's own sequence, started by `ZDITHER0`, is added before
  rounding and taken away after; `SUBTRACTIVE_DITHER_2` keeps zeros exact. A tile that did not
  quantize well is kept gzipped as it is. A missing pixel, stored as `ZBLANK`, reads as NaN.
- **Every pixel is AstroPy's**, to the last bit, for every codec read here, every pixel type,
  dithered and plain floats, and tiles cut short at the edges of the image.
- **A damaged file raises `OSError`** with the kind `INVALID_DATA` before its sizes are trusted: a
  table whose rows, columns or descriptors point outside its data, a `TFORMn` that names no type, a
  tile whose bytes are no whole number for each of its pixels, a setting that is not a whole number,
  a `ZQUANTIZ` that is no known name in quotes, a missing `ZSCALE` or `ZZERO` column, a dithered
  image without its `ZDITHER0`, columns whose widths do not add up to `NAXIS1`, more or fewer rows
  than tiles, and an image of more than 2,048 pixels for each byte of its table and heap, more than
  any codec but `HCOMPRESS_1` packs, which is refused before its memory is asked for. An
  `HCOMPRESS_1` tile whose pixels are all the same takes 25 bytes whatever its size, so there the
  limit is 16,384 pixels a byte, or 8192 by 8192 pixels where that is more. AstroPy reads a larger
  blank image stored as one tile, which raises here; in the tiles of 16 rows that AstroPy writes by
  itself, a blank image reads up to about 34,000 pixels wide. A header byte past ASCII reads as `?`,
  as AstroPy reads it. Codes that no coder writes, a `PLIO_1` instruction past 7 or a `RICE_1` split
  past 25, read as AstroPy reads them.
- **Cost.** The table and its heap are read in one piece, and each tile is decoded once, in
  Baryon code of the standard library, before the pixels are converted as a plain image's are.
  On Linux the memory of the decoded pixels goes back to the system as they are converted, so a
  large image is not in memory twice: one of 100 million `f32`s needs 0.47 GB at the peak, 400 MB
  of it the array.
  Tiles are decoded on every core, and a gzipped tile is unpacked no further than 8 bytes for each
  of its pixels: one that holds more raises `OSError`. A 2048 by 2048 image of `f32`s, dithered and
  `RICE_1`-coded, reads in 0.06 s on four cores and 0.09 s on one, where AstroPy takes 0.07 s; a
  survey's image of 39 million `i16`s, scaled and `RICE_1`-coded, in 0.38 s on one core, AstroPy's
  0.55 s; one of 2048 by 2048 `i16`s coded `GZIP_2` in 0.10 s and 0.17 s, AstroPy's 0.15 s.
  A 4096 by 4096 one of `i16`s coded `HCOMPRESS_1` reads in 0.13 s on four cores, AstroPy's 0.50 s;
  stored as one tile, which one core decodes, in 0.62 s, AstroPy's 0.87 s.
  [`hdu.section`](data-files.md#reading-a-part-of-an-image) decodes only the tiles that a part of
  the image touches.
- **`SMOOTH = 1` is not read yet.** A header may ask the reader to smooth an `HCOMPRESS_1` image
  that lost detail, to hide its blocks. The rule for it is not in the convention, so such a tile
  raises `OSError`. A tile that lost nothing reads whatever its header says, as in AstroPy.

### The header of a compressed image

`fits.getheader` and `hdu.header` give the header of the image, card for card as AstroPy does: its
`BITPIX`, its `NAXIS1` and `NAXIS2`, and the cards it had before it was compressed. So
`WCS(fits.getheader("survey_field.fits.fz", 1))` has the image's shape, and a plain image written
with the header is a plain image. The cards of the table and of the compression, such as `ZCMPTYPE`
and `TFORM1`, are in the header of the table, which `disable_image_compression=True` asks for:

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError]:
    width: int = fits.getheader("survey_field.fits.fz", 1)["NAXIS1"]
    with fits.open("survey_field.fits.fz", disable_image_compression=True) as hdul:
        codec: str = hdul[1].header["ZCMPTYPE"]
        print(width, codec)
```

- **Changes go into the table.** After `fits.open(name, mode="update")`, a card set in the image's
  header is stored among the table's own, and the compressed pixels stay as they are. A card that
  says how the image is laid out, such as `NAXIS1`, keeps the value the image has.
- **Baryon 0.4.2 and 0.5.0 gave the table's header** without an error, so there `header["NAXIS1"]`
  was the length of a table row. A program that read a card of the compression from it now needs
  `disable_image_compression=True`.
- `fits.open(name, mode="update")` does not take `disable_image_compression` yet.

### Writing a compressed image

`fits.CompImageHDU` writes one, with AstroPy's names and defaults:

```python
import fits


def main() -> Raises[None, OSError | ValueError]:
    image: Array[f32, 2] = fits.getdata("raw_field.fits")
    hdu = fits.CompImageHDU(image, compression_type="RICE_1", quantize_method=2, dither_seed=17)
    hdu.writeto("field.fits.fz", overwrite=True)
```

| Argument | Default | Means |
| --- | --- | --- |
| `data` | | an array of one, two or three dimensions of `u8`, `i8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `f32` or `f64` |
| `compression_type` | `"RICE_1"` | the codec: `RICE_1`, `GZIP_1`, `GZIP_2`, `PLIO_1`, `HCOMPRESS_1` or `NOCOMPRESS` |
| `tile_shape` | one row; for `HCOMPRESS_1`, AstroPy's 16 rows or so | the tiles' shape in the image's axis order, such as `(rows, columns)`; tiles at the far edges are cut short |
| `quantize_level` | `16.0` | for floats: steps per unit of the tile's noise; below 0, the step itself; 0 keeps floats whole (gzip or `NOCOMPRESS` only) |
| `quantize_method` | `-1` | for floats: -1 rounds, 1 and 2 dither (`SUBTRACTIVE_DITHER_1` and `_2`) |
| `dither_seed` | `0` | the dither's start, 1 to 10,000; 0 takes it from the clock, -1 from the first tile's bytes |

`hdu.writeto(filename, overwrite=False, checksum=False)` writes an empty primary HDU, then the
compressed image, with AstroPy's header cards in AstroPy's order, and with
[checksum cards](#checksums) in both HDUs when `checksum=True`. `u16`, `u32`, `u64` and `i8`
images are stored with `BZERO`, as AstroPy stores them, and `RICE_1`, `PLIO_1` and `HCOMPRESS_1`
keep 64-bit whole numbers in 32 bits, raising `ValueError` when one does not fit.

- **Every file is written byte for byte as AstroPy writes it** with `RICE_1`, `PLIO_1`,
  `HCOMPRESS_1` and `NOCOMPRESS`, quantized floats included. Gzip tiles hold the same bytes before
  compressing, but the compressor is Baryon's own, so the files differ by about a per cent in size
  either way.
- **The same file twice needs a fixed seed.** As in AstroPy, `dither_seed=0` takes the dither
  from the clock, and gzip records the time of writing in each tile, so a file with dithered
  floats or gzip tiles differs from one run to the next. Give `dither_seed` and a codec other
  than gzip for a reproducible file.
- **Quantized floats are AstroPy's.** The quantizer is ported from CFITSIO's, which AstroPy
  runs (the chief designer, card 205): a tile's step is the smallest of its second, third and
  fifth order median-difference noise estimates, divided by `quantize_level`, and `ZZERO` is
  the tile's smallest value moved to a whole number of steps, worked in the image's own float
  type as CFITSIO works it. Every pixel reads back within half a step. A tile of fewer than 9
  pixels or without noise is gzipped whole, as AstroPy does; a NaN is stored as `ZBLANK`.
  A tile whose values are too many steps from zero to count in 32 bits, such as 1e20 in steps
  of 1, is gzipped whole too, where AstroPy writes numbers that read back wrong.
- **`HCOMPRESS_1` codes rows together**, so its tiles have 4 pixels or more on each side, and one
  plane. Without a `tile_shape`, or with one of a single row, they are 16 rows high, or 14 to 30
  when the last tile would have fewer than 4 rows, and the whole image up to 30 rows, as AstroPy
  chooses. Every pixel is kept: AstroPy's `hcomp_scale` and `hcomp_smooth` are not taken yet.
- **Not written yet:** `HCOMPRESS_1` that loses detail, images of more than three dimensions,
  HDU lists made in the program, headers of the image's own and heaps of more than 2 GiB, roadmap
  4.2.5's later work.
- **Cost.** `CompImageHDU` keeps a copy of the image in its own type. Each tile is cut from it once
  and compressed once, and the file is built in memory, then written in one call: an image of 100
  million `f32`s, 400 MB, needs 0.94 GB at the peak, itself included. Tiles are compressed on every core. On four cores a 2048 by
  2048 image of `i16`s writes in 0.06 s coded `RICE_1`, AstroPy's 0.07 s, the same bytes; in
  0.17 s coded `GZIP_2`, AstroPy's 0.61 s; and in 0.09 s coded `GZIP_1`, AstroPy's 0.26 s. A
  4096 by 4096 one coded `HCOMPRESS_1` writes in 0.43 s, AstroPy's 0.90 s.
  AstroPy compresses on one core, where Baryon's `GZIP_2` takes 0.63 s, AstroPy's 0.81 s, and the
  two take the same time for `GZIP_1`.
- **Refusals raise `ValueError`** where AstroPy warns and writes something else, or writes a
  wrong file: an unknown codec, a tile or dither method AstroPy does not take, floats kept
  whole by `RICE_1`, `PLIO_1` or `HCOMPRESS_1`, which AstroPy would cut to whole numbers, and a
  `quantize_level` that is NaN or past the largest `f32`.

## Checksums

A checksum lets a reader find a file that was damaged on its way, as the FITS checksum
convention defines it. `checksum=True` on `fits.writeto` or `hdu.writeto` adds two cards to
each HDU, as AstroPy adds them: `DATASUM`, the sum of the data's bytes, and `CHECKSUM`, 16
characters chosen so the whole HDU, header and data, sums to a fixed value. They go after the
last card that is not commentary, take the place of blank cards at the end, and replace and
move cards of the same names the header already has.

```python
import fits


def main() -> Raises[None, OSError]:
    image: Array[f32, 2] = fits.getdata("raw.fits")
    fits.writeto("checked.fits", image, overwrite=True, checksum=True)
    again: Array[f32, 2] = fits.getdata("checked.fits", checksum=True)
    print(again.shape)
```

`fits.getdata(filename, checksum=True)` checks every HDU of the file that has the cards before
it reads, as AstroPy does when it opens a file with `checksum=True`.

- **A damaged file raises `OSError`** with the kind `INVALID_DATA` and AstroPy's words, such as
  `Checksum verification failed for HDU ('PRIMARY', 1).`, where AstroPy only warns and reads
  on. An HDU without the cards passes.
- **The time in the cards' comments is UTC.** Each card's comment says when it was written,
  `HDU checksum updated 2026-12-19T18:05:11`. AstroPy writes the local time; on a machine whose
  clock is set to UTC the two are the same. Everything else is AstroPy's file byte for byte.
- **`checksum` is given by keyword**, as AstroPy takes it, and is a `bool`: AstroPy's
  `checksum="remove"` and `"datasum"`, `fits.getheader(..., checksum=True)` and the checksums
  of [binary tables](fits-tables.md) are not built yet, each an error that says so.
- **Cost.** Writing sums the data on its way out and writes the header twice, so the data is
  still written once. Checking reads each HDU that has the cards once.
