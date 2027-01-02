# TIFF files and what they hold

The files [`../../build/tiff.rs`](../../build/tiff.rs) reads (roadmap 4.6.13.1, 4.6.13.2
and 4.6.13.5 to 4.6.13.7).

| File | What it is |
| --- | --- |
| `images.txt` | 257 pictures in TIFF files. Each line is a name, the file in hexadecimal, which of its pages holds the picture, the picture's height, width, channels and bits a sample as an `Image` holds them, and the CRC-32 of those samples |
| `jpeg.txt` | 9 pictures whose strips or tiles are JPEG data: a name, the file in hexadecimal, the height, width and channels, and the samples that libjpeg-turbo gives for it, in hexadecimal too |
| `damaged.txt` | 84 files that are broken or use something that is not supported, one for each rule the reader checks, and three with nothing wrong that matters |
| `decode.byn` | The program that reads the three lists, and that cuts and changes one small file at every byte |
| `encode.byn` | The program that writes every picture of the first list again, and some of its own making, and reads them back |
| `record.py` | The script that writes the three lists |

## Where the expected samples come from

`record.py` starts from an array, stores it in a file, and records the array itself. So the check is
against what went in, to the bit, and not against another reader's opinion. Samples with a sign, of 32 bits whole and of
64 as floats are recorded as floats of 32 bits, once the script has checked that each is equal.

- **tifffile with imagecodecs** wrote the files of 8 to 64 bits, whole, with a sign and floats: strips, tiles,
  both byte orders, BigTIFF, channels together and apart, alpha, LZW, deflate, PackBits and
  Zstandard, with and without a predictor. tifffile read each one back to the same array too.
- **tifffile, and libtiff by way of Pillow,** wrote the nine with JPEG data. What was stored does not
  come back to the bit, so the list holds what libjpeg-turbo makes of each. Two sound decoders differ
  by a few levels, and the test allows four.
- **libtiff, by way of Pillow,** wrote the black and white pages in fax compression, and read each one
  back.
- **`record.py` itself** wrote, from the TIFF 6.0 specification, what tifffile does not: samples of 1,
  2, 4 and 12 bits, palettes, bytes with their bits turned round, files without byte counts, and
  a few fax pages spelled out in the codes of ITU-T Recommendation T.6 (1988).

## Regenerating

With NumPy 2.5.3, tifffile 2026.12.12, imagecodecs 2026.11.11 and Pillow 13.0.0 installed, run this
from this directory:

```sh
python3 record.py
```
