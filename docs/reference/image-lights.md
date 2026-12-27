# Light in a photograph

`images.filters` adds light to a picture from [`images`](images.md) or takes it away, as a lens and
the air in front of it do. These are tools of GIMP's Light and Shadow menu.
[Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`bloom(image, threshold=0.7, softness=0.15, radius=10.0, strength=0.5, limit=False)`](#a-glow-around-light-places) | Light places glow into what lies around them |
| [`vignette(image, color="black", shape=Fade.ROUND, radius=1.2, softness=0.8, gamma=2.0, proportion=1.0, squeeze=0.0, center=(0.5, 0.5), angle=0.0)`](#dark-corners) | The corners fade to a colour |
| [`supernova(image, center=(0.5, 0.5), radius=20.0, spokes=100, color="#6688ff", hues=0.0, seed=0)`](#a-burst-of-light) | A burst of light with many thin rays |
| [`sparkle(image, threshold=0.9, length=40, points=4, angle=15.0, strength=1.0, density=1.0, color=None, seed=0)`](#stars-on-the-lightest-points) | Stars on the lightest points |
| [`lens_flare(image, center=(0.25, 0.25), size=1.0, strength=1.0)`](#a-lamp-in-the-lens) | A lamp shines into the lens |
| [`gradient_flare(image, center=(0.25, 0.25), radius=100.0, glows=None, reflections=None, rotation=0.0, hue=0.0)`](#a-flare-of-your-own) | A flare whose parts a program draws itself |

## A street at night

```python
from images import Image
from images.filters import bloom, sparkle, vignette


def main() -> Raises[None, ValueError]:
    street = Image.new("RGB", (300, 200), "#182030")
    for x in [60, 150, 240]:
        street.ellipse((x - 4, 56, x + 4, 64), "#fff0c0")
    glowing = bloom(street, radius=6.0, strength=2.0)
    print("beside a lamp", street.getpixel((156, 60)), glowing.getpixel((156, 60)))
    starry = sparkle(glowing, length=30, angle=0.0)
    print("on a ray", glowing.getpixel((165, 60)), starry.getpixel((165, 60)))
    framed = vignette(starry, radius=1.0, softness=0.5)
    print("middle and corner", framed.getpixel((150, 100)), framed.getpixel((0, 0)))
```

It prints:

```text
beside a lamp [24, 32, 48] [149, 141, 119]
on a ray [60, 61, 62] [145, 145, 132]
middle and corner [24, 32, 48] [0, 1, 2]
```

All six calculate with the light itself, not with the
numbers of the file, and what is clear stays clear.

## A glow around light places

A pixel lighter than `threshold`, a share of the way from black to white, glows. From `softness`
below the threshold to as much above it the glow sets in. The light spreads as a blur of `radius`
pixels does, and `strength` times that light is added. Large light places can then grow to plain
white, where a picture of floats keeps what is above it. With `limit` the two are joined as two
slides on one screen, and white is never passed.

## Dark corners

`vignette` mixes `color` in, more the farther a pixel is from `center`. At `radius`, in halves of
the picture's diagonal, the colour covers everything. The outer share `softness` of the way there is
the fade, and `gamma` bends it: above 1 it sets in later.

| `shape` | What the edge of the fade looks like |
| --- | --- |
| `Fade.ROUND` | An ellipse as wide and as high as the picture; a circle with `proportion=0` |
| `Fade.SQUARE` | A rectangle, or a square |
| `Fade.DIAMOND` | A square on its corner |
| `Fade.ACROSS`, `Fade.DOWN` | Two straight lines, left and right, or above and below |

`squeeze`, between -1 and 1, makes the shape narrower above 0 and flatter below. `angle` turns it
with the clock, in degrees.

## A burst of light

The light of `supernova` is white up to `radius` pixels around `center` and falls off outside. Each
of the `spokes` rays has a strength of its own, by chance, and goes over into its neighbours.
`color` is the colour of the rays, and with `hues` above 0 each takes one that is up to that share
of the circle of colours away. The same `seed` gives the same rays.

## Stars on the lightest points

`sparkle` puts a star on each point that is lighter than `threshold` and the lightest within about
half a `length`. A lamp of many equal pixels gets one star, in its middle. A star has `points` rays
of `length` pixels, the first turned by `angle` degrees against the clock from the right, and half
as long ones between them. Their colour is that of the point, or `color`. With `density` below 1
only that share of the points gets a star, picked by chance with the `seed`.

## A lamp in the lens

`lens_flare` puts a glow and a thin ring around the lamp at `center`, and a row of faint discs on
the line through the lamp and the middle of the picture. Those are reflections between the glasses
of a lens, which lie on that line in a real one too. `size` makes all of it larger, and `strength`
lighter.

## A flare of your own

`gradient_flare` draws each part of a flare with gradients. Without parts it is a sun with a glow,
rays and a row of coloured discs. `radius` is in pixels, and the sizes of the parts are shares of
it. `rotation` turns the whole flare with the clock, and `hue` turns its colours, both in degrees.

A `Glow` lies around the centre, and with `rays` it is a star:

| Field | What it is |
| --- | --- |
| `colors` | Stops from the centre, 0, to the edge, 1: a place and a colour each, as in [`Gradient`](image-fills.md) |
| `around` | Stops around the circle, from the right with the clock: 0.25 is below. They filter `colors` as coloured glass does |
| `reach` | How far it goes out in each direction: a place on the circle and a share of `size` each |
| `size`, `opacity`, `turn` | A share of the radius; 0 to 1; degrees with the clock |
| `rays`, `thickness` | How many rays, up to 1000, and the share of the circle that they cover at the centre. Each gets thinner to a point |
| `shine` | `Shine.SCREEN`, which never gets lighter than white, `Shine.ADD`, which adds the light, or `Shine.COVER`, which paints over the picture and can darken it |

`Reflections` are the second flares, a row of discs on a line. Chance gives each its place and its
size, between a quarter of `size` and all of it, and the same `seed` gives the same ones. The line
is `length` radii long and goes through the middle of the picture, or at an `angle` in degrees with
the clock from the right. `colors` go from the middle of a disc to its rim, `along` filters them by
the place on the line, and with `sides` from 3 to 100 the discs have corners. `count`, `turn`,
`opacity` and `shine` are as above.

```python
from images import Image
from images.filters import Glow, Reflections, gradient_flare


def main() -> Raises[None, ValueError]:
    night = Image.new("RGB", (300, 200), "#101828")
    star = Glow([(0.0, "white"), (1.0, "#4060ff00")], rays=6, thickness=0.3)
    halo = Glow([(0.0, "#ffffc0"), (1.0, "#ff800000")], size=0.5)
    lens = Reflections([(0.0, "#40ff8020"), (1.0, "#40ff8080")], count=5, sides=6)
    lit = gradient_flare(night, (0.3, 0.3), 60.0, [star, halo], lens)
    print("the sky   ", lit.getpixel((280, 20)))
    print("the centre", lit.getpixel((90, 60)))
    print("on a ray  ", lit.getpixel((130, 60)))
    print("beside it ", lit.getpixel((130, 75)))
```

It prints:

```text
the sky    [16, 24, 40]
the centre [253, 254, 215]
on a ray   [155, 156, 157]
beside it  [16, 24, 40]
```

## Errors

| When | What |
| --- | --- |
| A `threshold`, a `softness`, a `proportion`, a `density` or `hues` outside 0 to 1 | `ValueError` |
| A `radius` of `bloom` outside 0 to 1000000, or one of the others that is not above 0 | `ValueError` |
| A `strength` below 0, or a `gamma` that is not above 0 | `ValueError` |
| A `squeeze` that is not between -1 and 1, or an `angle` that is not finite | `ValueError` |
| `spokes` outside 1 to 100000, `length` outside 1 to 10000, or `points` outside 1 to 100 | `ValueError` |
| A `size` that is not above 0 and at most 1000 | `ValueError` |
| A `color` that is not one, or a `seed` below 0 | `ValueError` |
| Stops of a flare that are none, out of order, or outside 0 to 1 | `ValueError` |
| A `radius`, `size` or `length` of a flare outside 0 to 1000000, a `thickness`, `opacity` or `reach` outside 0 to 1 | `ValueError` |
| `rays` or `count` outside 0 to 1000, or `sides` that are not 0 or 3 to 100 | `ValueError` |
| A `center` more than 1e9 pictures away | `ValueError` |

## Where it differs from GIMP

The rules behind all six are our own, so the same settings give another picture of the same kind.
Colours are `color`, sizes in pixels, and shares go from 0 to 1. `sparkle` finds its points as
described above, and its rays have one colour each. `lens_flare` has three settings, where GIMP's
Lens Flare has only the place. `gradient_flare` has the parts of GIMP's Gradient Flare, with their
settings as numbers and lists: it reads none of GIMP's flare files, a `reach` takes the place of the
size gradient, and there is no Overlay among the ways to paint. The shadows and glows of a shape are
on [a page of their own](image-shadows.md), and its lamps on [another](image-lamps.md).

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels:

| Function | Seconds |
| --- | --- |
| `sparkle` | 0.2 |
| `gradient_flare` with a `radius` of 1000 | 0.4 |
| `vignette` | 0.4 |
| `supernova` | 0.5 |
| `lens_flare` | 0.8 |
| `bloom` with a `radius` of 10 | 1.2 |
