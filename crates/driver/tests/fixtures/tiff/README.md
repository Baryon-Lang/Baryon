# TIFF files and what they hold

The files [`../../build/tiff.rs`](../../build/tiff.rs) reads (roadmap 4.6.13.1 and 4.6.13.2).

| File | What it is |
| --- | --- |
| `images.txt` | 191 pictures in TIFF files. Each line is a name, the file in hexadecimal, which of its pages holds the picture, the picture's height, width, channels and bits a sample, and the CRC-32 of its samples |
| `damaged.txt` | 63 files that are broken or use something that is not supported, one for each rule the reader checks, and two with nothing wrong that matters |
| `decode.byn` | The program that reads both lists, and that cuts and changes one small file at every byte |
| `encode.byn` | The program that writes every picture of the first list again, and some of its own making, and reads them back |
| `record.py` | The script that writes both lists |

## Where the expected samples come from

`record.py` starts from an array, stores it in a file, and records the array itself. So the check is
against what went in, to the bit, and not against another reader's opinion.

- **tifffile with imagecodecs** wrote the files of 8-bit, 16-bit and float samples: strips, tiles,
  both byte orders, BigTIFF, channels together and apart, alpha, LZW, deflate and PackBits, with and
  without a predictor. tifffile read each one back to the same array too.
- **`record.py` itself** wrote, from the TIFF 6.0 specification, what tifffile does not: samples of 1,
  2 and 4 bits, palettes, bytes with their bits turned round, and files without byte counts.

## Regenerating

With NumPy 2.5.3, tifffile 2026.12.12 and imagecodecs 2026.11.11 installed, run this from this
directory:

```sh
python3 record.py
```
