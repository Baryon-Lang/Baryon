# Image fills

`images.fills` fills a picture from [`images`](images.md), or a part of it, with a colour, a
gradient or a pattern, as GIMP's Bucket Fill and Gradient tools do. It is a **preview**: a later
release may change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.16 lists what follows.

| Name | What it does |
| --- | --- |
| [`Gradient(stops, start, end, shape=Shape.LINEAR, spread=Spread.PAD)`](#gradients) | Colours that run into each other |
| [`render(size)`](#gradients) | A gradient as a picture |
| [`tiled(tile, size, offset=(0, 0))`](#patterns) | A small picture repeated over a large one |
| [`color_by_brightness(image, stops, repeats=1.0)`](#colours-by-brightness) | A picture in the colours of a gradient, by how bright each pixel is |
| [`fill(image, paint, selection=None, mode=Blend.NORMAL, opacity=1.0)`](#filling) | The picture with a colour, a gradient or a pattern in it |

## Gradients

This program fades a sky from blue to orange and puts a glow in it:

```python
from images import Image
from images.fills import Gradient, Shape, fill


def main() -> Raises[None, OSError | ValueError]:
    size = (300, 200)
    dusk = Gradient([(0.0, "#10204a"), (0.6, "#7a4a78"), (1.0, "orange")], (0.0, 0.0), (0.0, 200.0))
    sky = dusk.render(size).convert("RGB")
    glow = Gradient([(0.0, "white"), (0.2, "#ffffcc"), (1.0, "#ffffcc00")], (200.0, 120.0),
        (260.0, 120.0), Shape.RADIAL)
    sky = fill(sky, glow.render(size))
    sky.save("dusk.png")

    pixels = sky.to_array(u8)
    for name, x, y in [("top", 10, 0), ("bottom", 10, 199), ("sun", 200, 120)]:
        print(name, pixels[y, x, :])
```

```text
top [16 32 74]
bottom [254 164   1]
sun [255 255 252]
```

Each stop is a place from 0, the start, to 1, the end, and a colour. Two stops at one place make a
sharp edge. `start` and `end` are in pixels from the top left corner of the picture.

| `shape` | How the colours run |
| --- | --- |
| `Shape.LINEAR` | Straight from the start to the end |
| `Shape.RADIAL` | In circles around the start; the end is on the last one |
| `Shape.SQUARE` | In squares around the start; the end is in the middle of a side of the last one, so it also turns them |
| `Shape.CONIC` | Once around the start, clockwise, from the direction of the end |
| `Shape.SPIRAL` | Around and outward from the start. The arms are as far apart as start and end |

| `spread` | Before the start and past the end |
| --- | --- |
| `Spread.PAD` | The first and the last colour |
| `Spread.REFLECT` | The gradient backwards, then forwards again |
| `Spread.REPEAT` | The gradient from its start again |

A conic gradient has no such places, and a spiral always repeats.

Between two stops the sRGB numbers change evenly, with alpha multiplied in. That is what browsers do
with the gradients of CSS, so the same stops look the same on a web page. `render` gives floats,
mode `"RGBA;F"`, so a slow gradient is not rounded before it is laid on a picture of 16 bits.

## Filling

`fill` takes a colour or a picture as large as `image`, and a [selection](image-selections.md) to
keep to. For a bucket fill, select the region around a place:

```python
from images import Image
from images.fills import fill
from images.selections import Selection


def main() -> Raises[None, RuntimeError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((60, 90), u8)
    paper = Image.fromarray(blank).convert("RGB")
    paper.rectangle((0, 0, 89, 59), fill="white")
    paper.rectangle((20, 10, 60, 40), fill="black")
    paper.rectangle((25, 15, 55, 35), fill="white")
    filled = fill(paper, "teal", Selection.region(paper, (40, 25), 5.0))
    pixels = filled.to_array(u8)
    for name, x, y in [("inside", 40, 25), ("rim", 22, 25), ("outside", 5, 5)]:
        print(name, pixels[y, x, :])
```

```text
inside [  0 128 128]
rim [0 0 0]
outside [255 255 255]
```

`mode` is a [`Blend`](image-filters.md). `fill` with a picture is
[`with_layer`](image-filters.md) with its arguments in the order a fill needs.

## Patterns

`tiled` puts a small picture side by side until the size is reached. A
[brush](image-brushes.md) can paint with it, by filling its stroke. `Editor.fill` lays one on a
[layer](image-editing.md#a-part-of-the-picture).

```python
from images import Image
from images.brushes import Brush
from images.fills import fill, tiled
from images.paths import Path


def main() -> Raises[None, ValueError]:
    check: Array[u8, 2] = Array.zeros((4, 4), u8)
    check[:2, :2] = 255
    check[2:, 2:] = 255
    blank: Array[u8, 2] = Array.zeros((12, 16), u8)
    paper = Image.fromarray(blank + 128)
    stroke = Brush(8.0, hard=True).stroke(paper.size, Path.from_svg("M 0 6 H 16"))
    print(fill(paper, tiled(Image.fromarray(check), paper.size), stroke).to_array(u8)[:, :, 0])
```

```text
[[128 128 128 128 128 128 128 128 128 128 128 128 128 128 128 128]
 [128 128 128 128 128 128 128 128 128 128 128 128 128 128 128 128]
 [  0   0 255 255   0   0 255 255   0   0 255 255   0   0 255 255]
 [  0   0 255 255   0   0 255 255   0   0 255 255   0   0 255 255]
 [255 255   0   0 255 255   0   0 255 255   0   0 255 255   0   0]
 [255 255   0   0 255 255   0   0 255 255   0   0 255 255   0   0]
 [  0   0 255 255   0   0 255 255   0   0 255 255   0   0 255 255]
 [  0   0 255 255   0   0 255 255   0   0 255 255   0   0 255 255]
 [255 255   0   0 255 255   0   0 255 255   0   0 255 255   0   0]
 [255 255   0   0 255 255   0   0 255 255   0   0 255 255   0   0]
 [128 128 128 128 128 128 128 128 128 128 128 128 128 128 128 128]
 [128 128 128 128 128 128 128 128 128 128 128 128 128 128 128 128]]
```

## Colours by brightness

`color_by_brightness(image, stops, repeats=1.0)` gives each pixel the colour that its brightness has
among `stops`, black the first and white the last. With `repeats` it goes through them that many
times, which shows bands of equal height or, on a [fractal](image-render.md#fractals), of equal
count. The simpler [`gradient_map`](image-colors.md#other-colours-by-brightness) of `images.filters`
takes colours without places, goes by lightness and keeps the picture's mode.

```python
from images import Image
from images.fills import color_by_brightness


def main() -> Raises[None, ValueError]:
    photo = Image.fromarray(Array([[0, 64, 128, 255]]).astype(u8))
    warm = color_by_brightness(photo, [(0.0, "navy"), (0.5, "orange"), (1.0, "white")])
    print(warm.convert("RGB").to_array(u8)[0, :, :])
```

```text
[[  0   0 128]
 [128  83  64]
 [255 165   1]
 [255 255 255]]
```

## Errors

| What went wrong | Error |
| --- | --- |
| No stop, a stop outside 0 to 1, or stops that are not in order | `ValueError` |
| A `start` or `end` that is not finite, or both at one place | `ValueError` |
| A colour that cannot be read, or an `opacity` outside 0 to 1 | `ValueError` |
| A picture or a selection whose size is not that of `image` | `ValueError` |
| A size below 1 by 1, or a tile without pixels | `ValueError` |

## Cost

On 4 cores and 24 million pixels, `render` takes 0.4 seconds for a linear gradient and 0.6 for a
conic one. `fill` takes 1.5 to 3 seconds for the whole picture, and 0.1 for a small selection, since
only the box around that is mixed.

## Coming

Gradients that follow the outline of a selection, and dithering. Gradients and patterns from files
are under [Image resources](image-resources.md).
