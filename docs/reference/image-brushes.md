# Image brushes

`images.brushes` paints on a picture from [`images`](images.md), as GIMP's pencil, paintbrush and
eraser do. A brush runs along a [path](image-paths.md), or as a pen moved over a tablet, and leaves
marks so close to each other that they look like a line. It is a **preview**: a later release may
change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.16 lists what follows.

| Name | What it does |
| --- | --- |
| [`Brush(size, hardness=1.0, aspect=1.0, angle=0.0, spacing=0.05, jitter=0.0, opacity=1.0, flow=1.0, dynamics=[], rate=0.0, tip=Tip.ROUND, hard=False)`](#the-brush) | A brush |
| [`paint(image, along, color, mode=Blend.NORMAL, seed=0)`](#painting) | The picture with a stroke of a colour |
| [`erase(image, along, seed=0)`](#erasing) | The picture made clear along a stroke |
| [`stroke(size, along, seed=0)`](#a-stroke-as-a-selection) | What a stroke covers, as a [selection](image-selections.md) |
| [`smudge(image, along, rate=0.5, seed=0)`](image-retouch.md#smudge) | The picture with its colours dragged along |
| [`Touch(x, y, pressure=1.0, tilt=0.0, time=0.0)`](#a-pen) | Where a pen was, and how it was held |
| [`Stamp(pictures, size=0.0, angle=0.0, spacing=0.25, jitter=0.0, opacity=1.0, flow=1.0, dynamics=[], rate=0.0)`](#marks-from-pictures) | A brush whose marks are pictures |
| [`Dynamic(input, setting, full=1.0, curve=[(0.0, 0.0), (1.0, 1.0)])`](#dynamics) | How the hand changes the brush |

`along` is a `Path` or a list of `Touch`. Places are in pixels from the top left corner, so the
middle of the first pixel is at `(0.5, 0.5)`.

## Painting

This program paints a gold line that gets thinner towards its end, and a pencil line under it:

```python
from images import Image
from images.brushes import Brush, Dynamic, Input, Setting
from images.paths import Path


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((200, 400), u8)
    paper = Image.fromarray(blank).convert("RGB")
    paper.rectangle((0, 0, 399, 199), fill="#1b2a41")

    wave = Path.from_svg("M 40 100 C 120 20 240 180 360 60")
    brush = Brush(24.0, hardness=0.6)
    brush.dynamics = [Dynamic(Input.FADE, Setting.SIZE, 360.0, [(0.0, 1.0), (1.0, 0.1)])]
    drawn = brush.paint(paper, wave, "gold")

    line = Path.polygon([(40.0, 170.5), (360.0, 170.5)], closed=False)
    drawn = Brush(3.0, hard=True).paint(drawn, line, "white")
    drawn.save("wave.png")

    pixels = drawn.to_array(u8)
    for name, x, y in [("paper", 10, 10), ("wave", 40, 100), ("line", 200, 170)]:
        print(name, pixels[y, x, :])
```

```text
paper [27 42 65]
wave [255 215   0]
line [255 255 255]
```

A `Path` of several curves gives several strokes. `color` is written as anywhere in
[`images`](images.md), and `mode` is a [`Blend`](image-filters.md).

- **Paintbrush:** the edge of the stroke is smooth.
- **Pencil:** with `hard=True` a pixel is painted in full or not at all.

## The brush

| Setting | What it does |
| --- | --- |
| `size` | The width of the tip in pixels |
| `hardness` | The share of the tip, from its middle, that paints in full. From there to the edge the paint fades away. 0 to 1 |
| `tip` | `Tip.ROUND`, `Tip.SQUARE` or `Tip.DIAMOND` |
| `aspect` | The height of the tip over its width, above 0 and at most 1. A small one makes a flat nib |
| `angle` | How far the tip is turned, in degrees, clockwise |
| `spacing` | From one mark to the next, as a share of the size. From about 0.3 on you see the single marks |
| `jitter` | How far marks are scattered around the line, as a share of the size |
| `opacity` | What a stroke comes to at most, however often it crosses itself. 0 to 1 |
| `flow` | How much of the way to `opacity` a single mark goes. 0 to 1 |
| `dynamics` | [How the hand changes the brush](#dynamics) |
| `rate` | Marks a second while the pen is down, on top of those by `spacing`, for an [airbrush](#airbrush-and-ink) |
| `hard` | Paint whole pixels only |

Where marks overlap, a pixel that has the paint `m` and gets a mark that covers it by `d` has
`m + flow * max(0, opacity * d - m)` afterwards. With a `flow` of 1 that is the stronger of the
two, so a stroke has the edge of its tip, however close the marks are. With less, paint builds up
where the brush stays longer.

Jitter and `Input.RANDOM` draw from `random.Philox`, a generator that NumPy has too, started with
`seed`. The same seed gives the same stroke on every machine; a `Path` gives its second curve
`seed + 1`, and so on.

## Erasing

`erase` lowers the alpha of each pixel by the share that the stroke covers. The picture keeps its
depth, and gets alpha if it had none:

```python
from images import Image
from images.brushes import Brush, Touch


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 2] = Array.zeros((9, 9), u8)
    photo = Image.fromarray(samples + 90)
    clear = Brush(6.0, hardness=0.0).erase(photo, [Touch(4.5, 4.5)])
    print(photo.mode, clear.mode)
    print(clear.to_array(u8)[4, :, 1])
```

```text
L LA
[255 255 189  66   0  66 189 255 255]
```

## A stroke as a selection

`stroke` gives a [`Selection`](image-selections.md) for a picture of `size`, width first. Use it to
let a filter work only along a stroke, to paint with [a pattern](image-fills.md#patterns), or to lay
a second picture on:

```python
from images import Image
from images.brushes import Brush
from images.layers import with_layer
from images.paths import Path


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 2] = Array.zeros((60, 200), u8)
    day, night = Image.fromarray(samples + 220), Image.fromarray(samples + 30)
    line = Path.polygon([(0.0, 30.0), (200.0, 30.0)], closed=False)
    stroke = Brush(40.0, hardness=0.5).stroke(day.size, line)
    print(with_layer(day, night, selection=stroke).to_array(u8)[::5, 100, 0])
```

```text
[220 220 219 152  30  30  30  30  37 173 220 220]
```

## A pen

A list of `Touch` is what a tablet gives: where the pen was, how hard it was pressed from 0 to 1,
how far it leaned from upright in degrees, and when, in seconds. The pen goes in straight lines
between touches, and what it does changes evenly on the way. One touch is a dot.

## Airbrush and ink

An airbrush goes on painting while it is held still. Give `rate` for the marks a second, and a low
`flow` for how much each adds. An ink pen leaves a sharp line that is thinner where the hand is
fast: a flat, hard tip, with a dynamic from speed to size.

```python
from images.brushes import Brush, Dynamic, Input, Setting, Touch


def main() -> Raises[None, ValueError]:
    air = Brush(20.0, hardness=0.0, flow=0.1, rate=50.0)
    for seconds in [0.0, 0.1, 0.5, 2.0]:
        held = [Touch(15.5, 15.5), Touch(15.5, 15.5, time=seconds)]
        print(f"held for {seconds} s: {air.stroke((31, 31), held).to_array()[15, 15]:.2f}")

    ink = Brush(9.0, aspect=0.3, angle=-45.0, spacing=0.02)
    ink.dynamics = [Dynamic(Input.VELOCITY, Setting.SIZE, 1000.0, [(0.0, 1.0), (1.0, 0.3)])]
    pen = [Touch(10.0, 10.0), Touch(60.0, 10.0, time=0.5), Touch(260.0, 10.0, time=0.8)]
    line = ink.stroke((270, 20), pen).to_array()
    for x in [20, 60, 240]:
        print(f"at {x} the line is {line[:, x].sum():.1f} pixels wide")
```

```text
held for 0.0 s: 0.10
held for 0.1 s: 0.47
held for 0.5 s: 0.94
held for 2.0 s: 1.00
at 20 the line is 6.1 pixels wide
at 60 the line is 5.2 pixels wide
at 240 the line is 3.8 pixels wide
```

Both need the times of the touches. A `Path` has none, so on it `rate` does nothing and the speed
is 0. The speed at a touch is that between its neighbours, and between touches it changes evenly.

## Marks from pictures

A `Stamp` leaves a picture at each mark: grain for chalk, or leaves, stars and footprints. It has
the methods of a `Brush`. `size` is the width of the widest picture; 0 leaves them as they are.

- **Grey pictures**, mode `"L"`, `"I;16"` or `"L;F"`, say how strongly each place paints, white in
  full and black not at all. They take the `color` given to `paint`.
- **All others** have their own colours, and `paint` takes no notice of `color`. Later marks cover
  earlier ones.

Several pictures take turns. A [`Dynamic`](#dynamics) for `Setting.PICTURE` chooses among them
instead: `Dynamic(Input.RANDOM, Setting.PICTURE)` leaves it to chance.

```python
from images import Image
from images.brushes import Stamp
from images.paths import Path


def main() -> Raises[None, ValueError]:
    blank: Array[u8, 2] = Array.zeros((5, 5), u8)
    plus, ring = Image.fromarray(blank), Image.fromarray(blank)
    plus.line([(2, 0), (2, 4)], fill="white")
    plus.line([(0, 2), (4, 2)], fill="white")
    ring.rectangle((0, 0, 4, 4), outline="white")

    signs = Stamp([plus, ring], spacing=1.2)
    row = Path.from_svg("M 3.5 3.5 H 22")
    print((signs.stroke((24, 7), row).to_array() > 0.5).astype(u8))
```

```text
[[0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]
 [0 0 0 1 0 0 0 1 1 1 1 1 0 0 0 1 0 0 0 1 1 1 1 1]
 [0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1]
 [0 1 1 1 1 1 0 1 0 0 0 1 0 1 1 1 1 1 0 1 0 0 0 1]
 [0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1 0 0 0 1]
 [0 0 0 1 0 0 0 1 1 1 1 1 0 0 0 1 0 0 0 1 1 1 1 1]
 [0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]]
```

A mark at its own size that is not turned lies on whole pixels, so its pixels come out unchanged.
[`load_brush`](image-resources.md#brushes) reads a stamp from GIMP's brush files.

## Dynamics

A `Dynamic` takes one `Input`, divides it by `full`, keeps at most 1, and reads a value off `curve`:
points `(place, value)` from left to right, with straight lines between them. That value changes
one `Setting`.

| Input | What it is |
| --- | --- |
| `Input.PRESSURE` | From 0 to 1 |
| `Input.VELOCITY` | Pixels a second, from the times of the touches |
| `Input.DIRECTION` | Where the stroke goes: 0 to the right, 0.25 down, 0.5 to the left, 0.75 up |
| `Input.TILT` | Degrees from upright |
| `Input.RANDOM` | From 0 to 1, another for each mark |
| `Input.FADE` | How far the stroke has come, in pixels |

| Setting | What the value does |
| --- | --- |
| `SIZE`, `OPACITY`, `FLOW`, `HARDNESS`, `ASPECT`, `SPACING`, `JITTER` | Multiplies it |
| `ANGLE` | Adds that many whole turns |
| `PICTURE` | Chooses that share of the way through the pictures of a [`Stamp`](#marks-from-pictures); a `Brush` ignores it |

Here pressure makes the stroke wider, and a flat nib turns with the line:

```python
from images.brushes import Brush, Dynamic, Input, Setting, Touch


def main() -> Raises[None, ValueError]:
    pen = [Touch(5.0, 15.0, pressure=0.2), Touch(55.0, 15.0, pressure=1.0)]
    soft = Brush(20.0, dynamics=[Dynamic(Input.PRESSURE, Setting.SIZE)])
    mask = soft.stroke((60, 30), pen).to_array()
    for x in [10, 30, 50]:
        print(f"at {x} the stroke is {mask[:, x].sum():.1f} pixels wide")

    nib = Brush(20.0, aspect=0.1, dynamics=[Dynamic(Input.DIRECTION, Setting.ANGLE)])
    down = nib.stroke((60, 30), [Touch(30.0, 0.0), Touch(30.0, 30.0)]).to_array()
    print(f"the nib going down is {down[15, :].sum():.1f} pixels wide")
```

```text
at 10 the stroke is 5.8 pixels wide
at 30 the stroke is 12.3 pixels wide
at 50 the stroke is 18.8 pixels wide
the nib going down is 2.0 pixels wide
```

## Errors

| What went wrong | Error |
| --- | --- |
| A `size` or `jitter` outside 0 to 1e9, a `spacing` below 0, a `hardness`, `opacity` or `flow` outside 0 to 1, an `aspect` that is not above 0 and at most 1, or one of them or `angle` that is not finite, or a `rate` below 0 | `ValueError`, which names the setting |
| A `full` that is not above 0, or a `curve` that is empty, goes back to the left, or has a value outside 0 to 1e9 | `ValueError` |
| A touch or a path that is not finite, or farther than 1e9 pixels from the corner | `ValueError` |
| More than a million marks in one stroke | `ValueError` |
| A `Stamp` without pictures, or with grey ones among coloured ones when it paints | `ValueError` |
| A colour that cannot be read | `ValueError` |
| A picture smaller than 1 by 1 | `ValueError` |

## Cost

On 4 cores, along an ellipse 5,000 pixels wide on a picture of 24 million pixels, `stroke` takes
0.03 to 0.08 seconds with a brush of 10 to 400 pixels. The work grows with the area that all marks
cover together, so a wide brush with a small `spacing` is the slow case.

`paint`, `erase` and `smudge` work on the box around the stroke alone and copy the rest. For a
stroke 500 pixels long with a brush of 100 pixels that takes 0.03 to 0.05 seconds in all. From
corner to corner `paint` and `erase` take 0.06 and `smudge` 1.5.

## Coming

The MyPaint engine (roadmap 4.8.17). Clone, heal, dodge and burn are under
[Image retouching](image-retouch.md).
