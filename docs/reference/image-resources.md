# Image resources

`images.resources` reads palettes, gradients and patterns from files, in the formats GIMP saves them
in. Baryon carries none of GIMP's own; you find them in its folder, and many more on the web. It is
a first draft; [roadmap](../../ROADMAP.md) 4.8.16 lists what follows.

| Name | What it gives |
| --- | --- |
| [`load_palette(path)`](#palettes) | The colours of a GPL file, each with its name |
| [`load_gradient(path, foreground="black", background="white")`](#gradients) | The stops of a GGR file, for [`Gradient`](image-fills.md#gradients) |
| [`load_pattern(path)`](#patterns) | The picture in a PAT file, for [`tiled`](image-fills.md#patterns) |

## Palettes

A palette file is text, so this program writes one of its own and reads it:

```python
from images.resources import load_palette
from pathlib import Path


def main() -> Raises[None, OSError]:
    text = "GIMP Palette\nName: Signals\nColumns: 3\n#\n200 30 30 stop\n255 190 0 wait\n0 140 70 go\n"
    Path("signals.gpl").write_text(text)
    for color, name in load_palette("signals.gpl"):
        print(color, name)
```

```text
#c81e1e stop
#ffbe00 wait
#008c46 go
```

A colour is text that every function of [`images`](images.md) takes.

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

## Errors

| What went wrong | Error |
| --- | --- |
| A file that cannot be read, is of another format, or is damaged | `OSError`, with what is wrong and the path |
| A pattern of more than 100 million pixels | `OSError` |
| A gradient with a piece that is not built | `ValueError`, which says so |
| A `foreground` or `background` that is no colour | `ValueError` |

## Not built yet

Brushes from GIMP's files (GBR, GIH and VBR, roadmap 4.8.16.6), and saving. Photoshop's brush files (ABR) are left
out: Adobe publishes no description of them.
