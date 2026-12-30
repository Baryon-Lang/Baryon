# Shadows, glows and edges of a shape

`images.filters` draws what follows the shape of a picture from [`images`](images.md): the shadow
behind it, a glow inside it, and an edge that catches the light. These are tools of GIMP's Light and
Shadow menu, as are those of [Light in a photograph](image-lights.md).
[Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`drop_shadow(image, offset=(20, 20), radius=10.0, color="black", opacity=0.5, grow=0.0, metric=Metric.EUCLIDEAN, expand=True)`](#a-soft-shadow) | A soft shadow on a wall behind the picture |
| [`long_shadow(image, angle=45.0, length=100.0, color="black", opacity=1.0, midpoint=None, expand=True)`](#a-long-shadow) | A long, hard shadow, as on flat signs |
| [`perspective_shadow(image, angle=45.0, length=1.0, horizon=5.0, radius=3.0, color="black", opacity=0.8, expand=True)`](#a-shadow-on-the-ground) | The shadow of something that stands on the ground |
| [`inner_glow(image, radius=10.0, color="white", opacity=1.0, grow=4.0, offset=(0, 0), metric=Metric.EUCLIDEAN)`](#a-glow-inside) | A glow, or a dark shade, that comes in from the edge |
| [`bevel(image, width=10.0, shape=Bevel.CHAMFER, azimuth=135.0, elevation=45.0, depth=1.0, metric=Metric.EUCLIDEAN)`](#a-slanted-edge) | A slanted or round edge under a lamp |
| [`lift(image, offset=(6, 6), radius=6.0, color="black", opacity=0.4, highlight="white", shine=0.26, edge=1, expand=True)`](#a-pane-of-glass) | A pane of glass above what is behind it |

## A sign and a screenshot

```python
from images import Image
from images.filters import bevel, drop_shadow, long_shadow


def main() -> Raises[None, ValueError]:
    # A screenshot has no clear parts, so the shadow is that of its rectangle.
    window = Image.new("RGB", (300, 200), "#f4f4f4")
    figure = drop_shadow(window, (0, 10), 12.0, opacity=0.4)
    print(figure.size, figure.mode)

    # A round sign on a clear ground.
    sign = Image.new("RGBA", (120, 120), "#00000000")
    sign.ellipse((20, 20, 79, 79), "#ffd040")
    icon = long_shadow(bevel(sign, 5.0), length=60.0, color="#305070", expand=False)
    print("the sign", icon.getpixel((50, 50)))
    print("its light and its dark side", icon.getpixel((30, 31)), icon.getpixel((69, 68)))
    print("its shadow", icon.getpixel((90, 90)), "and beyond", icon.getpixel((115, 115)))
```

It prints:

```text
(374, 274) RGBA
the sign [255, 208, 64, 255]
its light and its dark side [255, 242, 76, 255] [99, 80, 19, 255]
its shadow [48, 80, 112, 255] and beyond [0, 0, 0, 0]
```

**The shape** is what is not clear in the picture: letters or a person cut out of a photograph. A
picture without clear parts is a rectangle, and `expand` makes the result large enough to show the
shadow around it. Without `expand` the size stays, which suits a layer among others. The three
shadows and `lift` give a picture with an alpha, the shadow in it as clear as it is; lay it on a
background with [`with_layer`](image-filters.md#laying-one-picture-on-another).

## A soft shadow

`drop_shadow` moves the shape by `offset`, columns to the right and rows down, and blurs it by
`radius` as `gaussian_blur` does. Before that it can `grow` by some pixels, or shrink below 0.
`metric` says which corners a grown shadow has: round with `Metric.EUCLIDEAN`, square with
`Metric.CHEBYSHEV`, on a point with `Metric.MANHATTAN`. An `opacity` above 1, up to 2, makes the
soft edge more solid too.

## A long shadow

`long_shadow` draws the shape along a straight line to `angle` degrees with the clock from the
right: 45 is the lower right. It ends after `length` pixels, or not at all when that is `inf`, and
then the size of the picture stays. With a `midpoint` the shadow fades. That many pixels from the
shape it is half as dark; with an end it is gone there, and without one it is half as dark again
after each further `midpoint`.

## A shadow on the ground

`perspective_shadow` takes the lowest line of the shape for its foot and lays the shadow on the
ground behind it, as if the light stood in front. `angle` counts against the clock from the right:
90 is straight away from the eye. `length` and `horizon` are in heights of the shape. All lines on
the ground meet at the horizon, so the shadow gets narrower on its way there, and its tip must stay
below.

## A glow inside

`inner_glow` takes what lies around the shape, lets it `grow` into it, moves it by `offset` and
blurs it by `radius`, in one `color`. A light colour glows. A dark one with an `offset` makes the
shape look like a hole cut in paper. How clear the picture is does not change.

## A slanted edge

`bevel` raises the shape over `width` pixels from its edge, in a straight slope to a level top with
`Bevel.CHAMFER` and round as a cushion with `Bevel.BUMP`. The light comes from `azimuth` degrees
against the clock, 135 being the upper left, and stands `elevation` degrees high. The side towards
it gets lighter, the other darker, and level places stay as they are. `depth` is how steep the slope
is, and below 0 the shape is pressed in.

## A pane of glass

`lift` is what GIMP calls the Xach-Effect: the shadow of `drop_shadow`, a rim of `edge` pixels in
the colour `highlight` on the sides away from the shadow, and `shine` of that colour over the whole
shape.

## Errors

| When | What |
| --- | --- |
| A `radius` outside 0 to 1000000, an `opacity` outside 0 to 2, or a `shine` outside 0 to 1 | `ValueError` |
| An `offset` of more than 1000000 pixels, or a `grow` outside -10000 to 10000 | `ValueError` |
| A `length` of `long_shadow` below 0 or above 1000000, but for `inf`, or a `midpoint` that is not between 0 and it | `ValueError` |
| An `angle` of `perspective_shadow` that is not between 0 and 180, a `length` that is not above 0 and at most 100, or a tip that is not below the `horizon` | `ValueError` |
| A `width` that is not above 0 and at most 1000000, an `elevation` that is not above 0 and at most 90, or an `edge` outside 0 to 10000 | `ValueError` |
| An `angle`, an `azimuth` or a `depth` that is not finite, or a colour that is not one | `ValueError` |

## Where it differs from GIMP

The rules are geometry, so the shadows lie where GIMP's do. How they fade and how light the edges
are is our own rule, and the numbers of `bevel` mean something else. `long_shadow` has `length=inf`
and `midpoint` in place of four styles, and always gives the picture with its shadow. `inner_glow`
gives the picture with its glow, where GIMP's puts the glow in the place of the layer, and needs no
repair of thin corners. `lift` gives one picture, not three layers. The effects of a layer that
follow it when it changes are [`Effect`](image-layers.md) of `images.layers`.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a picture of 24 million 8-bit RGBA pixels:

| Function | Seconds |
| --- | --- |
| `drop_shadow` | 0.7, and 1.2 with a `grow` |
| `long_shadow` | 0.7, with a `midpoint` too |
| `perspective_shadow` | 0.7 |
| `inner_glow` | 1.1 |
| `bevel` | 0.8 |
| `lift` | 1.2 |

Such a program holds 1.1 to 1.3 GB at the most, and 1.8 GB for `lift`, where a program that only
copies the picture holds 0.2: the shape and the light are kept as 32-bit floats.
