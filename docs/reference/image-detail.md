# Image detail, edges and noise

`images.filters` finds, strengthens or removes the detail in a picture from [`images`](images.md)
with the tools of GIMP's Filters menus Enhance, Edge-Detect, Noise and Generic. [Image filters and
layers](image-filters.md) explains what holds for all filters: a picture goes in, and a new one of
the same mode comes out. Three of these measure and give a picture of numbers. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`unsharp_mask(image, radius=3.0, amount=0.5, threshold=0.0)`](#sharpening) | Sharpens |
| [`high_pass(image, radius=4.0, contrast=1.0)`](#sharpening) | The fine detail alone, on grey |
| [`noise_reduction(image, strength=3.0, levels=4)`](#noise-and-detail-by-size) | Takes grain away |
| [`wavelet_decompose(image, levels=5)`](#noise-and-detail-by-size) | A list of pictures, one for each size of detail |
| [`symmetric_nearest_neighbor(image, radius=2)`](#noise-and-detail-by-size) | Smooths and keeps edges |
| [`deinterlace(image, keep_even=True)`](#noise-and-detail-by-size) | Mends the comb in frames of old video |
| [`nl_filter(image, smoother=Smoother.TRIMMED_MEAN, alpha=0.3, radius=1.0)`](#noise-and-detail-by-size) | Smooths, takes out dots, or sharpens |
| [`antialias(image)`](#edges) | Makes stepped edges smooth |
| [`edge(image, algorithm=Edge.SOBEL, amount=2.0, border=Border.CLAMP)`](#edges) | Edges, in one of six ways |
| [`sobel(image, across=True, down=True, keep_sign=False)`](#edges) | How fast the light changes |
| [`laplace(image)`](#edges) | Thin lines along the edges |
| [`difference_of_gaussians(image, narrow=1.0, wide=2.0)`](#edges) | Detail between two sizes |
| [`image_gradient(image)`](#edges) | Measures how steep each place is, and which way |
| [`neon(image, radius=5.0, strength=2.0)`](#edges) | Edges as glowing tubes on black |
| [`dilate(image, steps=1)`, `erode(image, steps=1)`](#shapes) | Light or dark shapes grow |
| [`distance_map(image, low=0.0, metric=Metric.EUCLIDEAN, levels=0, is_open=True)`](#shapes) | Measures how far the nearest dark pixel is |
| [`normal_map(image, scale=10.0, flip=(False, False), full_range=False, tiled=False)`](#shapes) | Turns heights into directions, for games and renderers |
| [`rgb_noise(image, amounts=(0.2, 0.2, 0.2), alpha=0.0, normal=True, multiplied=False, seed=0)`](#adding-noise) | Adds grain |
| [`hsv_noise(image, hue=6.0, saturation=0.1, value=0.1, dulling=2, seed=0)`](#adding-noise) | A little other colour in each pixel |
| [`lch_noise(image, lightness=10.0, chroma=10.0, hue=6.0, dulling=2, seed=0)`](#adding-noise) | The same, as strong to the eye in dark places as in light ones |
| [`hurl(image, share=0.5, seed=0)`](#adding-noise) | Random colours at random places |
| [`pick`, `slur`](#adding-noise)`(image, share=0.5, repeat=1, seed=0)` | Colours move to a neighbour, or run down |
| [`spread(image, across=5, down=5, seed=0)`](#adding-noise) | Frosted glass |

## Sharpening

`unsharp_mask` moves each pixel away from its Gaussian blur of `radius` pixels, by `amount` times
the difference, on light. `threshold` leaves alone what differs less than it, such as noise in a
sky.

`high_pass` gives what a blur takes away, around a middling grey. Lay it over the picture with
`with_layer` and `Blend.OVERLAY` to sharpen, where the opacity sets how much.

## Noise and detail by size

This program takes most of the noise out of a dark picture:

```python
from images import Image
from images.filters import noise_reduction, rgb_noise


def main() -> Raises[None, ValueError]:
    steps: Array[f32, 2] = Array.zeros((200, 300), f32)
    for column in range(300):
        steps[:, column] = f32(0.2 if column < 150 else 0.6)
    clean = Image.fromarray(steps)
    noisy = rgb_noise(clean, (0.1, 0.1, 0.1), seed=7)
    print(f"before {off(noisy, clean):.4f}")
    for strength in [1.0, 2.0, 3.0]:
        print(f"strength {strength} {off(noise_reduction(noisy, strength), clean):.4f}")


def off(image: Image, clean: Image) -> f64:
    """How far `image` is from `clean`: the root mean square."""
    return f64(((image.to_array(f32) - clean.to_array(f32)) ** 2).mean() ** 0.5)
```

It prints:

```text
before 0.0502
strength 1.0 0.0204
strength 2.0 0.0134
strength 3.0 0.0163
```

The strongest is not the closest here: it also rounds the step in the middle a little.

- `noise_reduction` measures the noise itself, in the finest detail, and so needs no profile of the
  camera. It takes the noise to be about as strong everywhere and different from pixel to pixel. A
  picture that was scaled, or saved as JPEG, keeps more of it.
- `wavelet_decompose` gives detail one pixel wide, then two, four and so on, and last what is left.
  The numbers of all parts add up to the picture's, so a part may be strengthened, weakened or left
  out before they are added. The parts are pictures of the mode `"L;F"` or `"RGB;F"`, as detail is
  below 0 where it is darker than what is around it.
- `symmetric_nearest_neighbor` compares each two pixels that lie opposite each other and takes the
  one more like the middle.
- `nl_filter` takes the means of seven hexagons, one in the middle of the pixel and six around it,
  which reach over all eight neighbours at a `radius` of 1. `Smoother.TRIMMED_MEAN` leaves out the
  highest and lowest and takes out dots at an `alpha` of 1. `Smoother.OPTIMAL` smooths only where
  the seven differ no more than noise of that strength, and `Smoother.SHARPEN` sharpens.
- `deinterlace` throws half of the rows away and fills them in from those above and below.

## Edges

- `edge` compares the sRGB numbers around each pixel, for each channel by itself. `Edge` names the
  ways: `SOBEL`, `PREWITT`, `GRADIENT`, `ROBERTS`, `DIFFERENTIAL` and `LAPLACE`. The first two look
  at all eight pixels around and are least disturbed by noise. Each adds up the pixels with the
  plain weights of the textbooks and multiplies by `amount`, so `GRADIENT` beside a step of 10
  numbers gives 10 at an `amount` of 1, and `SOBEL` 40.
- `sobel` gives the slope of the light. With one direction and `keep_sign` a rise is lighter than
  the middle and a fall darker.
- `laplace` draws lines one pixel wide, as bright as the step they follow is high. Blur a noisy
  picture first.
- `difference_of_gaussians` finds spots of about the size between its two radii. Those darker than
  what is around them are below 0, which only a mode that ends in `";F"` can hold.
- `image_gradient` measures, and gives two pictures of the mode `"L;F"`: the difference between the
  pixels on the two sides, and the direction towards the darker side in radians, clockwise from the
  right.
- `neon` shows how steep each colour is after a Gaussian blur of `radius` pixels, on black. At a
  `strength` of 1 an edge from black to white is just white.
- `antialias` is for a picture drawn without half-covered pixels. It lets each line of just the same
  colour go on inside the pixels it passes. A photograph hardly changes. This smooths a disc:

```python
from images import Image
from images.filters import antialias


def main() -> Raises[None, ValueError]:
    icon = Image.new("RGB", (16, 16), "white")
    icon.ellipse((2, 2, 13, 13), "navy")
    smooth = antialias(icon)
    print("before", [icon.getpixel((x, 3))[0] for x in range(3, 8)])
    print("after ", [smooth.getpixel((x, 3))[0] for x in range(3, 8)])
```

It prints:

```text
before [255, 0, 0, 0, 0]
after  [242, 130, 0, 0, 0]
```

For arrays of measurements use [`ndimage`](ndimage.md), which has no colours or light to
think of.

## Shapes

`distance_map` gives numbers, too. This finds the widest place in a shape:

```python
from images import Image
from images.filters import distance_map, erode
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    size = (120, 80)
    blobs = Selection.ellipse(size, (10, 10, 60, 60)) | Selection.ellipse(size, (70, 30, 100, 60))
    picture = blobs.to_image()
    far = distance_map(picture, 0.2).to_array(f32)[:, :, 0].copy()
    print(f"the widest circle has a radius of {far.max():.1f} pixels")
    small = erode(picture, 12).to_array(u8)
    print("left after 12 steps:", (small > u8(127)).sum(), "pixels")
```

It prints:

```text
the widest circle has a radius of 24.4 pixels
left after 12 steps: 240 pixels
```

The smaller of the two shapes is gone after that.

- `distance_map` takes a pixel for dark when its light is `low` or less. `Metric` says how to
  measure: `EUCLIDEAN` straight across, `MANHATTAN` in steps along rows and columns, and `CHEBYSHEV`
  with diagonal steps as well. `is_open=False` takes everything past the edges for dark.
- `dilate` and `erode` give a pixel the whole colour of the lightest or darkest one around it, so no
  new colour appears. One after the other they remove small specks and leave large shapes as they
  were.
- `normal_map` takes light places for high ones and gives the direction in which each place faces.

## Adding noise

A `seed` starts the random numbers. The same seed gives the same picture again, on any number of
cores, and another seed another picture.

`rgb_noise` adds numbers whose standard deviation is half the amount. `hurl` replaces whole pixels.
`pick`, `slur` and `spread` only move colours that are there.

`hsv_noise` turns the hue of each pixel by up to `hue` degrees and moves its saturation and value,
each from 0 to 1, up or down. `lch_noise` does so in CIE LCh, where equal steps look about equally
large and white has a lightness of 100. A `dulling` from 1 to 8 leaves fewer and fewer pixels that
move far. A grey has no hue and only gets lighter or darker.

## Errors

| What went wrong | Error |
| --- | --- |
| A radius below 0 or above 1,000,000 pixels, a share outside 0 to 1, too many steps or levels, or a setting that is infinite or not a number | `ValueError`, which names the setting |
| `sobel` in neither direction | `ValueError`: `across or down must be True` |

## What differs from GIMP

Most filters under [Edges](#edges), those under [Shapes](#shapes), `unsharp_mask` and `high_pass`
are compared with what GIMP 3.2.2 makes of small pictures, and agree within 0.00001 on a scale of 1.
The others follow published methods and GIMP's manual, and give other results than GIMP:

- `edge` multiplies the plain sums of the masks in Gonzalez and Woods, "Digital Image Processing",
  by `amount`. `PREWITT` and `LAPLACE` give what GIMP gives, `SOBEL` does at an `amount` of 1, and
  `GRADIENT`, `ROBERTS` and `DIFFERENTIAL` are weaker than GIMP's for the same `amount`.
- `laplace` finds the zero crossings of Marr and Hildreth (1980), and its lines are twice as bright
  as GIMP's.
- `noise_reduction` is Donoho's way with wavelets, and `wavelet_decompose` the B3 spline transform
  that astronomers use. Both are checked against NumPy.
- `symmetric_nearest_neighbor` looks at every pair in its square, where GIMP takes one or two.
- `spread` takes a colour from another place, where GIMP swaps the two.
- `antialias` is Mazzoleni's Scale3x, which GIMP's manual names, and then the mean of the nine.
- `nl_filter`, `neon`, `hsv_noise` and `lch_noise` do what GIMP's manual says in words. Their
  numbers are our own, so the same settings give another strength. The manual says that HSV Noise
  only adds saturation and value; here they fall as often as they rise.
- For Red Eye Removal there is [`remove_red_eye`](image-colors.md#photographs).

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source or the measurement behind each.

## Cost

Seconds on 4 cores for a drawn picture of 24 million 8-bit RGB pixels, at the usual settings:

| Function | Seconds |
| --- | --- |
| `hurl`, `pick`, `slur`, `spread` | 0.2 |
| `edge`, `dilate`, `erode` | 0.1 |
| `sobel`, `laplace`, `image_gradient` | 0.2, 0.3, 0.4 |
| `unsharp_mask`, `high_pass`, `rgb_noise` | 0.4, 0.6, 0.5 |
| `symmetric_nearest_neighbor` | 0.6 |
| `difference_of_gaussians` | 0.5 |
| `distance_map` | 1.3 |
| `normal_map` | 0.2 |
| `noise_reduction` | 0.4 |
| `deinterlace` | 0.1 |
| `wavelet_decompose` into 3 sizes | 0.6 |
| `hsv_noise`, `neon` | 0.6, 1.1 |
| `antialias`, `lch_noise`, `nl_filter` | 1.9, 2.0, 3.0 |

Most hold the picture as 64-bit floats, twice or more, and need about 3 GB. The five filters that
add or stir noise need no more than one or two copies of the picture, and for pictures of 8 or 16
bits `deinterlace`, `symmetric_nearest_neighbor`, `sobel` and `laplace` one or two and
`image_gradient` and `normal_map` 0.2 GB. For floats too `edge`, `laplace` and `image_gradient` hold
no other copy of the picture. `wavelet_decompose` into 3 sizes needs 2.3 GB, half of it
for the result, and 0.3 GB more for each further size.

Four others need less, as they take the light of a sample from a table and hold no copy of the blur.
For pictures of 8 bits that is 0.3 GB beside the picture for `edge`, up to 1 GB for `unsharp_mask`
and `high_pass`, and 1.5 GB for `difference_of_gaussians`. `edge` counts in whole numbers, for an
`amount` up to 1000. `noise_reduction` works through a large picture a few rows at a time and takes
0.7 GB beside it. With 16 bits `edge` takes 0.3 seconds, `high_pass` 0.7 and
`difference_of_gaussians` 0.6. With floats `edge`, `laplace` and `image_gradient` take 0.5 to 0.7
seconds, `difference_of_gaussians` 1.1 and `high_pass` 2.4.
