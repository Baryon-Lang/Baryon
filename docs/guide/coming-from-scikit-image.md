# Coming from scikit-image

Baryon has the functions scikit-image's tutorials use most, under scikit-image's names, in one
module: `images.analysis`. This page does the jobs of its user guide and first gallery examples,
each as a program you can run. The module is a **preview**, which [1.0.0 does not
promise](../reference/README.md#what-100-promises) to keep as it is: a later release may change its
names and forms.

Three things change in every program:

- **One import.** `from skimage.filters import threshold_otsu` and `from skimage.measure import
  label` become `from images.analysis import label, threshold_otsu`.
  [A table](../reference/image-analysis.md#where-each-name-went) has every import line.
- **Pictures are opened by `images`.** `Image.open("coins.png").convert("L")` is the picture and
  `.to_array(u8)[:, :, 0].copy()` its numbers: rows, then columns, from 0 to 255.
- **The statements go in `main`**, whose first line says which errors may end the program:
  `OSError` for a file that cannot be read, `ValueError` for a setting that makes no sense and
  `RuntimeError` from the filters.

SciPy's own functions, which many of those programs use too, are in
[`ndimage`](../reference/ndimage.md) under SciPy's names.

## Find and measure objects

The gallery's "Label image regions": a threshold parts the coins from the ground, `closing` fills
gaps, `clear_border` drops what the edge cuts, `label` numbers the rest and `regionprops` measures
them. The program draws its own coins, so that it runs as it is. Yours starts at `Image.open`.

File `coins/main.byn`:

```python
from images import Image
from images.analysis import (
    clear_border, closing, footprint_rectangle, label, regionprops, threshold_otsu,
)


def coins() -> Raises[Array[u8, 2], OSError | ValueError]:
    """Four coins on a dark table, the last one cut by the edge."""
    table = Image.new("L", (160, 120), 40)
    table.ellipse((10, 15, 50, 55), fill="#c8c8c8")
    table.ellipse((70, 20, 100, 50), fill="#b4b4b4")
    table.ellipse((40, 70, 80, 110), fill="#d2d2d2")
    table.ellipse((130, 90, 170, 130), fill="#bebebe")
    return table.to_array(u8)[:, :, 0].copy()


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    image = coins()
    level = threshold_otsu(image)
    mask = closing(image > u8(level), footprint_rectangle((3, 3)))
    labels = label(clear_border(mask))
    print(f"above {level}: {labels.max()} coins")
    for coin in regionprops(labels, image):
        row, column = coin.centroid
        print(f"{coin.label}: {coin.area:.0f} pixels at ({row:.1f}, {column:.1f}), "
              f"{coin.axis_major_length:.1f} across, brightness {coin.intensity_mean:.0f}")
```

```text
$ baryon run coins
above 40.0: 3 coins
1: 1313 pixels at (35.0, 30.0), 40.9 across, brightness 200
2: 749 pixels at (35.0, 85.0), 30.9 across, brightness 180
3: 1313 pixels at (90.0, 60.0), 40.9 across, brightness 210
```

`label` joins pixels that touch at a corner, as scikit-image's does; `ndimage.label` does not, as
SciPy's does not.

## Cut along the edges

The user guide's segmentation tutorial finds coins two ways. Canny's edges, filled in, work when
each outline closes. The watershed always gives whole objects: mark what is surely ground and what
is surely coin, and let the two grow until they meet on the steepest line.

File `edges/main.byn`:

```python
from images import Image
from images.analysis import canny, gaussian, label, remove_small_objects, sobel, watershed
from ndimage import binary_fill_holes


def coins() -> Raises[Array[u8, 2], OSError | ValueError]:
    """Coins on a table that is brighter towards the right."""
    table = Image.new("L", (160, 120), 0)
    table.ellipse((10, 15, 50, 55), fill="#787878")
    table.ellipse((70, 20, 100, 50), fill="#646464")
    table.ellipse((40, 70, 80, 110), fill="#828282")
    table.ellipse((110, 60, 114, 64), fill="#787878")
    pixels = table.to_array(u8)[:, :, 0].copy()
    for row in range(120):
        for column in range(160):
            pixels[row, column] += u8(30 + column // 4 + (row * 7 + column * 13) % 9)
    return pixels


def main() -> Raises[None, IndexError | OSError | RuntimeError | ValueError]:
    image = coins()

    edges = canny(gaussian(image, 1.0))
    filled = binary_fill_holes(edges)
    cleaned = remove_small_objects(filled, max_size=40)
    print("from edges:", label(cleaned).max(), "coins")

    markers: Array[int, 2] = Array.zeros((120, 160), dtype=int)
    markers[image < 80] = 1
    markers[image > 140] = 2
    basins = watershed(sobel(image), markers)
    print("by watershed:", label(basins == 2).max(), "coins and specks,",
          (basins == 2).sum(), "pixels")
```

```text
$ baryon run edges
from edges: 3 coins
by watershed: 4 coins and specks, 3396 pixels
```

## Part objects that touch

The gallery's "Watershed segmentation": two discs that overlap are one object to `label`. The
distance to the ground has a peak in the middle of each, and a watershed from the peaks cuts between
them.

File `touching/main.byn`:

```python
from images import Image
from images.analysis import label, peak_local_max, regionprops, watershed
from ndimage import distance_transform_edt


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    drawing = Image.new("L", (80, 80), 0)
    drawing.ellipse((12, 12, 44, 44), fill="#ffffff")
    drawing.ellipse((32, 28, 72, 68), fill="#ffffff")
    mask = drawing.to_array(u8)[:, :, 0].copy() > 0
    print("objects touching:", label(mask).max())

    distance = distance_transform_edt(mask)
    peaks = peak_local_max(distance, min_distance=10, labels=label(mask))
    markers: Array[int, 2] = Array.zeros((80, 80), dtype=int)
    for k in range(peaks.shape[0]):
        markers[peaks[k, 0], peaks[k, 1]] = k + 1
    for part in regionprops(watershed(-distance, markers, mask=mask)):
        print(part.label, part.bbox, f"{part.area:.0f}")
```

```text
$ baryon run touching
objects touching: 1
1 (28, 32, 69, 73) 1286
2 (12, 12, 45, 45) 801
```

`mask[tuple(coords.T)] = True` is written as the loop above.

## Bring out a dull picture

The gallery's "Histogram Equalization" and "Gamma and log contrast adjustment". A stretch between
two percentiles, an even histogram and a gamma curve each make a dull picture clearer.

File `dull/main.byn`:

```python
from images import Image
from images.analysis import adjust_gamma, equalize_hist, img_as_ubyte, rescale_intensity
from stats import percentile


def main() -> Raises[None, OSError | ValueError]:
    dull: Array[u8, 2] = Array.zeros((60, 90), dtype=u8)
    for row in range(60):
        for column in range(90):
            dull[row, column] = u8(100 + column // 3 + (row * column) % 7)
    pixels: Array[f64, 1] = Array.zeros(60 * 90)
    for row in range(60):
        pixels[row * 90:row * 90 + 90] = dull[row, :].astype(f64)

    stretched = rescale_intensity(dull, (percentile(pixels, 2.0), percentile(pixels, 98.0)))
    even = img_as_ubyte(equalize_hist(dull))
    darker = adjust_gamma(dull, 2.0)
    print("dull     ", dull.min(), dull.max())
    print("stretched", stretched.min(), stretched.max())
    print("even     ", even.min(), even.max())
    print("darker   ", darker.min(), darker.max())
    Image.fromarray(stretched).save("clear.png")
```

```text
$ baryon run dull
dull      100 135
stretched 0 255
even      4 255
darker    39 71
```

## Draw the result

`find_contours` gives the outlines as points, `label2rgb` a colour for each object, and
`mark_boundaries` lines round them. The last two give floats from 0 to 1, as in scikit-image;
`img_as_ubyte` makes bytes of them for `Image.fromarray`.

File `drawn/main.byn`:

```python
from images import Image
from images.analysis import find_contours, img_as_ubyte, label, label2rgb, mark_boundaries


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    drawing = Image.new("L", (90, 60), 30)
    drawing.ellipse((8, 10, 38, 40), fill="#c8c8c8")
    drawing.rectangle((50, 20, 80, 50), fill="#a0a0a0")
    image = drawing.to_array(u8)[:, :, 0].copy()

    for outline in find_contours(image, 100.0):
        print(outline.shape[0], "points from", outline[0, 0], outline[0, 1])

    labels = label(image > 100)
    Image.fromarray(img_as_ubyte(label2rgb(labels, image))).save("objects.png")
    framed = Image.fromarray(img_as_ubyte(mark_boundaries(image, labels)))
    framed.save("outlines.png")
    print(framed.size, framed.mode, framed.getpixel((50, 19)))
```

```text
$ baryon run drawn
125 points from 40.588235294117645 26.0
125 points from 50.46153846153846 80.0
(90, 60) RGB [255, 255, 0]
```

## Turn, clean and compare

`transform`, `restoration`, `metrics` and `feature` are in the same module. `rotate` and `resize` give
floats from 0 to 1, whatever they were given. `random_noise` takes the seed as `rng`, and the same seed
always gives the same noise.

File `cleaned/main.byn`:

```python
from images import Image
from images.analysis import (
    denoise_tv_chambolle, img_as_float, img_as_ubyte, peak_signal_noise_ratio, random_noise,
    resize, rotate, skeletonize,
)


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    drawing = Image.new("L", (90, 60), 30)
    drawing.rectangle((20, 10, 34, 50), fill="#c8c8c8")
    drawing.rectangle((20, 36, 70, 50), fill="#c8c8c8")
    image = img_as_float(drawing.to_array(u8)[:, :, 0].copy())

    noisy = random_noise(image, var=0.01, rng=1)
    clean = denoise_tv_chambolle(noisy, weight=0.15)
    print(f"noisy {peak_signal_noise_ratio(image, noisy):.1f} dB, "
          f"cleaned {peak_signal_noise_ratio(image, clean):.1f} dB")

    turned = rotate(clean, 30.0, resize=True)
    print("turned", turned.shape, "small", resize(turned, (40, 45)).shape)
    print("skeleton of", skeletonize(clean > 0.45).sum(), "pixels")
    Image.fromarray(img_as_ubyte(turned)).save("turned.png")
```

```text
$ baryon run cleaned
noisy 20.7 dB, cleaned 31.9 dB
turned (97, 108) small (40, 45)
skeleton of 64 pixels
```

## What is not here yet

Colour spaces beyond grey and `rgb2hsv`, matching features between pictures, blobs, the Hough
transforms, superpixels, wavelets, registration and stacks of pictures. `from skimage import ...` says where to look.
[The reference](../reference/image-analysis.md) lists every function, and where a result can differ
from scikit-image's.
