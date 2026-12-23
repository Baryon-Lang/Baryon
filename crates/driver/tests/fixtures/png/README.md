# PNG files and what they hold

The files [`../../build/png.rs`](../../build/png.rs) reads (roadmap 4.6.3.1 and 4.6.3.2).

| File | What it is |
| --- | --- |
| `suite/` | 24 PNG files of Willem van Schaik's PngSuite, as libpng ships them in `contrib/pngsuite`: every colour type and depth, six interlaced files and three with transparent colours |
| `images.txt` | 155 PNG files, the suite's and random ones that meet every colour type, depth and filter at awkward sizes, interlaced and not; each line is a name, the file in hexadecimal, then the height, width, channels and CRC-32 of the picture `pypng` reads from it |
| `damaged.txt` | 27 broken files, one for each rule of the specification the decoder checks, and two with harmless damage |
| `decode.byn` | The program that reads both lists |
| `encode.byn` | The program that writes each image again and reads it back |
| `record.py` | The script that writes both lists |

The random files are encoded by `record.py` itself, from the PNG specification. `pypng` is a
decoder in Python that shares no code with Baryon or libpng.

## Regenerating

With `pypng` 0.20220715.0 installed, run this from this directory:

```sh
python3 record.py
```
