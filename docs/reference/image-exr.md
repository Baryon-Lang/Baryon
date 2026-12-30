# OpenEXR files

`images.exr` reads and writes the channels of OpenEXR files, in which renderers and film studios
keep light, and turns that light into what a screen shows. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is, and a later release may
change its names and forms.

An ordinary picture has red, green and blue from 0 to 1. An **OpenEXR** file (`.exr`) holds floats
of 16 or 32 bits without an end, so a lamp can be a thousand times as bright as the wall beside it.
It can hold more **channels** than a picture has: how far away each pixel is, which object it
shows, or the light of each lamp alone.

| Name | What it does |
| --- | --- |
| [`Image.open("a.exr")`](#a-picture) | Its picture, in floats, in light |
| [`to_screen(image, *, stops=0.0)`](#a-picture) | That picture as a screen shows it |
| [`to_light(image)`](#a-picture) | The opposite: light for a file |
| [`image.save("a.exr")`](#a-picture) | A file with a picture of floats |
| [`parts_in(path)`](#channels) | What the file holds, without its pixels: a list of `Part` |
| [`load_channels(path, names, *, part=0, max_pixels=178_956_970)`](#channels) | Channels by name, as an array |
| [`save_channels(path, names, samples, *, half=False, corner=(0, 0), shown_size=None, compress_level=4)`](#channels) | A file with any channels |

## A picture

The numbers of such a file are **light**: twice the number is twice the light. Those of a PNG or
JPEG file, and what the rest of the library works with, are sRGB, in which a grey of 0.5 is a fifth
of the light of white. `to_screen` turns one into the other, and `to_light` turns it back:

```python
from images import Image
from images.exr import to_light, to_screen


def main() -> Raises[None, OSError | ValueError]:
    # A wall that gets lighter, and a lamp of twelve times the light of white.
    light: Array[f32, 3] = Array.zeros((2, 5, 3), f32)
    for column in range(5):
        light[:, column, :] = f32(column) * 0.125
    light[0, 4, :] = f32(12.0)
    Image.fromarray(light).save("wall.exr")

    image = Image.open("wall.exr")
    print(image.mode, image.to_array(f32)[0, :, 0])
    print(to_screen(image).convert("RGB").to_array(u8)[0, :, 0])
    print(to_screen(image, stops=1.0).convert("RGB").to_array(u8)[0, :, 0])

    photo = Image.new("RGB", (4, 4), "#808080")
    to_light(photo).save("grey.exr")
    print(Image.open("grey.exr").to_array(f32)[0, 0, 0])
```

It prints:

```text
RGB;F [ 0.     0.125  0.25   0.375 12.   ]
[  0  99 137 165 255]
[  0 137 188 225 255]
0.21586053
```

`stops` exposes the picture longer, as a camera does: each stop doubles the light. What is brighter
than white stays above 1 in floats, and is cut off in 8 or 16 bits.
[`tone_map`](image-range.md#a-wide-range) of `to_screen(image)` brings it back. To go on in an
[`Editor`](image-editing.md), start it with `Editor.from_image(to_screen(image))`.

- `Image.open` gives the channels `R`, `G` and `B`, or `Y`, and `A` as alpha. When all channels are
  of layers, such as `beauty.R`, it is the first layer that has them. `page=1` opens the second
  part of a file.
- The colours in a file are multiplied by their alpha. `Image.open` divides them by it and
  `Image.save` multiplies them, so the colour of what is clear all through is lost.
- The picture is as large as it is to be shown. Where the file has no pixels it is 0.
- `Image.save` takes the modes of floats, `"L;F"` to `"RGBA;F"`, and stores 32 bits, so
  everything else opens again the same. For 16 bits use `save_channels` with `half=True`.
- `to_screen` takes red, green and blue for those of sRGB, as nearly every file has them.
  `Part.primaries` says when a file has others.

## Channels

```python
from images.exr import load_channels, parts_in, save_channels


def main() -> Raises[None, OSError | ValueError]:
    # Red, green and blue of one lamp, and how far away each pixel is.
    samples: Array[f32, 3] = Array.zeros((3, 4, 4), f32)
    samples[:, :, 0] = f32(0.8)
    for row in range(3):
        samples[row, :, 3] = 10.0 + f32(row)
    names = ["lamp.R", "lamp.G", "lamp.B", "Z"]
    save_channels("scene.exr", names, samples, half=True)

    for part in parts_in("scene.exr"):
        print(part.channels, part.size)
    held = load_channels("scene.exr", ["Z", "lamp.R"])
    print(held.shape, held[:, 0, 0], held[0, 0, 1])
```

It prints:

```text
['Z', 'lamp.B', 'lamp.G', 'lamp.R'] (4, 3)
(3, 4, 2) [10. 11. 12.] 0.7998047
```

`load_channels` gives rows, columns and the channels in the order you ask for them, as stored:
nothing is divided by alpha. It reads the whole part each time, so ask for several channels at once.
Whole numbers, such as those of objects, become floats, exact up to 16,777,216.

A `Part` has these fields:

| Field | Holds |
| --- | --- |
| `name` | The name of the part, often empty |
| `channels` | The names of its channels, in the order of their letters |
| `size` | The width and height of what has pixels, and of what `load_channels` gives |
| `corner` | Where that starts in the picture, counted to the right and down. It can lie outside |
| `shown_size` | The width and height of the picture as it is to be shown |
| `primaries` | The x and y (CIE 1931) of its red, green, blue and white, eight numbers, or an empty list |

`save_channels` stores 32 bits, or with `half=True` the nearest number of 16 bits: three digits,
from 0.00006 up to 65,504, in half the room. Every reader takes `R`, `G`, `B` and `A` for the
picture, its colours multiplied by the alpha.

## What a file may hold

| | Opens | Is an `OSError` that says so |
| --- | --- | --- |
| Numbers | Floats of 16 and 32 bits, whole numbers of 32 | |
| Packing | None, RLE, ZIPS, ZIP, PIZ, PXR24, B44, B44A | DWAA, DWAB, HTJ2K, LJ2K, ZSTD |
| Layout | Lines and tiles, one part or several, the largest of pictures of several sizes | "Deep" pixels, and channels with fewer pixels than others, as in files of brightness and colour (`Y`, `RY`, `BY`) |

What opens gives the same numbers as the official library, OpenEXR 3.5.5. A file is written in
lines, packed with ZIP, or not at all with `compress_level=0`.

Seconds for a picture of 24 million pixels in red, green and blue, made with a noise as in a
photograph; the files that are opened have 16 bits:

| | 4 cores | 1 core |
| --- | --- | --- |
| `Image.open`, not packed | 0.08 | 0.21 |
| RLE | 0.11 | 0.35 |
| B44 | 0.12 | 0.38 |
| PIZ | 0.23 | 0.82 |
| ZIP | 0.31 | 1.1 |
| PXR24 | 0.31 | 1.1 |
| `to_screen`, `to_light` | 0.5 | 1.7 |
| `save_channels`, 16 bits | 1.4 | 4.4 |
| `image.save`, 32 bits, `compress_level=0` | 0.4 | 0.9 |
| `image.save`, 32 bits, `compress_level=4` | 2.8 | 9.9 |
| `image.save`, 32 bits, as it is | 6.4 | 24 |

`image.save` packs as tightly as for PNG unless told otherwise. `compress_level=4`, at which
`save_channels` and the official library pack, makes files a few percent larger.
