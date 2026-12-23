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
| `tones.npy` | The chart after each case of `tones.py`: GIMP's Colors menu |
| `hues.npy`, `clear.npy` | The chart after each case of `hues.py`; the second has alpha |
| `curves.npy` | 256 greys after each curve of `tones.py` |
| `marks.byn`, `tones.byn`, `hues.byn` | The program that compares |
| `prepare_gimp.sh` | Unpacks GIMP 3.2.2 from Ubuntu's archive into a folder of its own |
| `record.py`, `inside_gimp.py`, `tones.py`, `hues.py` | The scripts that write the files above, all but the first run by GIMP |

## The marks

| Case | Mark | Largest difference |
| --- | --- | --- |
| Linear light, HSV, HSL, CMYK | 1e-5 | 1.1e-6, the rounding of GIMP's `f32` |
| Lab, LCh | 0.01 in CIEDE2000 | 0.0025 |
| The Colors menu: 27 adjustments and 6 curves | 1e-5 | 4.2e-6 |
| Hue-saturation, colour balance, colorize and colour to alpha | 1e-5 | 1.5e-6 |
| Hue-chroma | 0.01 in CIEDE2000 | 0.0072 |
| Colour temperature | 0.5 in CIEDE2000 | 0.24 |
| The seven files | Equal | None |

GIMP differs in these places, by choice of definition:

- Its white D50 is 0.9642, 1, 0.8249, as ICC profiles round it. Ours is worked out from the
  chromaticity 0.3457, 0.3585, which gives 0.9643, 1, 0.8251. That is the whole difference in Lab.
- It gives pure black all four inks. Ours gives it black ink alone.
- It does not say how it finds the colour of a temperature. Ours follows Krystek's published fit,
  within 0.4% of GIMP's in each channel, and a difference of 1 in CIEDE2000 is about the least an
  eye can see.
- It draws a curve from 256 places and moves each point to the nearest, by up to 0.002. Ours keeps
  the points where they are, so the cases here have theirs on those places.
- Levels with both inputs equal, and an exposure whose black is as bright as its white, stretch
  nothing to a range. GIMP picks a stretch; ours refuses.

By hand on 2026-12-23, GIMP also opened a PNG file `images` wrote in each of its eight modes, with
every sample equal, and three animated GIFs, with every frame and its delay.

## Regenerating

On a Debian or Ubuntu machine with an amd64 processor and NumPy, as root, from this directory:

```sh
sh prepare_gimp.sh /opt/gimp
python3 record.py /opt/gimp
```

The PNG files hold the time they were made, and GIMP's 16-bit greys can differ by 1 from one run to
the next, so a second run changes those files even when nothing else has changed.
