# Pictures from GIMP

What GIMP 3.2.2 gives for small pictures, which
[`../../build/gimp_images.rs`](../../build/gimp_images.rs) compares with the image library (roadmap
4.8.26). Every row of [image
editing](../../../../../docs/design/image-editing-roadmap.md#validation-against-gimp) adds its
cases here, with the pass mark that page sets for its kind of operation.

GIMP is GPL. It is run here as a finished program, which copies none of it, and the scripts below
were written for Baryon from GIMP's public API reference. Nobody who works on the image library
reads its source, nor the plug-ins and scripts inside its packages. [`sources.md`](sources.md) says,
filter by filter, where the steps and the numbers come from, and which two filters are left out
because they came from memory of that source.

| File | What it is |
| --- | --- |
| `chart.png` | The input: 400 colours in 16 bits, greys, the corners of the colour cube, dark ones and random ones |
| `dull.png` | A second input, a small picture that uses the middle of each channel's range |
| `light.npy`, `lab.npy`, `lch.npy`, `hsv.npy`, `hsl.npy`, `cmyk.npy` | The chart in each of GIMP's colour spaces, as `f32` |
| `rgb8.png` to `indexed.png` | A small picture saved by GIMP in seven kinds of PNG file |
| `rgb8.npy` to `indexed.npy` | What GIMP reads back from each, as red, green, blue and alpha |
| `tones.npy` | The chart after each case of `tones.py`: GIMP's Colors menu |
| `hues.npy`, `clear.npy` | The chart after each case of `hues.py`; the second has alpha |
| `spread.npy` | `dull.png` after each case of `spread.py` |
| `below.png`, `above.png` | Two layers of 400 colours in 16 bits, the last 100 partly clear |
| `blend.npy` | The second on the first in each case of `blend.py`: the layer modes, in linear light |
| `soft.png`, `spot.png` | Noise with alpha, and a half-clear flat colour with a few others in its middle |
| `blur.npy`, `smooth.npy`, `lens.npy`, `recursive.npy` | The first of these two after `BLURS`, `SMOOTHS` and `LENSES` of `blur.py`, and the second after `RECURSIVE`, in linear light |
| `edges.npy`, `sharpen.npy` | `soft.png` after `EDGES` of `edges.py`, and `spot.png` after `SHARPENS`, in linear light but for Edge |
| `local.npy`, `wider.npy` | `soft.png` after `SOFTS` of `local.py`, and `spot.png` after `SPOTS`, in linear light |
| `maps.npy` | `soft.png` after each case of `maps.py`, in linear light |
| `parts.npy`, `recolored.npy` | The chart split by Decompose into each of the `MODELS` of `parts.py`, four parts a pixel, and the chart after Gradient Map and Palette Map |
| `curves.npy` | 256 greys after each curve of `tones.py` |
| `marks.byn`, `tones.byn`, `hues.byn`, `spread.byn`, `blend.byn`, `blur.byn`, `smooth.byn`, `lens.byn`, `edges.byn`, `local.byn`, `maps.byn`, `parts.byn` | The program that compares |
| [`sources.md`](sources.md) | Where each filter comes from: a publication, or what was read off GIMP's output |
| `prepare_gimp.sh` | Unpacks GIMP 3.2.2 from Ubuntu's archive into a folder of its own |
| `record.py`, `inside_gimp.py`, `tones.py`, `hues.py`, `spread.py`, `blend.py`, `blur.py`, `edges.py`, `local.py`, `maps.py`, `parts.py` | The scripts that write the files above, all but the first run by GIMP |

## The marks

| Case | Mark | Largest difference |
| --- | --- | --- |
| Linear light, HSV, HSL, CMYK | 1e-5 | 1.1e-6, the rounding of GIMP's `f32` |
| Lab, LCh | 0.01 in CIEDE2000 | 0.0025 |
| The Colors menu: 27 adjustments and 6 curves | 1e-5 | 4.2e-6 |
| Hue-saturation, colour balance, colorize and colour to alpha | 1e-5 | 1.5e-6 |
| Hue-chroma | 0.01 in CIEDE2000 | 0.0072 |
| Colour temperature | 0.5 in CIEDE2000 | 0.24 |
| Decompose into HSV, HSL, CMYK, BT.601 and BT.709, Gradient Map and Palette Map | 1e-5 | 1.1e-6 |
| Decompose into Lab and LCh | 0.01 in CIEDE2000 | 0.0024 |
| Stretch contrast, white balance and equalize, the last two on 8 bits as well | 1e-5 | 1.4e-6 |
| Colour enhance | 0.01 in CIEDE2000 | 0.0005 |
| The layer modes: 29 of the 33, and 8 cases of compositing at 60% | 1e-5 | 9.2e-6 in Dodge, 7.4e-6 in the rest |
| The four layer modes that work in LCh | 0.01 in CIEDE2000 | 0.0043 |
| Gaussian, box and motion blur, the convolution matrix and Pixelize: 21 cases | 1e-5 | 7.5e-6 |
| Median, selective Gaussian and mean curvature blur: 9 cases | 1e-5 | 1.1e-6 |
| Lens, zoom and circular motion blur: 7 cases | 1e-5 | 9.4e-6 |
| Unsharp mask, high pass, difference of Gaussians and the filters that find edges: 20 cases | 1e-5 | 9.1e-6 |
| Local threshold: 3 cases | 1e-5 | 3.0e-8, the rounding of the alpha |
| Dilate, erode, distance map and normal map: 12 cases | 1e-5 | 2.0e-6 |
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
- White balance gives up 0.6% of the pixels at each end, where its manual says 0.05%. Ours does what
  GIMP does.
- Equalizing a picture of more than 8 bits, it counts each number at the nearest of 1024 places but
  looks it up at the place below, so a number can miss the pixels that share its own place. Ours
  counts and looks up alike. On `dull.png` that differs by up to 0.033, so it has no case here.
- Levels with both inputs equal, and an exposure whose black is as bright as its white, stretch
  nothing to a range. GIMP picks a stretch; ours refuses.

- Dodge divides by how far the layer is from white. Near white, GIMP's 32-bit numbers keep few
  digits of that, and it turns what is far brighter than white back into light only roughly, by up
  to 0.6% where the sRGB number is 16. The case therefore leaves out the 22% of the channels where
  the layer is over 0.8 or the result over 10, in linear light. Ours follows the formula there.

- Its fast Gaussian treats the two ends of a row differently: near the right and bottom edges it is
  off by up to 0.06 from what repeating the edge pixels gives. Ours gives that at both ends, and a
  case checks that a picture turned round has its blur turned round. `spot.png` keeps away from the
  edges.
- Told to use that filter where a direction has a deviation of 0, it brightens the picture by 90%.
  Ours leaves the direction alone, as GIMP does by default.

- Its Median is exact only with High Precision, and else off by up to 0.003. Ours is always exact.

- Where a sample of its circular blur falls exactly on a pixel, it takes the next pixel at times, in
  about one pixel in fifty. That can only happen with an even number of samples, so the cases leave
  those pixels out, about half.
- Its zoom blur with a negative factor repeats one pixel past the left and top edges and none past
  the others. Ours is clear past every edge. No case has a negative factor.

- Sobel comes out one pixel too far right and down, and loses the last row and column. Ours stays in
  place, and the cases take GIMP's back by one.
- Unsharp Mask with a threshold leaves alone not only the smallest differences but also the largest,
  over half of the brightest. Ours sharpens those too, and the case has none.
- A fully clear pixel still counts a little in its High Pass, by up to 3e-5. In ours it does not.
- Local Threshold treats the last column of a picture as if it had other surroundings. Ours does
  not, and the cases that blur have a flat colour there.
- Distance Map's upper threshold does not limit what counts as light. It only multiplies the
  distances, when they are normalized or averaged over several thresholds. Ours leaves an average in
  pixels, and scales only where asked to normalize.

By hand on 2026-12-23, GIMP also opened a PNG file `images` wrote in each of its eight modes, with
every sample equal, and three animated GIFs, with every frame and its delay.

## Regenerating

On a Debian or Ubuntu machine with an amd64 processor and NumPy, as root, from this directory:

```sh
sh prepare_gimp.sh /opt/gimp
python3 record.py /opt/gimp
```

The PNG files hold the time they were made, and GIMP's 16-bit greys can differ by 1 from one run to
the next, so a second run changes those files even when nothing else has changed. About one run in
twenty, GIMP also equalizes `dull.png` in 8 bits differently, by up to 5 steps in 33 of its 2304
numbers. `spread.npy` holds the usual result, so run it again if that case alone fails.
