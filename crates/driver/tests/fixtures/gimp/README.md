# Pictures from GIMP

What GIMP 3.2.2 gives for small pictures, which
[`../../build/gimp_images.rs`](../../build/gimp_images.rs) compares with the image library (roadmap
4.8.26). Every row of [image
editing](../../../../../docs/design/image-editing-roadmap.md#validation-against-gimp) adds its
cases here, with the pass mark that page sets for its kind of operation.

GIMP is GPL. It is run here as a finished program, which copies none of it, and the scripts below
were written for Baryon from GIMP's public API reference. Nobody who works on the image library
reads its source, nor the plug-ins and scripts inside its packages.

| File | What it is |
| --- | --- |
| `chart.png` | The input: 400 colours in 16 bits, greys, the corners of the colour cube, dark ones and random ones |
| `light.npy`, `lab.npy`, `lch.npy`, `hsv.npy`, `hsl.npy`, `cmyk.npy` | The chart in each of GIMP's colour spaces, as `f32` |
| `rgb8.png` to `indexed.png` | A small picture saved by GIMP in seven kinds of PNG file |
| `rgb8.npy` to `indexed.npy` | What GIMP reads back from each, as red, green, blue and alpha |
| `marks.byn` | The program that compares |
| `prepare_gimp.sh` | Unpacks GIMP 3.2.2 from Ubuntu's archive into a folder of its own |
| `record.py`, `inside_gimp.py` | The scripts that write the files above, the second run by GIMP |

## The marks

| Case | Mark | Largest difference |
| --- | --- | --- |
| Linear light, HSV, HSL, CMYK | 1e-5 | 1.1e-6, the rounding of GIMP's `f32` |
| Lab, LCh | 0.01 in CIEDE2000 | 0.0025 |
| The seven files | Equal | None |

GIMP differs in two places, both by choice of definition:

- Its white D50 is 0.9642, 1, 0.8249, as ICC profiles round it. Ours is worked out from the
  chromaticity 0.3457, 0.3585, which gives 0.9643, 1, 0.8251. That is the whole difference in Lab.
- It gives pure black all four inks. Ours gives it black ink alone.

By hand on 2026-12-23, GIMP also opened a PNG file `images` wrote in each of its eight modes, with
every sample equal, and three animated GIFs, with every frame and its delay.

## Regenerating

On a Debian or Ubuntu machine with an amd64 processor and NumPy, as root, from this directory:

```sh
sh prepare_gimp.sh /opt/gimp
python3 record.py /opt/gimp
```
