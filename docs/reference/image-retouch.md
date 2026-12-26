# Image retouching

`images.retouch` repairs a picture from [`images`](images.md) with its own parts, as GIMP's Clone,
Heal, Dodge/Burn, Warp and Cage tools do. Most work in a [selection](image-selections.md), which is
often the stroke of a [brush](image-brushes.md). It is a **preview**: a later release may change its
names and forms. [Roadmap](../../ROADMAP.md) 4.8.17 lists what follows.

| Name | What it does |
| --- | --- |
| [`clone(image, selection, source, target, picture=None, plane=[])`](#clone) | The picture with a part of it copied elsewhere |
| [`heal(image, selection, source, target, picture=None, plane=[])`](#heal) | The same, but the copy takes on the light and colour of its new place |
| [`dodge(image, selection, stops=0.5, tones=Tones.ALL)`](#dodge-and-burn) | The picture lighter there, or darker |
| [`Brush.smudge(image, along, rate=0.5, seed=0)`](#smudge) | Colours dragged along by a brush |
| [`warp(image, places, brush, way=Warp.PUSH, amount=1.0)`](#warp) | The picture pushed along, grown, shrunk or turned under a brush |
| [`cage(image, corners, moved, fill=None)`](#cage) | What lies in a polygon bent to fit another |
| [`selection.apply(image, changed)`](#blur-and-sharpen-by-hand) | Any filter, only along a stroke |

Places are `(x, y)` in pixels from the top left corner, so the middle of the first pixel is at
`(0.5, 0.5)`.

## Clone

`clone` lays what is around `source` around `target`, and only where the selection is. This program
covers a spot with the wall beside it:

```python
from images import Image
from images.brushes import Brush, Touch
from images.retouch import clone


def main() -> Raises[None, OSError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((80, 120), u8)
    wall = Image.fromarray(blank).convert("RGB")
    wall.rectangle((0, 0, 119, 79), fill="#c8b48c")
    for y in [0, 20, 40, 60]:
        wall.line([(0, y), (119, y)], fill="#786450")
    wall.ellipse((50, 25, 62, 37), fill="black")

    brush = Brush(20.0).stroke(wall.size, [Touch(56.5, 31.5)])
    whole = clone(wall, brush, source=(86.5, 31.5), target=(56.5, 31.5))
    whole.save("wall.png")
    for name, picture in [("before", wall), ("after", whole)]:
        pixels = picture.to_array(u8)
        print(name, pixels[31, 56, :], pixels[40, 56, :])
```

```text
before [0 0 0] [120 100  80]
after [200 180 140] [120 100  80]
```

- Both places are yours to choose. For several strokes that belong together, keep the step from one
  to the other the same.
- With `picture` the copy comes from another picture, of any size.
- Where the copy would come from outside the picture, nothing changes.
- A step of whole pixels copies them exactly. Any other reads between the four nearest.

### On a wall seen at a slant

With `plane` the copy follows a surface that runs into the distance. Give the four corners, in turn,
of anything on it that is a rectangle in truth, such as a door or a window. What is copied towards
the horizon gets smaller, as it should:

```python
from images import Image
from images.retouch import clone
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    blank: Array[u8, 2] = Array.zeros((100, 200), u8)
    road = Image.fromarray(blank)
    road.rectangle((20, 30, 39, 69), fill="white")
    right = Selection.rectangle(road.size, (100.0, 0.0, 200.0, 100.0))
    slant = [(0.0, 0.0), (200.0, 30.0), (200.0, 70.0), (0.0, 100.0)]
    drawn = clone(road, right, (30.0, 50.0), (150.0, 50.0), plane=slant).to_array(u8)
    for name, x in [("near", 30), ("far", 150)]:
        print(name, (drawn[:, x, 0] > 127).astype(i64).sum(), "pixels high")
```

```text
near 40 pixels high
far 24 pixels high
```

## Heal

A copy from elsewhere is often a little lighter or darker, and its rim shows. `heal` keeps the grain
of the copy and leads its colours to what is around the selection, so there is no seam. It takes
the same arguments as `clone`. Here a scratch runs over a surface that gets lighter to the right:

```python
from images import Image
from images.brushes import Brush
from images.paths import Path
from images.retouch import clone, heal


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 2] = Array.zeros((40, 120), u8)
    for column in range(120):
        samples[:, column] = u8(60 + column)
    samples[:, 80] = 255
    skin = Image.fromarray(samples)
    scratch = Brush(7.0).stroke(skin.size, Path.from_svg("M 80.5 -5 V 45"))
    for name, whole in [
        ("cloned", clone(skin, scratch, (40.5, 20.5), (80.5, 20.5))),
        ("healed", heal(skin, scratch, (40.5, 20.5), (80.5, 20.5))),
    ]:
        print(name, whole.to_array(u8)[20, 75:87, 0])
```

```text
cloned [135 136  97  98  99 100 101 102 103 144 145 146]
healed [135 136 137 138 139 140 141 142 143 144 145 146]
```

What lies just outside the selection spreads inward. So lay the rim on sound ground, all around the
blemish: a stroke that ends in the middle of a dark spot pulls the dark in.

Healing changes colours, not alpha, and works on the sRGB numbers as they are.

## Dodge and burn

`dodge` adds light by stops, as a photographer counts them: 1 is twice the light, 0.5 about 1.4
times. With `stops` below 0 it burns, which is to darken. `tones` keeps to a part of the picture:

| `tones` | How much a pixel changes, by its lightness L from 0 to 1 |
| --- | --- |
| `Tones.ALL` | In full |
| `Tones.SHADOWS` | (1 - L)², in full at black |
| `Tones.MIDTONES` | 2 L (1 - L), at most by half, where L is 0.5 |
| `Tones.HIGHLIGHTS` | L², in full at white |

The last three add up to the first. L is the lightness L* of CIE 15.

```python
from images import Image
from images.brushes import Brush
from images.paths import Path
from images.retouch import Tones, dodge


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 2] = Array.zeros((60, 90), u8)
    for column in range(90):
        samples[:, column] = u8(40 + 80 * (column // 30))
    photo = Image.fromarray(samples)
    stroke = Brush(30.0, hardness=0.5).stroke(photo.size, Path.from_svg("M 0 30.5 H 90"))
    for name, lit in [
        ("before", photo.copy()),
        ("lighter", dodge(photo, stroke, 0.5)),
        ("darker", dodge(photo, stroke, -0.5)),
        ("shadows", dodge(photo, stroke, 0.5, Tones.SHADOWS)),
    ]:
        print(name, lit.to_array(u8)[30, 15::30, 0])
```

```text
before [ 40 120 200]
lighter [ 48 141 233]
darker [ 33 102 171]
shadows [ 46 125 201]
```

## Smudge

`smudge` is a method of [`Brush`](image-brushes.md), since it follows the marks of one. Each mark
takes the share `rate` of the colour a step behind it. With `rate=1.0` the colour under the brush
goes along to the end, as with a finger in wet paint; with less it is left behind on the way.

```python
from images import Image
from images.brushes import Brush, Touch


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 2] = Array.zeros((20, 60), u8)
    samples[:, :20] = 255
    ground = Image.fromarray(samples)
    pull = [Touch(10.5, 10.5), Touch(45.5, 10.5)]
    for rate in [0.5, 0.9, 1.0]:
        print(rate, Brush(10.0).smudge(ground, pull, rate).to_array(u8)[10, 15:60:5, 0])
```

```text
0.5 [255 255 228 165 102  55   3   0   0]
0.9 [255 255 255 254 251 246 198  27   0]
1.0 [255 255 255 255 254 253 233  52   0]
```

## Warp

`warp` treats the picture as rubber, as GIMP's Warp Transform does: a nose made smaller, a line that
should be straight pushed into place. A brush goes through `places`, and `way` says what it does:

| `Warp` | What happens under the brush | `amount` |
| --- | --- | --- |
| `PUSH` | The picture goes along | The share of the way, 0 to 1 |
| `GROW` | It becomes larger | By how much in the middle: 0.5 is by half, -0.5 half as large |
| `TURN` | It turns | Degrees against the clock |

`amount` holds for each line from one place to the next, or for a single place. Of the brush only
its `size` and its `hardness` count. This program pushes a line down and prints a column of pixels
beside the place where the brush went:

```python
from images import Image
from images.brushes import Brush
from images.retouch import Warp, warp


def main() -> Raises[None, ValueError]:
    page = Image.new("L", (60, 40), "white")
    page.rectangle((0, 8, 59, 11), fill="black")
    brush = Brush(24.0, hardness=0.5)
    pushed = warp(page, [(30.0, 10.0), (30.0, 22.0)], brush)
    larger = warp(page, [(30.0, 10.0)], brush, Warp.GROW, 1.0)
    for name, picture in [("before", page), ("pushed", pushed), ("larger", larger)]:
        print(f"{name:7}", picture.to_array(u8)[4:28:2, 30, 0])
```

```text
before  [255 255   0   0 255 255 255 255 255 255 255 255]
pushed  [255 255 255 255 255 255 255 255   0   0 255 255]
larger  [255 124   0   0   0 231 255 255 255 255 255 255]
```

The middle of the brush, as far as its hardness goes but at most 0.8 of it, does all of it. From
there to the rim it fades by (1 - t²)², t going from 0 to 1, so nothing tears. A long way is cut
into steps, each at most a quarter as long as the fade is wide.

The picture is read once, however many places there are, so a long stroke is as sharp as a short
one: for each pixel of the new picture the steps say where in the old one its colour was (Heckbert,
*Fundamentals of Texture Mapping and Image Warping*, 1989). What lies between pixels is read from
the sixteen around by Catmull and Rom's curve, kept within the nearest four, as light. A second call
reads the first one's picture, and blurs a little more.

## Cage

`cage` bends a part of the picture by the corners of a polygon around it, as GIMP's Cage does: an
arm lifted, a leaning tower made upright. `corners` go around the part, and `moved` says where each
of them comes to lie. What is near a corner goes along with it, and the lines between them stay
straight. This program pulls the lower right corner of a square out:

```python
from images import Image
from images.retouch import cage


def main() -> Raises[None, ValueError]:
    page = Image.new("L", (24, 16), "white")
    page.rectangle((4, 4, 11, 11), fill="black")
    square = [(2.0, 2.0), (14.0, 2.0), (14.0, 14.0), (2.0, 14.0)]
    pulled = [(2.0, 2.0), (14.0, 2.0), (22.0, 14.0), (2.0, 14.0)]
    for name, picture in [("before", page.copy()), ("after", cage(page, square, pulled))]:
        print(name)
        pixels = picture.to_array(u8)
        for row in range(3, 13, 2):
            line = ["#" if pixels[row, column, 0] < 128 else "." for column in range(24)]
            print("".join(line))
```

```text
before
........................
....########............
....########............
....########............
....########............
after
........................
.....########...........
.....#########..........
.....###########........
.....############.......
```

- Any number of corners from 3 on will do, and the polygon may have dents. Corners along a line that
  is to stay straight are not needed.
- Outside `moved` the picture stays as it is. So the old place of a part that goes elsewhere is
  still there, unless `fill` gives it a colour. `"#00000000"` makes it clear in a picture with
  alpha: `convert("RGBA")` gives one.
- To bend a part without a seam around it, leave some of the still ground inside the cage, and move
  only corners whose lines cross none of what is to stay.
- Where the lines of `moved` cross each other, the picture folds over there.

Each pixel inside `moved` has a share in every corner, its mean value coordinates (Floater, *Mean
value coordinates*, 2003; for polygons with dents Hormann and Floater, *Mean value coordinates for
arbitrary planar polygons*, 2006). The same shares in `corners` say where its colour was. The
picture is read once, as by `warp`.

## Blur and sharpen by hand

A stroke is a selection, so any [filter](image-filters.md) can follow a brush:
`stroke.apply(photo, gaussian_blur(photo, 3.0))` softens along it, and
`stroke.apply(photo, unsharp_mask(photo, 2.0, 0.8))` sharpens.

## Errors

| What went wrong | Error |
| --- | --- |
| A `rate` outside 0 to 1, or `stops` that are not finite or beyond 20 either way | `ValueError` |
| A selection of another size than the picture | `ValueError` |
| A place that is not finite, or a corner of a cage farther than 1e9 | `ValueError` |
| An `amount` of `warp` out of range: a push outside 0 to 1, a growth of -1 or less | `ValueError` |
| A cage of fewer than 3 corners, or of another number after than before | `ValueError` |
| A `plane` without exactly 4 corners, or whose corners do not go around it once | `ValueError` |
| A place beyond the horizon of the plane | `ValueError` |

## Cost

The time grows with the box around the selection or the stroke; the rest is only copied. On 4 cores
and 24 million pixels, for a stroke 500 pixels long: 0.2 seconds for `clone`, `dodge` and `smudge`,
and 0.3 for `heal`. With the whole picture selected `clone` and `dodge` take 3 seconds. `heal` takes
1.4 seconds for a disc 1,000 pixels wide.
`cage` takes 1.2 seconds for 4 corners around nearly all of such a picture, and 1.4 for 12.
In an `Editor` a piece of 20 pixels with `warp` takes 2 milliseconds for a brush 100 pixels wide and
14 for one of 400.

## Coming

The brushes of MyPaint (roadmap 4.8.17).
