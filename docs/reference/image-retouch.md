# Image retouching

`images.retouch` repairs a picture from [`images`](images.md) with its own parts, as GIMP's Clone
and Heal tools do. Each tool works in a [selection](image-selections.md), which is most often the stroke of
a [brush](image-brushes.md). It is a first draft; [roadmap](../../ROADMAP.md) 4.8.17 lists what
follows.

| Name | What it does |
| --- | --- |
| [`clone(image, selection, source, target, picture=None, plane=[])`](#clone) | The picture with a part of it copied elsewhere |
| [`heal(image, selection, source, target, picture=None, plane=[])`](#heal) | The same, but the copy takes on the light and colour of its new place |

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

## Errors

| What went wrong | Error |
| --- | --- |
| A selection of another size than the picture | `ValueError` |
| A place that is not finite | `ValueError` |
| A `plane` without exactly 4 corners, or whose corners do not go around it once | `ValueError` |
| A place beyond the horizon of the plane | `ValueError` |

## Cost

On 4 cores and 24 million pixels `clone` takes 3 seconds, along a plane or not, since it moves and
mixes the whole picture whatever the size of the selection. `heal` adds to that 1.4 seconds for a
disc 1,000 pixels wide; the time grows with the area of the box around the selection.

## Not built yet

Smudging, and dodging and burning (roadmap 4.8.17).
