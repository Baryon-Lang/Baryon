# JPEG files and what they hold

The files [`../../build/jpeg.rs`](../../build/jpeg.rs) reads (roadmap 4.6.4.1 to 4.6.4.3,
4.8.190 and 4.8.191).

| File | What it is |
| --- | --- |
| `images.txt` | 34 JPEG files. Each line is a name, the file in hexadecimal, the height, width and channels of its picture, and its samples in hexadecimal |
| `damaged.txt` | 34 broken files, one for each rule the decoder checks, and four with nothing wrong that matters |
| `decode.byn` | The program that reads both lists, and that cuts and changes two small files at every byte |
| `large.byn` | The program that checks that a large file, read with a table more, gives what its quarters give |
| `blocks.byn` | The program that checks that blocks worked out 16 at a time give what each gives alone, and that the colours are those of the formulas |
| `written.txt` | Six pictures to write. After each come five qualities, with the colours whole or halved, and for each the length of Pillow's file and how far, squared and on average, its samples are from the picture's |
| `encode.byn` | The program that writes them and reads them back |
| `encoder.py` | A small JPEG encoder, written from ITU-T T.81, for what Pillow does not write: any sampling, a scan for each colour, RGB, 16-bit quantization tables. It also works out in NumPy, by the letter of the standard, what the file holds |
| `record.py` | The script that writes the three lists |

## Two references

**The standard.** `encoder.py` wrote 21 of the files and worked out their pixels exactly. The decoder
gives the same, but for fewer than one sample in a thousand, which is on the edge of a rounding.

**Pillow 13.0.0 with libjpeg-turbo 3.2.0.** Pillow wrote the other 13, baseline and progressive, and
read them back. Its samples are at most 4 levels away, and less than half a level on average,
because:

- libjpeg-turbo undoes the cosine transform in whole numbers. T.81 allows that small error.
- libjpeg-turbo rounds the colours after it fills in the pixels between them, and once more at the
  end. Here they are rounded only at the end.

**Where Pillow differs more.** Files with a quarter of the colour samples across (4:1:1) are not in
the second group. Pillow repeats each colour sample there, and this decoder draws a straight line
between them, as both do for halves. libjpeg-turbo repeats halves too where a row holds only one or
two of them, in pictures up to 4 pixels wide. T.81 leaves the choice open. Around sharp edges of
colour the two are up to about 60 levels apart.

## Regenerating

With Pillow 13.0.0 and NumPy installed, run this from this directory:

```sh
python3 record.py
```
