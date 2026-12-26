# Relief, prints and tiles

`images.filters` makes a picture from [`images`](images.md) look hammered in metal, engraved,
printed in dots, shown on an old television or laid out of tiles. These are the tools of GIMP's
Distorts menu that draw the picture anew; [Bending pictures](image-distorts.md) has those that move
its pixels. [Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`emboss(image, azimuth=30.0, elevation=45.0, depth=20.0, keep_colors=False)`](#relief) | A relief in grey metal, or light on the picture as on one |
| [`engrave(image, height=10)`](#engraving) | Black lines that are thicker where it is dark |
| [`newsprint(image, ink=Ink.BLACK, dot=Halftone.ROUND, period=12.0, angles=(45.0, 15.0, 75.0, 0.0), black=1.0)`](#print) | Dots of one ink, of light or of four inks |
| [`video_degradation(image, screen=Screen.BRICKS, additive=True)`](#an-old-television) | Pixels that glow in red, green or blue alone |
| [`mosaic(image, tiling=Tiling.HEXAGONS, size=15.0, height=4.0, neatness=0.65, variation=0.2, spacing=1.0, joint="black", light=135.0, averaged=True, seed=0)`](#tiles) | Tiles with lit edges and joints between them |

## A photograph for the press

```python
from images import Image
from images.filters import Halftone, Ink, Tiling, engrave, gaussian_blur, mosaic, newsprint


def main() -> Raises[None, ValueError]:
    sky = Image.new("RGB", (240, 240), "#5080c0")
    for name, picture in [
        ("lines", engrave(sky, 8)),
        ("one ink", newsprint(sky, period=8.0)),
        ("four inks", newsprint(sky, Ink.CMYK, Halftone.EUCLIDEAN, 8.0)),
        ("tiles", mosaic(sky, Tiling.SQUARES, 20.0, spacing=2.0, neatness=1.0, variation=0.0)),
    ]:
        # Near by, and from far away, where the eye sees only the mean.
        print(name, picture.getpixel((130, 125)), gaussian_blur(picture, 40.0).getpixel((120, 120)))
```

It prints:

```text
lines [0, 0, 0] [126, 126, 126]
one ink [0, 0, 0] [125, 125, 125]
four inks [0, 0, 0] [80, 128, 192]
tiles [80, 128, 192] [64, 104, 158]
```

One ink has no colour, but from afar the light is the same. The joints and the shaded edges take
some from the tiles.

## Relief

`emboss` takes the picture for a landscape, white `depth` pixels above black, and shines a light on
it from `azimuth` degrees against the clock, 0 being the right and 90 the top, `elevation` degrees
above the ground. A place is as light as it faces the light, by Lambert's cosine law, so a flat one
is grey, 0.71 with the light at 45 degrees. With a `depth` below 0 dark parts stand out. Most people
see a relief as raised when the light comes from the upper left, `azimuth=135.0`.

`keep_colors=True` is GIMP's Bumpmap: the picture keeps its colours, and flat places their light.
Grain gives a rough surface; `gaussian_blur` before it takes that away. To hand a relief to a game
or a renderer, use [`normal_map`](image-detail.md).

## Engraving

`engrave` draws one black line in each band of `height` rows, as thick as the band is dark there. A
line thinner than a pixel is grey. It takes details smaller than `height` away.

## Print

A press has no grey, only ink or none, so it prints a grey as dots of the right size. `dot` is
`ROUND`, `EUCLIDEAN`, `DIAMOND`, `LINE` or `CROSS`. Round dots that grow touch each other all at
once at 79 percent; Euclidean ones turn into squares at half and into round holes past that, as
newspapers use them. `period` is from one dot to the next.

`ink` is `BLACK` on white paper, `WHITE` on black, `RGB` for dots of light on black, or `CMYK` for
cyan, magenta, yellow and black. Each ink has its own of the `angles`, the first being that of the
only ink or of black, so that the dots make small rosettes and no broad stripes. `black` is how much
of the dark is black ink and how much the three others on each other.

From afar the picture has the light it had, within a hundredth, in each colour that can be printed.
A grey picture becomes a colour one with `RGB` and `CMYK`. For the few colours of a small screen or
of a GIF file, use [`dither`](image-range.md).

## An old television

`video_degradation` lets each pixel keep only its red, its green or its blue: in `COLUMNS`, in
`DIAGONALS`, or in `BRICKS`, bars of three rows with a dark one between, as behind the slots of a
picture tube. A third of the light is left, a quarter with `BRICKS`. With `additive` the glow is
added to the picture instead.

## Tiles

`mosaic` lays `SQUARES`, `HEXAGONS`, `OCTAGONS` with small squares between them, or `TRIANGLES`. In
each fits a circle `size` pixels wide. A tile has the mean colour of what lies under it, or with
`averaged=False` the picture itself, as painted tiles have.

- `height` is the width of the border that slopes down at 45 degrees. It shines where it faces the
  `light`, given as the azimuth of `emboss`, and lies in the shade on the other side. 0 is flat.
- `neatness` is 1 for tiles that are all alike and 0 for broken ones.
- `variation` makes some lighter and some darker, as fired tiles are.
- `spacing` is the width of the joints and `joint` their colour.
- The same `seed` lays the same tiles again.

## Errors

| When | What |
| --- | --- |
| An `azimuth`, `depth`, angle or `light` that is not finite | `ValueError` |
| An `elevation` that is not above 0 and at most 90 | `ValueError` |
| `height` of `engrave` outside 2 to 1,000,000 | `ValueError` |
| A `period` below 1 or infinite, or a `size` outside 2 to 1,000,000 | `ValueError` |
| `height` or `spacing` of `mosaic` outside 0 to 1,000,000 | `ValueError` |
| `black`, `neatness` or `variation` outside 0 to 1 | `ValueError` |
| A `joint` that is no colour, or a `seed` below 0 | `ValueError` |

## Where it differs from GIMP

The rules are published or our own, stand with each function, and give another picture for the same
settings. `emboss` takes an elevation up to 90, since the azimuth covers the other side. `newsprint`
is always smooth at the edges and has one kind of dot and one period for all inks. Engrave's Limit
Line Width, Newsprint's Turbulence, Blocksize and Angle Boost, Video Degradation's Rotated, and
Mosaic's Rough Tile Surface, Allow Tile Splitting and coloured light are not here. To turn the
screen of `video_degradation`, turn the picture before and after with `transpose`.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels, at the usual settings:

| Function | Seconds |
| --- | --- |
| `video_degradation`, `engrave` | 0.1, 0.2 |
| `emboss` | 0.6 |
| `newsprint` with one ink, with three or four | 1.6, 3.0 |
| `mosaic`, with triangles | 1.9, 3.4 |

Each holds the picture as 32-bit floats, 0.3 GB for such a picture, and `mosaic` a second time
together with the tile of each pixel, 1 GB.
