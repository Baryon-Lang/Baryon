# Lamps, and pictures on solid bodies

`images.filters` hangs lamps over a picture from [`images`](images.md), and puts it on a sheet, a
ball, a box or a tin that is turned in space. These are the tools Lighting Effects and Map Object of
GIMP. [Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`lighting(image, lamps, material=Material(), heights=None, depth=10.0, around=None, distance=2.0)`](#a-picture-under-lamps) | The picture under lamps, with a relief or as a mirror if you like |
| [`Lamp.sun(azimuth=135.0, elevation=45.0, color="white", strength=1.0)`](#three-kinds-of-lamps) | Light from one direction |
| [`Lamp.point(at=(0.5, 0.5), height=0.5, color="white", strength=1.0)`](#three-kinds-of-lamps) | A bulb, which shines to all sides |
| [`Lamp.spot(at=(0.5, 0.0), height=0.5, aim=(0.5, 0.5), angle=40.0, softness=0.3, color="white", strength=1.0)`](#three-kinds-of-lamps) | A bulb in a shade, which shines in a cone |
| [`Material(ambient=0.3, diffuse=1.0, specular=0.5, shine=27.0, metallic=False, mirror=0.0)`](#what-a-material-is) | Paper, varnish, metal or glass |
| [`on_plane(image, turn=(0.0, 0.0, 0.0), at=(0.5, 0.5), tiled=False, ...)`](#a-picture-on-a-body) | A sheet that is turned in space, or a floor without an end |
| [`on_sphere(image, turn=(0.0, 0.0, 0.0), radius=0.4, at=(0.5, 0.5), ...)`](#a-picture-on-a-body) | A ball, such as a globe |
| [`on_box(images, turn=(25.0, -35.0, 0.0), size=(0.5, 0.5, 0.5), at=(0.5, 0.5), ...)`](#a-picture-on-a-body) | A box with one picture, or six |
| [`on_cylinder(images, turn=(20.0, 0.0, 0.0), radius=0.25, length=0.6, at=(0.5, 0.5), ...)`](#a-picture-on-a-body) | A tin with one picture, or a label, a lid and a bottom |

The four bodies also take `lamps=None`, `material=Material()`, `around=None` and `distance=2.0`.

## A globe and a poster at night

```python
from images import Image
from images.filters import Lamp, Material, lighting, on_sphere


def main() -> Raises[None, ValueError]:
    # A world with one continent, 360 degrees wide and 180 high.
    world = Image.new("RGB", (360, 180), "#2060a0")
    world.ellipse((150, 50, 230, 120), "#60a040")
    globe = on_sphere(world, (20.0, 0.0, 0.0), material=Material(shine=60.0))
    print(globe.size, globe.mode)
    print("the land", globe.getpixel((180, 90)), "and beside the globe", globe.getpixel((20, 90)))

    # Two lamps over a wall, one of them red.
    wall = Image.new("RGB", (300, 200), "#a0a0a0")
    lamps = [
        Lamp.spot((0.25, 0.0), 0.5, (0.25, 0.5)),
        Lamp.spot((0.75, 0.0), 0.5, (0.75, 0.5), color="red"),
    ]
    night = lighting(wall, lamps, Material(specular=0.0))
    print("white", night.getpixel((75, 90)), "red", night.getpixel((225, 90)))
    print("between them", night.getpixel((150, 20)))
```

It prints:

```text
(360, 180) RGBA
the land [96, 160, 64, 255] and beside the globe [0, 0, 0, 0]
white [137, 137, 137] red [137, 91, 91]
between them [91, 91, 91]
```

## A picture under lamps

`lighting` keeps the picture where it is and only makes it lighter or darker. Where no lamp shines,
the `ambient` part of the material is left, which is 0.3 of the light. The result has the mode of
the picture.

`heights` is a second picture of the same size that gives the first a relief: white is `depth`
pixels higher than black. Lines and letters are best blurred a little before, or their edges are as
steep as walls. [`bump_map`](image-mapping.md#the-relief-of-another-picture) does the same for one
lamp without highlights, takes a smaller map that repeats, and is faster.

## Three kinds of lamps

`Lamp.sun` is so far away that its light is the same everywhere. It comes from `azimuth` degrees
against the clock, 135 being the upper left, and stands `elevation` degrees above the picture.

`Lamp.point` and `Lamp.spot` hang at `at`, in shares of the width and the height from the upper left
corner, and `height` shorter sides in front of the picture. They may hang beside it. `strength` is
how light they make the place right below them, and their light fades with the square of the
distance. A spot shines on the place `aim`; its cone is `angle` degrees wide, and the outer
`softness` of it fades.

Lamps add up, as light does, so three of strength 1 make a picture too light. No lamp throws a
shadow.

## What a material is

The light of a place is the picture times `ambient`, and times `diffuse` for the lamps, weaker the
more askew they shine on it. Then comes the highlight, `specular` times the light of the lamp. The
higher `shine` is, the smaller it gets. Such a material looks like plastic or varnish; with
`metallic` the highlight has the colour of the picture. For paper set `specular=0.0`.

`mirror` is the share of a place that mirrors `around`, a picture of the surroundings that goes once
round, 360 degrees wide and 180 high, as a phone makes it. Its middle lies behind the eye. Without
`around` nothing is mirrored.

To see a picture on a body as it is, without any light, take
`Material(ambient=1.0, diffuse=0.0, specular=0.0)`.

## A picture on a body

`turn` is in degrees: the front goes down by the first, then to the right by the second, and at last
the whole turns with the clock by the third. So `(-70.0, 0.0, 0.0)` lays a sheet on the floor, with
its upper edge far away, and `(20.0, 0.0, 0.0)` shows the top of a box. Sizes are in shares of the
shorter side of the picture, and the middle of the body lies at `at`.

- A sheet without a turn is the picture as it was. Its back shows it mirrored.
- On a ball the picture goes once round, as a map of the world on which each degree is as wide and
  as high as every other. Its middle is in front.
- A box takes the front, the back, the left, the right, the top and the bottom, or one picture for
  all six.
- A tin takes the label, which goes once round, the top and the bottom, or one picture for all
  three.

The eye is `distance` longer sides before the middle: the nearer it is, the more a body tapers away
from it. Without `lamps` one white sun shines from the upper left.

The result has the size of the first picture, and an alpha, clear beside the body. Lay it on a
background with [`with_layer`](image-filters.md#laying-one-picture-on-another). Clear places of a
picture on a body are holes through which the background is seen, not the other side of the body.

## Errors

| When | What |
| --- | --- |
| An `elevation` that is not above 0 and at most 90, a `height` of a lamp that is not above 0 and at most 1000, an `angle` that is not above 0 and at most 180, a `softness` outside 0 to 1, or a `strength` below 0 | `ValueError` |
| A setting of a material that is negative, or a `mirror` above 1, when a filter uses it | `ValueError` |
| `heights` of another size than the picture, or a `distance` outside 0.1 to 1000 | `ValueError` |
| A `radius`, a `length` or a side of a box that is not above 0 and at most 100, or a body so large that the eye is inside it | `ValueError` |
| Not 1 or 6 pictures for a box, or not 1 or 3 for a cylinder, or one of several without pixels | `ValueError` |
| Any setting that is not finite, or a colour that is not one | `ValueError` |

## Where it differs from GIMP

The rules are Phong's, as the manual describes them, but the numbers of the lamps and materials are
our own, and all sums are done with light, not with the numbers of the file. There is no limit of
six lamps. The result always has the size of the picture. Heights rise evenly; for another curve
change the map with [`curves`](image-filters.md) before. There is no transparency by height: make it
with a [mask](image-layers.md).

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a picture of 24 million 8-bit RGB pixels:

| Function | Seconds |
| --- | --- |
| `lighting` with one lamp | 0.5 |
| `lighting` with three lamps, or with `heights` | 0.7 |
| `on_plane` | 1.7, and 3.1 for a floor without an end |
| `on_sphere` | 1.2 |
| `on_box` | 1.3 |
| `on_cylinder` | 0.9 |

Such a program holds 0.4 GB at the most for `lighting` and 0.9 GB for a body, where the picture
alone takes 0.07: the light is kept as 32-bit floats, and a body needs smaller copies of the picture
too.