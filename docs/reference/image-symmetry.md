# Image symmetry

`images.symmetry` repeats a [path](image-paths.md): mirrored, turned around a place, or side by
side. One drawn stroke becomes a butterfly, a mandala or a wall of bricks. It does what GIMP's
symmetry painting does while you paint, but to a path. It is a **preview**: a later release may
change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.17 lists what follows.

| Function | Gives |
| --- | --- |
| [`mirrored_copies(path, x=None, y=None)`](#mirrored) | The path and its mirror image across an upright line, a level one, or both |
| [`turned_copies(path, center, count, mirror=False)`](#turned) | `count` copies evenly around `center` |
| [`tiled_copies(path, step, count, shift=0.0)`](#side-by-side) | Rows and columns of copies, each row shifted if asked |

Each gives a new `Path` that starts with the one you passed. So the result can be painted with a
[brush](image-brushes.md), [filled](image-fills.md), stroked, or repeated once more by another of
the three.

## Mirrored

```python
from images.paths import Path
from images.symmetry import mirrored_copies


def main() -> Raises[None, ValueError]:
    wing = Path.polygon([(50.0, 20.0), (90.0, 5.0), (80.0, 40.0)])
    both = mirrored_copies(wing, x=50.0)
    print(len(both.curves), both.bounds())
    all = mirrored_copies(wing, x=50.0, y=45.0)
    print(len(all.curves), all.bounds())
```

```text
2 (10.0, 5.0, 90.0, 40.0)
4 (10.0, 5.0, 90.0, 85.0)
```

## Turned

With `mirror=True` each copy also has its mirror image, as in a kaleidoscope.

```python
from images import Image
from images.brushes import Brush
from images.paths import Path
from images.symmetry import turned_copies


def main() -> Raises[None, ValueError]:
    samples: Array[u8, 3] = Array.zeros((400, 400, 3), u8)
    paper = Image.fromarray(samples)
    petal = Path.from_svg("M 200 190 C 260 160 230 110 200 40")
    flower = turned_copies(petal, (200.0, 200.0), 8, mirror=True)
    drawn = Brush(5.0).paint(paper, flower, "gold").to_array(u8)
    print(len(flower.curves), drawn[42, 200, :], drawn[200, 357, :])
```

```text
16 [255 215   0] [255 215   0]
```

## Side by side

A `shift` moves each row farther to the right than the one above, up to a whole step, after which
it starts at the left again. Half a step gives a wall of bricks.

```python
from images.paths import Path
from images.symmetry import tiled_copies


def main() -> Raises[None, ValueError]:
    brick = Path.rectangle((0.0, 0.0, 18.0, 8.0))
    wall = tiled_copies(brick, (20.0, 10.0), (2, 3), shift=10.0)
    for curve in wall.curves:
        print(curve.nodes[0].point)
```

```text
(0.0, 0.0)
(20.0, 0.0)
(10.0, 10.0)
(30.0, 10.0)
(0.0, 20.0)
(20.0, 20.0)
```

## Errors

Each is a `ValueError`: a mirror without `x` and `y`, a place that is not finite, fewer than 1 or
more than 10,000 copies around, to the right or downward, more than 100,000 side by side, and a
`shift` when `step` to the right is 0.

## What it costs

Each copy holds its own nodes, so memory and time grow with the number of copies.

## Sources

Mirrors, turns and moves are plane geometry. Nothing is taken from GIMP.
