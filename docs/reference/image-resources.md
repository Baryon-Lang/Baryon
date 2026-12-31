# Image resources

`images.resources` reads palettes, gradients, patterns and brushes from files, in the formats GIMP
saves them in, and tables of colours. It writes palettes and brushes too. Baryon carries none of GIMP's own; you find them in its
folder, and many more on the web. It is a **preview**: a later release may change its names and
forms. [Roadmap](../../ROADMAP.md) 4.8.16 lists what follows.

| Name | What it gives |
| --- | --- |
| [`load_palette(path)`](#palettes) | The colours of a GPL file, each with its name |
| [`save_palette(path, colors, name="Palette", columns=0)`](#palettes) | Nothing: it writes such a file |
| [`load_gradient(path, foreground="black", background="white")`](#gradients) | The stops of a GGR file, for [`Gradient`](image-fills.md#gradients) |
| [`load_pattern(path)`](#patterns) | The picture in a PAT file, for [`tiled`](image-fills.md#patterns) |
| [`load_color_lookup(path)`](#tables-of-colours) | The table in a CUBE file, for [`Layer.adjust`](image-layers.md#adjustment-layers) |
| [`load_brush(path)`](#brushes) | The brush in a GBR or GIH file, a [`Stamp`](image-brushes.md#marks-from-pictures) |
| [`save_brush(path, stamp, name="Brush")`](#save-a-brush) | Nothing: it writes such a file |

## Palettes

A palette is a list of colours, each with a name, which may be empty. This program writes one and
reads it again:

```python
from images.resources import load_palette, save_palette


def main() -> Raises[None, OSError | ValueError]:
    colors = [("#c81e1e", "stop"), ("#ffbe00", "wait"), ("#008c46", "go")]
    save_palette("signals.gpl", colors, "Signals", columns=3)
    for color, name in load_palette("signals.gpl"):
        print(color, name)
```

```text
#c81e1e stop
#ffbe00 wait
#008c46 go
```

A colour is text that every function of [`images`](images.md) takes. Programs show the palette
under its name, in so many columns, or for 0 in as many as fit. A file holds no colour that lets
something through.

## Gradients

```python
from images.fills import Gradient
from images.resources import load_gradient
from pathlib import Path


def main() -> Raises[None, OSError | ValueError]:
    lines = [
        "GIMP Gradient", "Name: Rust", "2",
        "0.0 0.2 0.5 0.0 0.0 0.0 1.0 0.8 0.3 0.1 1.0 0 0 0 0",
        "0.5 0.75 1.0 0.8 0.3 0.1 1.0 1.0 1.0 1.0 1.0 0 0 0 3",
    ]
    Path("rust.ggr").write_text("\n".join(lines))
    stops = load_gradient("rust.ggr", background="khaki")
    for place, color in stops:
        print(place, color)
    Gradient(stops, (0.0, 0.0), (300.0, 0.0)).render((300, 40)).convert("RGB").save("rust.png")
```

```text
0.0 #000000ff
0.2 #66260dff
0.5 #cc4c1aff
0.5 #cc4c1aff
0.75 #de9953ff
1.0 #f0e68cff
```

A gradient file is made of pieces. Read are those whose colours run straight, with their middle
moved or not, and those that step. Some pieces take the colours chosen while painting: give them as
`foreground` and `background`. Colours are rounded to 8 bits a channel.

Not read are pieces that are curved, sinusoidal or spherical, since the description of the format
names these but does not say what they compute, and those that run through hues. Of the 78 gradients
that come with GIMP 2.10, 36 can be read.

## Patterns

`load_pattern("weave.pat")` is a picture in mode `"L"`, `"LA"`, `"RGB"` or `"RGBA"`. Lay it on with
`fill(photo, tiled(pattern, photo.size))`; [Patterns](image-fills.md#patterns) has a whole program.

## Brushes

`load_brush("chalk.gih")` is a [`Stamp`](image-brushes.md#marks-from-pictures) with the pictures and
the spacing of the file. All its settings can be changed: `chalk.size = 40.0`. Then paint with it,
`chalk.paint(photo, line, "white")`.

A GBR file holds one picture and a GIH file several. Those take turns, or are chosen by chance,
pressure, speed or direction, as the file says. By speed, the last picture is reached at 2,000
pixels a second; the format names no speed, so this is Baryon's own.

Not read are brushes that choose by several things at once or by the tilt of the pen, 2 of the 31
GIH files that come with GIMP 2.10. All its GBR files are read.

Two kinds of brush files are left out. VBR has only the settings of a round brush, in units that its
description does not state: make a [`Brush`](image-brushes.md) instead. ABR is Photoshop's, and Adobe
publishes no description of it.

### Save a brush

`save_brush` writes one picture to a `.gbr` file and any number to a `.gih` file, where they take
turns or are chosen as a `Dynamic` for `Setting.PICTURE` says:

```python
from images import Image
from images.brushes import Dynamic, Input, Setting, Stamp
from images.resources import load_brush, save_brush


def main() -> Raises[None, OSError | ValueError]:
    pictures: list[Image] = []
    for width in [9, 15, 21]:
        drop = Image.new("L", (21, 21), 0)
        half = width // 2
        drop.ellipse((10 - half, 10 - half, 10 + half, 10 + half), fill=255)
        pictures.append(drop)
    drops = Stamp(pictures, spacing=1.5)
    drops.dynamics = [Dynamic(Input.RANDOM, Setting.PICTURE)]
    save_brush("drops.gih", drops, "Drops")
    print(len(load_brush("drops.gih").pictures))
```

```text
3
```

Copy the file into the folder `brushes` of GIMP's settings to paint with it there. Pictures in greys
take the colour one paints with, white the most, and all others keep their own colours, at 8 bits a
sample. The files hold the spacing in whole percent, and nothing else that a `Stamp` can do: neither
its size nor its angle, nor what changes them.

## Tables of colours

A table of colours, or LUT, gives photographs and films a look: what blue becomes, and what a light
skin does. Programs for both exchange them as `.cube` files, which are text. This program writes a
small one, and lays it over a colour:

```python
from images import Image
from images.layers import Layer, merge_layers
from images.resources import load_color_lookup
from pathlib import Path


def main() -> Raises[None, OSError | ValueError]:
    lines = ["TITLE \"Warm\"", "LUT_3D_SIZE 2"]
    for blue in [0.0, 0.8]:  # as far as it goes from now on
        for green in [0.0, 1.0]:
            for red in [0.1, 1.0]:  # and from where
                lines.append(f"{red} {green} {blue}")
    Path("warm.cube").write_text("\n".join(lines))
    photo = Layer(Image.new("RGB", (1, 1), "#204060"))
    layers = [photo, Layer.adjust(load_color_lookup("warm.cube"))]
    print(merge_layers(layers, (1, 1)).getpixel((0, 0)))
```

```text
[54, 64, 77, 255]
```

It is an [adjustment](image-layers.md#a-table-of-colours) like the others: the pixels below stay as
they are, and a `.psd` file keeps it, but no `.xcf` file. Not read are files with curves,
`LUT_1D_SIZE`, in place of a table or beside one, and tables for colours beyond 0 to 1.

Most tables are made for pictures as they show, in sRGB. One made for the flat pictures of a film
camera, "LOG", looks far too strong on others.

## Errors

| What went wrong | Error |
| --- | --- |
| A file that cannot be read, is of another format, or is damaged | `OSError`, with what is wrong and the path |
| A table of colours with curves, or for colours beyond 0 to 1 | `ValueError`, which says so |
| A pattern or a brush of more than 100 million pixels | `OSError` |
| A gradient with a piece, or a brush with a choice, that is not built | `ValueError`, which says so |
| A `foreground` or `background` that is no colour | `ValueError` |
| What a palette or brush file cannot hold, such as a name of two lines | `ValueError`, which says so |
| A file that cannot be written | `OSError` |

## Coming

Saving gradients and patterns.
