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

All five calculate with the light itself, not with the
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
| A `center` more than 1e9 pictures away | `ValueError` |

## Where it differs from GIMP

The rules behind all five are our own, so the same settings give another picture of the same kind.
Colours are `color`, sizes in pixels, and shares go from 0 to 1. `sparkle` finds its points as
described above, and its rays have one colour each. `lens_flare` has three settings, where GIMP's
Lens Flare has only the place. Gradient Flare, which lets a person draw the parts of a flare, is not
here. The shadows and glows of a shape are on [a page of their own](image-shadows.md), and the lamps
of the same menu are planned.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels:

| Function | Seconds |
| --- | --- |
| `sparkle` | 0.2 |
| `vignette` | 0.4 |
| `supernova` | 0.5 |
| `lens_flare` | 0.8 |
| `bloom` with a `radius` of 10 | 1.2 |
