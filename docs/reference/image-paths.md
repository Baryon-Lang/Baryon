# Image paths

`images.paths` draws curves on a picture from [`images`](images.md), as GIMP's Paths tool does. A
path is a few nodes and stays sharp at any size. It becomes a [selection](image-selections.md) of
what lies inside it, or of what a pen covers along it. It is a **preview**: a later release may
change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.14 lists what follows.

| Name | What it does |
| --- | --- |
| [`Path([])`, `move_to(point)`, `line_to(point)`, `curve_to(after, before, point)`, `close()`](#drawing-a-path) | A path drawn step by step |
| [`Path.rectangle(box)`, `Path.ellipse(box)`, `Path.polygon(points, closed=True)`](#drawing-a-path) | Whole shapes |
| [`Path.from_selection(selection, tolerance=1.0, corner=60.0)`](#from-a-selection) | The outline of a selection, as few curves |
| [`to_selection(size, even_odd=False)`](#filling) | What lies inside |
| [`stroke(size, width, cap=Cap.BUTT, join=Join.MITER, miter_limit=10.0, dashes=[], dash_offset=0.0)`](#stroking) | What a pen covers |
| [`curves`, `insert_node(curve, node, share=0.5)`](#nodes) | Every node, to read and change |
| [`transform(matrix)`](#nodes) | The path moved, turned or made larger |
| [`append(other)`](#filling) | Two paths in one |
| [`VectorLayer(path, fill="black", stroke=None, width=1.0, ...)`](#vector-layers) | A path with colours and a pen, drawn when it is needed |
| [`Path.from_svg(text)`, `to_svg()`](#svg-path-text) | The path as text, as SVG files hold it |
| [`length()`, `bounds()`](#nodes) | How long it is, and the box around it |
| [`places(along)`](#nodes) | Where it is so many pixels from its start, and which way it goes there |

Places are `(x, y)` in pixels from the top left corner, so the middle of the first pixel is at
`(0.5, 0.5)`.

## Drawing a path

This program draws a leaf, fills it with green and draws its rim and its vein:

```python
from images import Image
from images.layers import with_layer
from images.paths import Cap, Path


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((300, 400), u8)
    paper = Image.fromarray(blank).convert("RGB")
    paper.rectangle((0, 0, 399, 299), fill="#f4efe2")
    green, dark = paper.copy(), paper.copy()
    green.rectangle((0, 0, 399, 299), fill="#7fb069")
    dark.rectangle((0, 0, 399, 299), fill="#23422a")

    leaf = Path([])
    leaf.move_to((60.0, 240.0))
    leaf.curve_to((60.0, 90.0), (180.0, 60.0), (340.0, 50.0))
    leaf.curve_to((320.0, 170.0), (240.0, 260.0), (60.0, 240.0))
    leaf.close()
    vein = Path([])
    vein.move_to((40.0, 262.0))
    vein.curve_to((120.0, 190.0), (220.0, 120.0), (300.0, 78.0))

    drawn = with_layer(paper, green, selection=leaf.to_selection(paper.size))
    drawn = with_layer(drawn, dark, selection=leaf.stroke(paper.size, 5.0))
    drawn = with_layer(drawn, dark, selection=vein.stroke(paper.size, 3.0, cap=Cap.ROUND))
    drawn.save("leaf.png")

    pixels = drawn.to_array(u8)
    for name, x, y in [("paper", 10, 10), ("leaf", 150, 220), ("rim", 60, 239), ("vein", 40, 262)]:
        print(name, pixels[y, x, :])
    print(f"the rim is {leaf.length():.1f} pixels long")
```

```text
paper [244 239 226]
leaf [127 176 105]
rim [35 66 42]
vein [35 66 42]
the rim is 764.8 pixels long
```

`curve_to` leaves the last node towards `after` and reaches `point` from `before`. The two are the
middle places of a cubic Bézier curve, the kind PDF, SVG and most drawing programs use.

## Filling

`to_selection` counts each pixel by the share of it that lies inside, so edges are smooth. An open
curve is closed with a straight line.

A hole is a curve that goes round the other way, as `Path.from_selection` makes them. With
`even_odd=True` the direction does not matter: every second curve inward is a hole.

```python
from images.paths import Path


def main() -> Raises[None, ValueError]:
    frame = Path.rectangle((0.0, 0.0, 9.0, 9.0))
    frame.append(Path.rectangle((3.0, 3.0, 6.0, 6.0)))
    print("whole", frame.to_selection((9, 9)).to_array()[4, :])
    print("frame", frame.to_selection((9, 9), even_odd=True).to_array()[4, :])
```

```text
whole [1. 1. 1. 1. 1. 1. 1. 1. 1.]
frame [1. 1. 1. 0. 0. 0. 1. 1. 1.]
```

## Stroking

`stroke` gives what a pen of some width covers. The words are those of PDF and SVG:

| Setting | Choices |
| --- | --- |
| `cap`, how open curves and dashes end | `Cap.BUTT` at the last place, `Cap.SQUARE` half a width past it, `Cap.ROUND` in half a circle |
| `join`, how lines meet at a node | `Join.MITER` in a point, `Join.ROUND` in a circle, `Join.BEVEL` cut off |
| `miter_limit` | A point longer than this many widths is cut off as with `Join.BEVEL` |
| `dashes` | The lengths drawn and left out in turn, in pixels |
| `dash_offset` | How far into the dashes each curve starts |

For dots, take a round cap and dashes of no length:

```python
from images.paths import Cap, Path


def main() -> Raises[None, ValueError]:
    line = Path.polygon([(5.0, 5.0), (95.0, 5.0)], closed=False)
    size = (100, 10)
    for name, selection in [
        ("solid", line.stroke(size, 4.0)),
        ("dashed", line.stroke(size, 4.0, dashes=[10.0, 5.0])),
        ("dotted", line.stroke(size, 4.0, cap=Cap.ROUND, dashes=[0.0, 9.0])),
    ]:
        print(f"{name} covers {selection.to_array().sum():.1f} pixels")
```

```text
solid covers 360.0 pixels
dashed covers 240.0 pixels
dotted covers 124.9 pixels
```

## Nodes

`path.curves` holds the curves, and each has its `nodes` and whether it is `closed`. A `Node` has a
`point` and two handles, `before` and `after`. The curve leaves towards `after` and arrives from
`before`; the farther a handle, the longer it pulls. Handles on the point itself make straight lines
and corners. A node is smooth when both handles and the point lie on one line.

This program pulls the middle of a line up into a bow, then turns it by a quarter:

```python
from images.paths import Node, Path


def main() -> Raises[None, ValueError]:
    bow = Path.polygon([(0.0, 0.0), (100.0, 0.0)], closed=False)
    bow.insert_node(0, 0)
    bow.curves[0].nodes[1] = Node((50.0, 40.0), (20.0, 40.0), (80.0, 40.0))
    print(f"{bow.length():.3f} pixels long, in", bow.bounds())

    turned = bow.transform((0.0, -1.0, 40.0, 1.0, 0.0, 0.0))
    for node in turned.curves[0].nodes:
        print(node.point, "from", node.before, "to", node.after)
```

```text
134.027 pixels long, in (0.0, 0.0, 100.0, 40.0)
(40.0, 0.0) from (40.0, 0.0) to (40.0, 0.0)
(0.0, 50.0) from (0.0, 20.0) to (0.0, 80.0)
(40.0, 100.0) from (40.0, 100.0) to (40.0, 100.0)
```

`insert_node` leaves the shape as it was, so a node can be added wherever a curve needs a change.

`places` takes a list of distances from the start, for marks, arrows or letters along the path, and
gives `(x, y, right, down)` for each: the place, and how far the path goes in its next pixel. An
open path goes on straight past its ends, and a closed one round again. A [text on a
path](image-editing.md#a-text-on-a-path) is placed this way.

## From a selection

`Path.from_selection` follows the line where a selection crosses a half, and puts curves of few
nodes along it. It suits a selection that is to be made larger, smoothed or kept in little space.
Here a ring comes back four times as wide and high, with smooth edges:

```python
from images.paths import Path
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    size = (200, 200)
    ring = Selection.ellipse(size, (20, 20, 180, 180)) - Selection.ellipse(size, (60, 60, 140, 140))
    path = Path.from_selection(ring)
    for curve in path.curves:
        print(len(curve.nodes), "nodes")
    large = path.transform((4.0, 0.0, 0.0, 0.0, 4.0, 0.0)).to_selection((800, 800))
    print(f"16 x {ring.to_array().sum():.0f} pixels and {large.to_array().sum():.0f} pixels")
    box = Selection.rectangle(size, (30, 40, 90, 70))
    print([node.point for node in Path.from_selection(box).curves[0].nodes])
```

```text
4 nodes
2 nodes
16 x 15080 pixels and 240529 pixels
[(30.0, 40.0), (90.0, 40.0), (90.0, 70.0), (30.0, 70.0)]
```

The curves stay within `tolerance` pixels of the outline. A small one follows the steps between hard
pixels and takes many nodes. A bend sharper than `corner` degrees becomes a corner.

## SVG path text

SVG files hold a path as text, the `d` of a `<path>`. `Path.from_svg` reads it and `to_svg` writes
it, so an icon or a logo can come from another drawing program, and a path can go into a web page or
a file of one's own:

```python
from images.paths import Path


def main() -> Raises[None, ValueError]:
    heart = Path.from_svg("M12 21 C5 15 2 12 2 8 a5 5 0 0 1 10-2 a5 5 0 0 1 10 2 c0 4-3 7-10 13z")
    print(len(heart.curves[0].nodes), "nodes")
    print(f"{heart.to_selection((24, 24)).to_array().sum():.1f} pixels")
    large = heart.transform((10.0, 0.0, 0.0, 0.0, 10.0, 0.0))
    print(f"{large.to_selection((240, 240)).to_array().sum():.0f} pixels")

    print(Path.polygon([(1.0, 1.0), (9.0, 1.0), (5.0, 7.5)]).to_svg())
```

```text
6 nodes
265.7 pixels
26588 pixels
M 1,1 L 9,1 L 5,7.5 Z
```

Every command of SVG 2 is read: `M`, `L`, `H`, `V`, `C`, `S`, `Q`, `T`, `A` and `Z`, with capitals
for places and small letters for steps from the last one. All become lines and cubic curves. A
quadratic curve keeps its shape, and an arc strays from its ellipse by up to 0.03% of its radius.
`to_svg` writes `M`, `L`, `C` and `Z`, with numbers that read back as the same.

The text alone is read, not the file around it. A `transform`, a `viewBox` or a colour there is for
the program to apply. A browser draws a path with a mistake in it up to the mistake; here it is a
`ValueError`, which says at which character.

## Vector layers

A `VectorLayer`, from `images.vectors`, keeps a path together with the colour it is filled with, the
colour of its stroke and the pen. Nothing is drawn until `draw_on` lays it on a picture, or `render`
gives it as a picture of its own. So everything about it can still be changed, and it is as sharp in
a large picture as in a small one:

```python
from images import Image
from images.paths import Join, Path
from images.vectors import VectorLayer


def main() -> Raises[None, OSError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((200, 300), u8)
    sky = Image.fromarray(blank).convert("RGB")
    sky.rectangle((0, 0, 299, 199), fill="#1c2951")

    roof = Path.polygon([(150.0, 40.0), (250.0, 150.0), (50.0, 150.0)])
    sign = VectorLayer(roof, fill="gold", stroke="firebrick", width=14.0)
    sign.join = Join.ROUND
    small = sign.draw_on(sky)
    small.save("sign.png")
    sign.fill = "#ffd70080"
    sign.path.curves[0].nodes[0].point = (150.0, 20.0)
    changed = sign.draw_on(sky)

    for name, x, y in [("sky", 10, 10), ("sign", 150, 120), ("rim", 150, 150)]:
        print(name, small.to_array(u8)[y, x, :], changed.to_array(u8)[y, x, :])
    print(sign.render((300, 200)).mode)
```

```text
sky [28 41 81] [28 41 81]
sign [255 215   0] [189 160  57]
rim [178  34  34] [178  34  34]
RGBA;16
```

Colours are text, as for [`Image.line`](images.md#drawing), and `None` leaves the fill or the stroke
out. The other fields are `miter_limit`, `dashes`, `dash_offset`, `cap` and `join`, as in
[`stroke`](#stroking), and `even_odd` for the fill. The stroke lies half on the fill and hides it
there. `draw_on` takes a blend mode and an `opacity` too, which count for the two as one.

## Paths in GIMP's files

[`open_layers`](image-layers.md#opening-an-xcf-file) gives the paths of an XCF file by name, and
[`save_layers`](image-layers.md#saving-an-xcf-file) keeps paths in one, where GIMP lists them under
Paths.

## Differences from GIMP

The words and the results of filling are what PDF and SVG define. What is not GIMP's:

- `from_selection` finds corners and fits curves by published methods, with two settings where GIMP
  has a page of them. The nodes lie elsewhere than GIMP's.
- GIMP's ready-made dash patterns are not offered. Give the lengths.

Text can follow a path: see [Text along a path](image-text.md#text-along-a-path).

A brush can follow a path too: see [Image brushes](image-brushes.md).

## Errors

| What went wrong | Error |
| --- | --- |
| A place, a handle or a box that is not finite or past 1e9 pixels, or a box that is upside down | `ValueError` |
| `line_to`, `curve_to` or `close` before `move_to` | `ValueError` |
| `insert_node` where no line follows the node, or a `share` outside 0 to 1 | `ValueError` |
| `bounds` of a path without nodes | `ValueError` |
| `places` of a path that is not one curve with a length, or numbers that are not finite | `ValueError` |
| A colour that cannot be read, or an `opacity` outside 0 to 1 | `ValueError` |
| A picture smaller than 1 by 1 | `ValueError` |
| A `width` that is not from 0 to 1e9, a dash or `dash_offset` that is not finite, a dash below 0, dashes that are all 0, or a `miter_limit` below 1 | `ValueError`, which names the setting |
| More than a million dashes along one curve | `ValueError` |
| Text for `from_svg` that is not a path | `ValueError`, which says at which character |
| A `tolerance` that is not above 0, or a `corner` outside 0 to 180 | `ValueError` |

## Cost

On 4 cores, for a picture of 24 million pixels: filling an ellipse 5,000 pixels wide takes 0.1
seconds, a stroke along it 0.1, 1,160 dots along it 0.1, and finding it again with `from_selection`
0.1. What counts is how many pixels the edges cross. A scribble of 400 curves, each thousands of
pixels long, takes 0.4 seconds to fill, and 8 to draw with a pen of 60 pixels.

`render` of a `VectorLayer` takes 1.6 seconds, and `draw_on` as long as `with_layer` on top of that.
