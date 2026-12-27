# Bending pictures

`images.filters` bends a picture from [`images`](images.md) as water, a lens or a ball does, blows
its wet paint about, or treats it as cloth and paper. These are the tools of GIMP's Distorts menu
that move pixels; [Relief, prints and tiles](image-prints.md) has the others. [Image filters and
layers](image-filters.md) explains what holds for all filters: a picture goes in, and a new one of
the same mode and size comes out. It is a **preview**: [1.0.0 does not
promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`ripple(image, amplitude=25.0, period=200.0, phase=0.0, angle=0.0, wave=Wave.SINE, border=Border.CLAMP)`](#waves) | Waves that run one way |
| [`waves(image, amplitude=25.0, period=100.0, phase=0.0, center=(0.5, 0.5), aspect=1.0, border=Border.CLAMP)`](#waves) | Rings, as round a stone in water |
| [`whirl_pinch(image, whirl=90.0, pinch=0.0, radius=1.0, center=(0.5, 0.5), border=Border.CLAMP)`](#whirls-balls-and-glass) | Stirs it, draws it in or blows it up |
| [`spherize(image, amount=1.0, curvature=1.0, along=Along.BOTH, border=Border.CLAMP)`](#whirls-balls-and-glass) | Wraps it round a ball or a column |
| [`apply_lens(image, refraction=1.7, keep_around=True)`](#whirls-balls-and-glass) | Lays half a ball of glass on it |
| [`lens_distortion(image, main=0.0, edge=0.0, zoom=1.0, center=(0.5, 0.5), border=Border.NONE)`](#straight-lines-from-a-wide-lens) | Makes bent lines straight, or straight ones bent |
| [`polar_coordinates(image, to_circle=True, angle=0.0, depth=1.0, backwards=False, from_top=False, border=Border.NONE)`](#rings) | Bends it into a ring, and lays a ring out straight |
| [`kaleidoscope(image, mirrors=6, angle=0.0, turn=0.0, zoom=1.0, center=(0.5, 0.5), border=Border.LOOP)`](#mirrors-and-torn-rows) | One wedge of it, again and again between mirrors |
| [`shift(image, amount=5, down=False, seed=0, border=Border.CLAMP)`](#mirrors-and-torn-rows) | Moves each row to the side at random |
| [`wind(image, strength=10, threshold=0.05, blast=False, gust=Gust.LIGHT, from_right=False, seed=0)`](#wind) | Blows the paint of edges to the side |
| [`value_propagate(image, toward=Toward.LIGHT, low=0.0, high=1.0, rate=1.0, sides=(True, True, True, True))`](#wind) | Lets the light, the dark, the solid or the clear grow by a pixel |
| [`blinds(image, angle=30.0, slats=3, upright=False, border=Border.NONE)`](#cloth-and-paper) | Paints it on the slats of a blind |
| [`curve_bend(image, upper, lower, border=Border.NONE)`](#cloth-and-paper) | Lays its upper and lower edge along two curves |
| [`page_curl(image, size=0.5, radius=30.0, corner=Corner.LOWER_RIGHT, angle=45.0, back="white", see_through=0.2, shade=True)`](#cloth-and-paper) | Lifts a corner and rolls it back |

To push parts of a picture about by hand, use [`warp`](image-retouch.md#warp). To turn, scale or
slant all of it, use [`images.transforms`](image-transforms.md).

## A lens, a ring and a whirl

```python
from images import Image
from images.filters import Border, lens_distortion, polar_coordinates, whirl_pinch


def main() -> Raises[None, ValueError]:
    page = Image.new("RGB", (200, 200), "white")
    page.line([(0, 20), (199, 20)], "black", width=3)
    bent = lens_distortion(page, 0.3, border=Border.WHITE)
    straight = lens_distortion(bent, -0.3, 0.2, border=Border.WHITE)
    for name, picture in [("a wide lens", bent), ("taken back", straight)]:
        rows: list[int] = []
        for column in [40, 100, 160]:
            pixels = picture.to_array(u8)
            dark = min(range(60), key=lambda row: int(pixels[row, column, 0]))
            rows.append(dark)
        print(name, rows)

    ring = polar_coordinates(page)
    print("ring", ring.getpixel((100, 10)), ring.getpixel((189, 100)), ring.getpixel((100, 50)))
    stirred = whirl_pinch(page, 90.0)
    print("stirred", stirred.getpixel((100, 20)), stirred.getpixel((0, 20)))
```

It prints:

```text
a wide lens [29, 26, 29]
taken back [21, 20, 21]
ring [0, 0, 0] [0, 0, 0] [255, 255, 255]
stirred [229, 229, 229] [0, 0, 0]
```

## What all of them do

- Lengths are in pixels. A `center` is a share of the width and of the height, (0.5, 0.5) being the
  middle.
- `border` says what is seen past the edges, as in
  [`convolve`](image-blurs.md#other-uses-of-an-area): with `CLAMP` the last pixel goes on, with
  `LOOP` the picture begins again, and with `NONE` there is nothing, which is black in a picture
  without alpha.
- Each pixel of the new picture asks where in the old one its colour is, and takes it from there as
  light, between the pixels by the curve of Catmull and Rom. Where the picture shrinks, so that one
  pixel sees several, it is the mean of up to 8 by 8 places, and a fine pattern turns to an even
  tone in place of a flicker. Without a change to make, the picture comes back as it was.
- Bending twice blurs a little more than bending once.

## Waves

`ripple` pulls each pixel up to `amplitude` to the side of the way the waves run, which is `angle`
degrees clockwise from the right. `period` is from one wave to the next. `wave` is `SINE`,
`TRIANGLE` or `SAWTOOTH`, whose jump tears the picture. `waves` pulls outward and inward from
`center`, in rings or, with another `aspect` than 1, in ovals. In both a `phase` that grows from 0
to 1 over several pictures makes the waves run.

## Whirls, balls and glass

`whirl_pinch` turns the middle by `whirl` degrees against the clock and draws it in, or with a
`pinch` below 0 blows it up. Both fade to nothing at `radius`, 1 for the largest circle that fits.
A pinch and its negative undo each other.

`spherize` shows the picture as if it were printed on a ball and seen from above: the middle is
nearer, and the rim falls away. `curvature` is how much of the ball is there, `amount` how far to
go, below 0 for a hollow. `Along.WIDTH` and `Along.HEIGHT` make a column of it. `apply_lens` follows
the light through half a ball of glass by Snell's law, `refraction` being 1.5 for window glass and
2.4 for diamond.

## Straight lines from a wide lens

A wide lens lets straight lines at the edge bulge outward, and a long one lets them bend inward.
`lens_distortion` takes that back: a pixel at the distance r from `center`, 1 at the corner, shows
what was at r (1 + `main` r² + `edge` r⁴), the rule of Brown (1966). A `main` of -0.05 to -0.1
straightens most wide lenses. A picture that a program for photogrammetry measured has these two as
k1 and k2, for lengths in half diagonals. `zoom` hides the bent rim.

## Rings

`polar_coordinates` bends the picture so that its bottom edge comes into the middle and its top edge
outside, from the top clockwise. A wide picture of a horizon whose ends match becomes a small
planet. `to_circle=False` with the same settings lays a ring out straight, to read what is written
on a coin or a tyre. `depth` says how round it is: 1 is a circle, and 0 fills the whole picture.

## Mirrors and torn rows

`kaleidoscope` takes the wedge of the picture that begins `angle` degrees clockwise from the right,
half a turn divided by `mirrors` wide, and repeats it round `center`, every other time mirrored.
`turn` turns what comes out. `shift` moves each row by a random whole number of pixels up to
`amount`, or with `down` each column.

## Wind

`wind` blows from the left, or `from_right`: wherever a light thing ends, thin trails of random
length up to `strength` run on over the dark behind it and fade. `Gust.DARK` lets dark things trail
over light ones, and `Gust.BOTH` both. `blast` gives thick trails that do not fade. With more
`threshold` only strong edges trail. For a wind from above, turn the picture before and after with
`transpose`.

`value_propagate` lets each pixel take the lightest colour among itself and the pixels beside, above
and below it, so light things grow. `Toward.DARK` makes letters bolder, and `Toward.SOLID` pushes
the edge of a cut-out layer outward by a pixel, `Toward.CLEAR` inward. `low` and `high` say which
differences count, and `sides` which neighbours: left, right, above, below. For more than a pixel,
call it again, or use [`dilate`](image-detail.md) for a square of light.

## Cloth and paper

`blinds` turns `slats` by `angle` degrees about their middle lines, so that gaps open between them.

`curve_bend` bends a banner. Each curve is a list of points, from left to right: how far along the
width, and how far down the height, both from 0 to 1. The picture reaches from the upper curve to
the lower one in each column. A flat edge is one point, `[(0.0, 0.0)]` above and `[(0.0, 1.0)]`
below.

`page_curl` lifts a `corner` and rolls it over the page. `size` is how much of the way across is
lifted, `radius` how thick the roll is, and `angle` which way it goes: 0 turns the page from the
side, as in a book, 90 from below or above. What is uncovered is clear, so what comes back has an
alpha even where the picture had none; lay it on the next page with
[`with_layer`](image-filters.md):

```python
from images import Image
from images.filters import page_curl
from images.layers import with_layer


def main() -> Raises[None, ValueError]:
    first = page_curl(Image.new("RGB", (200, 200), "navy"), 0.4, 15.0, see_through=0.0)
    book = with_layer(Image.new("RGB", (200, 200), "orange"), first)
    print(first.mode, first.getpixel((195, 195)))
    print(book.getpixel((20, 20)), book.getpixel((110, 110)), book.getpixel((195, 195)))
```

It prints the first page, its back and the next page:

```text
RGBA [0, 0, 0, 0]
[0, 0, 128] [255, 255, 255] [255, 165, 0]
```

`blinds` and `curve_bend` keep the mode, so in a picture without alpha the gaps are black, or white
with `Border.WHITE`. `CLAMP` and `LOOP` make no sense there and are refused.

## Errors

| When | What |
| --- | --- |
| A setting that is not finite, or a `center` more than 1e9 pictures away | `ValueError` |
| A `period`, `aspect`, `radius` or `zoom` of 0 or below | `ValueError` |
| `pinch`, `main`, `edge` or `amount` of `spherize` outside -1 to 1 | `ValueError` |
| `depth` or `curvature` outside 0 to 1, `refraction` outside 1 to 100, or `mirrors` outside 1 to 1000 | `ValueError` |
| `strength` of `wind` or `slats` outside 1 to 1,000,000, or `radius` of `page_curl` outside 1 to 1,000,000 | `ValueError` |
| `threshold`, `low`, `high`, `rate`, `size` or `see_through` outside 0 to 1, or `low` above `high` | `ValueError` |
| `angle` of `blinds` or `page_curl` outside 0 to 90, or a `back` that is no colour | `ValueError` |
| A curve without a point, with one outside 0 to 1, or not from left to right | `ValueError` |
| `Border.CLAMP` or `Border.LOOP` for `blinds` or `curve_bend` | `ValueError` |
| An `amount` of `shift` outside 0 to 1,000,000, or a `seed` below 0 | `ValueError` |

## Where it differs from GIMP

The formulas are geometry or our own, stand with each function, and give another picture for the
same settings: `whirl_pinch` works in a circle and not in an oval, and `lens_distortion` takes k1
and k2 and not -100 to 100. Ripple's Tileable, Brighten of Lens Distortion, Spherize's Angle of View
and the Offset, Trim and Expand of Kaleidoscope are not here.
Value Propagate has no way towards middle values or towards one colour, Curve Bend does not turn the
picture, and Page Curl gives the page back and no layer of its own.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels, at the usual settings:

| Function | Seconds |
| --- | --- |
| `shift` | 0.5 |
| `lens_distortion`, `kaleidoscope` | 1.4 |
| `apply_lens`, `ripple`, `spherize` | 1.8, 1.9, 2.0 |
| `whirl_pinch`, `waves`, `polar_coordinates` | 2.9, 3.0, 3.0 |
| `wind`, `value_propagate` | 0.4, 0.7 |
| `blinds`, `curve_bend`, `page_curl` | 1.3, 1.9, 2.1 |

Each holds the picture as 32-bit floats twice, 0.6 GB for such a picture. Strong shrinking takes
longer, up to 64 places for each pixel.
