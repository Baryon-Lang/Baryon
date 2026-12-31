# Image selections

`images.selections` picks out a part of a picture from [`images`](images.md), as GIMP's selection
tools and its Select menu do, so that a filter or a layer changes only that part. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is, and a later
release may change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.13 lists what follows.

| Name | What it does |
| --- | --- |
| [`Selection.rectangle(size, box, radius=0.0)`](#shapes) | A box, with round corners if wished |
| [`Selection.ellipse(size, box)`](#shapes) | The ellipse that fits into a box |
| [`Selection.polygon(size, points)`](#shapes) | What lies inside straight lines |
| [`Selection.by_color(image, color, threshold=10.0, transparent=False)`](#by-colour) | Every pixel of about one colour, given as text or by a place in the picture |
| [`Selection.region(image, place, threshold=10.0, diagonal=False, transparent=False)`](#by-colour) | The magic wand: those that hang together with one pixel |
| [`Selection.scissors(image, points, scale=1.0)`](#along-edges) | What an outline that follows the edges goes round |
| [`Selection.foreground(image, inside, outside)`](#cutting-out-a-soft-thing) | A thing with soft edges or hair, from marks of what is surely in it and what is not |
| [`Selection.from_array(mask)`, `Selection.from_image(image)`](#as-numbers-and-as-a-picture) | One of your own, or one that was painted or [saved](#keeping-selections) |
| [`a \| b`, `a & b`, `a - b`, `~a`](#joining) | Add, intersect, subtract, invert |
| [`feather(radius)`, `sharpen()`](#changing) | A soft or a hard edge |
| [`grow(radius)`, `shrink(radius, keeps_thin=False)`, `border(radius)`, `remove_holes()`](#changing) | Larger, smaller, just the edge, no gaps |
| [`distort(distance=8.0, size=16.0, seed=0)`](#changing) | An uneven outline, as if torn |
| [`bounds()`](#using-a-selection) | The smallest box around it, for `image.crop` |
| [`apply(image, changed)`](#using-a-selection) | A picture with another in its place where selected |

A `Selection` holds a number for each pixel, from 0, not selected, to 1. What is between is partly
selected and changes partly, which hides where an edit begins. Every method gives a new selection.

## Brightening the sky

This program draws a dull day at the sea in place of a photograph. It selects the sky by its colour,
closes the hole that the cloud leaves, softens the edge and brightens only that part:

```python
from images import Image
from images.filters import levels
from images.selections import Selection


def beach() -> Raises[None, OSError | ValueError]:
    """Draws a dull day at the sea and saves it, in place of a photograph."""
    dark: Array[u8, 2] = Array.zeros((400, 600), u8)
    scene = Image.fromarray(dark).convert("RGB")
    for row in range(260):
        scene.line([(0, row), (599, row)], fill=f"rgb({70 + row // 8}, {90 + row // 8}, 120)")
    scene.rectangle((0, 260, 599, 319), fill="#20404a")
    scene.rectangle((0, 320, 599, 399), fill="#8a7a58")
    scene.ellipse((380, 60, 520, 120), fill="#b8b8b4")
    scene.save("beach.png")


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    beach()
    photo = Image.open("beach.png")
    sky = Selection.by_color(photo, (20, 130), threshold=15.0).remove_holes()
    soft = sky.feather(2.0, continues=True)
    soft.apply(photo, levels(photo, gamma=1.8)).save("bright.png")

    before, after = photo.to_array(u8), Image.open("bright.png").to_array(u8)
    for name, row, column in [("sky", 20, 20), ("cloud", 90, 450), ("horizon", 259, 20)]:
        print(name, soft.to_array()[row, column], before[row, column, :], after[row, column, :])
    print("sea", soft.to_array()[290, 20], before[290, 20, :], after[290, 20, :])
```

It prints how much each place is selected, and its colour before and after:

```text
sky 1.0 [ 72  92 120] [126 145 168]
cloud 1.0 [184 184 180] [213 213 210]
horizon 0.59973735 [102 122 120] [135 152 151]
sea 0.0 [32 64 74] [32 64 74]
```

The sea keeps its colour to the bit. The last row of the sky, beside the soft edge, is a little more
than half selected, so it gets part of the change. `continues=True` keeps the sky whole along the
edges of the picture.

## Shapes

`size` is the width and height of the picture, so `photo.size` fits. A `box` is left, top, right and
bottom, measured between pixels as in `Image.crop`: `(0, 0, 1, 1)` is the first pixel. The numbers
may have fractions and may lie outside the picture. A pixel that a shape covers in part is selected
by the share of it that is inside, which makes smooth edges. Numbers from variables are all `int` or
all `float`: write `float(width)` where a box or a polygon has both. The points of a polygon are
always floats.

`polygon` joins the last point to the first. Where its lines cross, an area counts if they go round
it, once or more.

## By colour

`threshold` says how far from the wanted colour a pixel may be, by CIEDE2000, the standard measure
of how different two colours look to the eye:

| Threshold | What it takes in |
| --- | --- |
| 1 | What the eye can hardly tell apart |
| 10, the usual | The shades of one colour in even light |
| 20 to 30 | A colour from light to shade |
| 100 | Black from white, and so nearly everything |

`by_color` looks at the whole picture. `region` starts at a pixel and takes in its neighbours, side
by side, as long as they look like the first one. `diagonal=True` lets it pass over corners as well.

A pixel is selected or it is not, so follow with `feather`. A fully clear pixel shows no colour and
is left out. To select just those, write
`Selection.by_color(image, "#00000000", transparent=True)`.

In a float picture, samples outside 0 to 1 count as the nearer end here.

## Along edges

`scissors` is GIMP's Intelligent Scissors, by the method of Mortensen and Barrett. Give it a few
pixels on the rim of a thing, in order. It finds the way from each to the next that keeps to the
edge, and selects what is inside:

```python
from images import Image
from images.selections import Selection


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    dark: Array[u8, 2] = Array.zeros((300, 400), u8)
    table = Image.fromarray(dark).convert("RGB")
    table.rectangle((0, 0, 399, 299), fill="#705030")
    table.ellipse((100, 60, 300, 240), fill="#d8d0c0")
    plate = Selection.scissors(table, [(200, 60), (300, 150), (200, 240), (100, 150)])
    mask = plate.to_array()
    print("middle", mask[150, 200], "table", mask[20, 20])
    print(f"{mask.astype(f64).sum():.0f} pixels where the plate has 28573")
```

It prints:

```text
middle 1.0 table 0.0
28574 pixels where the plate has 28573
```

Pixels on the outline are partly selected, so the edge is soft by itself. Three things help where an
outline goes astray:

- A point more. The way between two points may leave the box around them by half its longer side.
- A larger `scale` for a noisy picture. It blurs the picture before it looks for edges, by that many
  pixels.
- Points on the edge itself. A click beside it is not moved to it.

## Cutting out a soft thing

Hair, wool, smoke and what is out of focus have no outline: many pixels hold a mix of the thing and
of what is behind it. `foreground` finds how much of each pixel is the thing. Mark some pixels that
surely are, and some that surely are not; it works out the rest from the colours.

This program draws a woolly ball, whose rim fades over 20 pixels, before a wall that changes colour.
It marks the middle and the far outside, and prints how much ball there is in some of the pixels
between, and how much was found:

```python
from math import hypot

from images import Image
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    pixels: Array[f32, 3] = Array.zeros((200, 300, 3), f32)
    for row in range(200):
        for column in range(300):
            wool = max(0.0, min((80.0 - hypot(column - 150.0, row - 100.0)) / 20.0, 1.0))
            ball = [0.8, 0.3 + row / 1000.0, 0.2]
            wall = [0.2, 0.4 + column / 1500.0, 0.6]
            for channel in range(3):
                mix = wool * ball[channel] + (1.0 - wool) * wall[channel]
                pixels[row, column, channel] = f32(mix)
    photo = Image.fromarray(pixels).convert("RGB")

    inside = Selection.ellipse(photo.size, (100, 50, 200, 150))
    outside = ~Selection.ellipse(photo.size, (60, 10, 240, 190))
    ball_only = Selection.foreground(photo, inside, outside)
    for column in [90, 80, 75, 70, 60]:
        true = (80.0 - (150.0 - column)) / 20.0
        print(column, f"{max(0.0, min(true, 1.0)):.2f} {ball_only.to_array()[100, column]:.2f}")
```

It prints:

```text
90 1.00 1.00
80 0.50 0.49
75 0.25 0.24
70 0.00 0.00
60 0.00 0.00
```

The method is by Levin, Lischinski and Weiss. It takes the colours of thing and background to vary
little from one pixel to the next, so a strong pattern on both sides needs marks near the edge. A
rough selection gives good marks: shrink it for `inside`, and grow and invert it for `outside`.

Shrinking takes away legs, a tail or a handle as a whole where they are thinner than twice the
radius, and `foreground` then loses them too. With `keeps_thin=True` the middle fifth of such a part
stays:

```python
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    size = (400, 300)
    rough = Selection.ellipse(size, (40, 60, 240, 240))
    rough = rough | Selection.polygon(size, [(200, 130), (380, 200), (374, 220), (200, 165)])
    outside = ~rough.grow(20.0)
    for keeps_thin in [False, True]:
        inside = rough.shrink(20.0, keeps_thin=keeps_thin)
        print("body", inside.to_array()[150, 140], "tail", inside.to_array()[190, 320])
```

It prints:

```text
body 1.0 tail 0.0
body 1.0 tail 1.0
```

So draw the rough line round thin parts with the same room on both sides: what is in the middle
counts as surely in the thing.

A pixel that is half hair keeps the colour of the old background in its other half. On a new
background of another colour that shows as a faint rim.

## Joining

`|` adds two selections, `&` keeps what is in both, `-` takes the second away and `~` turns one
round. Of two partly selected pixels `|` takes the larger number and `&` the smaller, so an edge
does not get harder when a selection is joined with itself. Both must be for pictures of one size.

## Changing

| Method | Notes |
| --- | --- |
| `feather(radius)` | A Gaussian blur with the standard deviation `radius`. An edge fades over about four times the radius, half of it inside |
| `sharpen()` | Hard again, where half was selected |
| `grow(radius)`, `shrink(radius)` | By a disc, so corners become round. Soft edges stay soft. `shrink(radius, keeps_thin=True)` leaves the [middle of thin parts](#cutting-out-a-soft-thing) |
| `border(radius)` | A band that reaches `radius` to each side of the edge |
| `distort(distance, size)` | Each part of the outline moves up to `distance` in each direction, in bends about `size` wide. With `distance` above half of `size` parts come off |
| `remove_holes()` | A gap that reaches the edge of the picture is not a hole |

`feather`, `shrink`, `border` and `distort` ask what lies past the edges of the picture. Usually
nothing there is selected, so a selection of the whole picture fades or shrinks at its edges. With
`continues=True` it counts as going on, as with GIMP's "Selected areas continue outside the image".

## Using a selection

`selection.apply(image, changed)` works with any filter, your own too: change the whole picture, and
keep the change where selected. It mixes the two as light, and by their alpha.

`selection.bounds()` gives the smallest box around every pixel selected, even in small part, so
`image.crop(selection.bounds())` is Crop to Selection. A feathered selection reaches as far as its
soft edge does. When nothing is selected, `bounds` raises `ValueError`.

To lay a picture on another only there, give [`with_layer`](image-filters.md) the selection:

```python
from images import Image
from images.layers import Blend, with_layer
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    paper = Image.fromarray(Array.fill((60, 100, 3), u8(200)))
    ink = Image.fromarray(Array.fill((60, 100, 3), u8(128)))
    ring = Selection.ellipse(paper.size, (20, 0, 80, 60)).border(3.0)
    print(with_layer(paper, ink, Blend.MULTIPLY, selection=ring).to_array(u8)[30, 14:26, 0])
```

It prints:

```text
[200 200 200 100  99  99  99  99  99 200 200 200]
```

## As numbers and as a picture

`to_array()` gives the numbers, rows by columns, and `from_array` takes such an array, so a
selection can come from any sum:

```python
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    fade: Array[f32, 2] = Array.zeros((2, 5), f32)
    for column in range(5):
        fade[:, column] = f32(column / 4)
    top = Selection.rectangle((5, 2), (0, 0, 5, 1))
    print((Selection.from_array(fade) & top).to_array())
```

It prints:

```text
[[0.   0.25 0.5  0.75 1.  ]
 [0.   0.   0.   0.   0.  ]]
```

`to_image()` gives a grey picture, white where selected, and `from_image` reads one. So a selection
can also be painted by hand, which GIMP calls the Quick Mask.

## Keeping selections

GIMP keeps selections for later as channels of its own file format. Here each is a grey picture
saved beside the photograph, which any image program can open. This program saves two, opens and
joins them again, and saves a picture to look at, with red over what is not selected:

```python
from images import Image
from images.layers import with_layer
from images.selections import Selection


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.fromarray(Array.fill((60, 100, 3), u8(200)))
    sky = Selection.rectangle(photo.size, (0, 0, 100, 30)).feather(4.0, continues=True)
    moon = Selection.ellipse(photo.size, (40, 10, 60, 30))
    sky.to_image().convert("I;16").save("photo-sky.png")
    moon.to_image().convert("I;16").save("photo-moon.png")

    # Another day: open both again and join them.
    old_sky = Selection.from_image(Image.open("photo-sky.png"))
    old_moon = Selection.from_image(Image.open("photo-moon.png"))
    print("kept", abs(old_sky.to_array() - sky.to_array()).max() < 0.00001)
    only_sky = old_sky - old_moon

    # Red over what is not selected, to look at.
    red: Array[u8, 3] = Array.zeros((60, 100, 3), u8)
    red[:, :, 0] = u8(255)
    shown = with_layer(photo, Image.fromarray(red), opacity=0.5, selection=~only_sky)
    shown.save("look.png")
    pixels = shown.to_array(u8)
    print("sky ", pixels[5, 10, :])
    print("moon", pixels[20, 50, :])
```

It prints:

```text
kept True
sky  [200 200 200]
moon [230 146 146]
```

`convert("I;16")` keeps 65536 steps between unselected and selected. Without it the file has 256,
enough for most soft edges. To keep several selections in one file, save them as
[channels of an XCF file](image-layers.md#saving-an-xcf-file).

## Differences from GIMP

The definitions come from published standards and papers, which the
[list of sources](../../crates/driver/tests/fixtures/gimp/sources.md) names, and the numbers differ
from GIMP's:

- GIMP's colour threshold runs from 0 to 255. Here it is a CIEDE2000 difference, so the same number
  means something else.
- The feather radius is the standard deviation of the blur. The same number gives a wider edge than
  in GIMP.
- Selecting by colour gives hard edges, where GIMP can smooth them.
- The shape of round corners differs a little in `grow`, `shrink` and `border`.

Not built yet: choosing by one channel or by hue.

## Errors

| What went wrong | Error |
| --- | --- |
| A box that is upside down, a place or point that is not finite, a pixel outside the picture | `ValueError` |
| A `radius` or `distance` outside 0 to 10000, a `size` outside 1 to 10000, or a `threshold` below 0 | `ValueError`, which names the setting |
| A colour that cannot be read | `ValueError`, in Pillow's words |
| A number outside 0 to 1 in `from_array` or `from_image` | `ValueError` |
| Fewer than 3 points for `scissors`, or a `scale` outside 0 to 100 | `ValueError` |
| No mark inside or outside, a pixel marked as both, or a picture smaller than 3 by 3, for `foreground` | `ValueError` |
| Pictures or selections of different sizes | `ValueError` |

`region` and `scissors` also list `RuntimeError`, which no picture is known to cause.

## Cost

On 4 cores, for a drawn picture of 24 million 8-bit pixels: `by_color` 0.1 seconds, `region` 0.2,
`feather(10)` 0.05, `grow(10)` 0.1, `remove_holes` 0.4 and `apply` 0.1, or 0.6 for one of floats.
The time of `feather`, `grow`, `shrink` and `border` grows with the radius. `feather` is that fast
because it works only near the edges: a selection that is soft everywhere takes 0.2 seconds.
`keeps_thin` adds about 0.02 seconds to a `shrink` for every million pixels. A selection takes 4
bytes a pixel.

`by_color` and `region` measure each colour of an 8-bit picture of a million pixels or more once. A
picture that hardly repeats a colour, such as one of pure noise, and pictures of 16 bits or floats
are measured pixel by pixel, which takes about 0.5 seconds for 24 million pixels, and longer the
higher the `threshold` is.

`scissors` takes 0.6 seconds between two points 800 pixels apart. That grows with the square of the
distance, so an outline round a whole large photograph is faster with more points.

`foreground` takes 1.7 seconds in a picture of 4 million pixels where 150,000 are to be found, and
6.6 where 750,000 are. It needs about 200 bytes for each pixel of the box around those.
