# Drawings and paintings from a photograph

`images.filters` turns a picture from [`images`](images.md) into one that looks drawn, copied,
painted in oil or with strokes that flow, laid of paper, seen through glass bricks, or printed on
canvas, cloth or ribbons. These are tools of GIMP's Artistic menu.
[Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`cartoon(image, radius=7.0, black=0.2)`](#ink) | Outlines in black ink |
| [`photocopy(image, radius=8.0, sharpness=0.8, black=0.2, white=0.2)`](#ink) | The toner of an old copier on white paper |
| [`oilify(image, radius=8.0, sharpness=8.0)`](#oil) | Oil paint, laid on with a round brush |
| [`cubism(image, size=10.0, opacity=0.8, background="black", seed=0)`](#squares-of-paper) | Squares of thin paper, piled up by chance |
| [`glass_tile(image, size=(25, 25))`](#glass-bricks) | A wall of glass bricks before the picture |
| [`van_gogh(image, guide=None, length=10.0, smoothness=4.0, across=False)`](#strokes-that-flow) | Strokes that flow along the edges |
| [`apply_canvas(image, azimuth=135.0, elevation=45.0, depth=2.0, size=4.0, seed=0)`](#canvas-and-cloth) | The threads of a painter's canvas |
| [`clothify(image, blur=(9.0, 9.0), azimuth=135.0, elevation=45.0, depth=3.0, seed=0)`](#canvas-and-cloth) | The fibres of coarse cloth |
| [`weave(image, width=30.0, spacing=10.0, shadow=0.75, depth=0.75, length=200.0, density=0.5, intensity=1.0, seed=0)`](#ribbons) | A print on woven ribbons |

## A drawing and a painting

```python
from images import Image
from images.filters import cartoon, oilify, photocopy


def main() -> Raises[None, ValueError]:
    house = Image.new("RGB", (120, 80), "#a0c0e0")
    house.rectangle((40, 30, 79, 79), "#b05030")
    house.putpixel((60, 50), (255, 255, 255))
    drawn = cartoon(house, 6.0, black=0.6)
    print("wall and its edge", drawn.getpixel((60, 55)), drawn.getpixel((40, 55)))
    copied = photocopy(house, 6.0)
    print("sky and edge", copied.getpixel((20, 55)), copied.getpixel((40, 55)))
    painted = oilify(house, 6.0)
    print("a white speck", painted.getpixel((60, 50)))
```

It prints:

```text
wall and its edge [176, 80, 48] [87, 36, 19]
sky and edge [255, 255, 255] [229, 229, 229]
a white speck [176, 81, 51]
```

All but `glass_tile` and `van_gogh`, which move colours about, keep what is clear as clear as it
was. `photocopy` gives grey in the mode of the picture.

## Ink

Both compare how light a place looks with the mean of what lies around it, a blur of `radius`
pixels. A place that is darker gets ink, so lines lie on the dark side of an edge, and an even
surface stays without. A larger `radius` gives thicker lines and fewer of them.

`black` says how much darker a place must be for full ink. With 0 that is about half as light as
what is around it, and the lines are thin and soft. With 1 there is either ink or none, without any
grey between, so slanted lines get steps. Values between look most like a pen.

`cartoon` lays the ink over the colours. `photocopy` leaves the colours out. There `white` keeps
toner off places that are only a little darker, up to a fifth at 1, and a `sharpness` below 1 blurs
the picture first, so that paper grain and noise vanish.

## Oil

`oilify` looks at eight round places next to each pixel, about half a `radius` away on all sides,
and takes the mean of their colours. The more even a place is, the more it counts. Near an edge
those that lie on one side of it are even and those across it are not, so detail smaller than the
brush melts together while large edges stay. `sharpness` is the power by which evenness counts: 0
gives a plain blur, and 30 patches with hard borders.

## Squares of paper

`cubism` cuts one square for each `size` by `size` pixels, half as wide again as that, and moves,
turns and piles them up by chance. Each has the colour of the picture under its middle. `opacity`
says how much a square hides of those below it, and where there is none `background` shows. The same
`seed` gives the same squares.

## Glass bricks

Each brick of `glass_tile` is a lens. It shows twice as much as it covers, half as large, around its
own middle, so that neighbours repeat each other. Past an edge the picture goes on as in a mirror.

## Strokes that flow

`van_gogh` gives each pixel the mean colour of a line through it, `length` pixels long both ways,
that follows the edges of the picture. Hair, waves and wood grain turn into strokes, and an edge
stays sharp. A blur of `smoothness` pixels carries the direction of an edge into the even places
beside it: larger gives calmer strokes. With `across` the lines go over the edges, which blurs what
is sharp and leaves the rest.

The edges can be those of another picture of the same size, the `guide`. A picture of noise with a
photograph as its guide gives a texture in which the photograph can be seen:

```python
from images import Image
from images.filters import stretch_contrast, van_gogh
from images.render import noise


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.open("cypress.png")
    drawn = van_gogh(noise(photo.size, 2.0), photo, 20.0)
    stretch_contrast(drawn).save("texture.png")
```

## Canvas and cloth

Both give the picture a relief, `depth` pixels high, on which light falls as in
[`bump_map`](image-mapping.md): from `azimuth` degrees against the clock, 135 being the upper left,
and `elevation` degrees above the picture.

`apply_canvas` weaves round threads, each `size` pixels wide, that go over and under each other. By
chance they get up to 0.3 thinner on their way. `clothify` draws chance dots out into fibres, by a
blur of `blur[0]` pixels for those that lie across and `blur[1]` for those that hang down, so
`(40.0, 5.0)` gives cloth with long threads across. The same `seed` gives the same cloth.

## Ribbons

`weave` prints the picture on ribbons `width` pixels wide and `spacing` apart, and shows black in
the holes between them. A ribbon gets darker, by `depth`, as it bends down to go under another, and
that one casts a `shadow` on it. Both go from 0 to 1.

Dark threads, `length` pixels long, run along the ribbons. `density` is the share of a ribbon that
has them, and `intensity` says how dark they can be. When they are shorter than the ribbons are
wide, the ribbons look speckled.

## Errors

| When | What |
| --- | --- |
| A `radius`, a `smoothness` or a `spacing` outside 0 to 1000000 | `ValueError` |
| `black`, `white`, `opacity`, the `sharpness` of `photocopy`, or one of the four shares of `weave` outside 0 to 1 | `ValueError` |
| A `sharpness` of `oilify` outside 0 to 100 | `ValueError` |
| A `size` of `cubism` or `apply_canvas` outside 2 to 1000000, or a side of `glass_tile`'s outside 1 to 1000000 | `ValueError` |
| A `width` or `length` of `weave` outside 1 to 1000000, or a `length` of `van_gogh` outside 0 to 10000 | `ValueError` |
| A `blur` of `clothify` outside 0 to 1000 | `ValueError` |
| An `azimuth` or a `depth` in pixels that is not finite, or an `elevation` not above 0 and at most 90 | `ValueError` |
| A `guide` of another size | `ValueError`: `images do not match` |
| A `background` that is not a colour, or a `seed` below 0 | `ValueError` |

## Where it differs from GIMP

The rules are published ones or our own, so the same settings give another picture of the same kind.
GIMP's Oilify picks the most frequent brightness under the brush; `oilify` keeps edges with means of
even places, and so has no number of intensities, but a `sharpness`. `opacity` is what GIMP calls
Tile saturation, as a share from 0 to 1. GIMP's Softglow is [`bloom`](image-lights.md) with
`limit=True`. The effects on one channel and the noise of its Van Gogh are not settings here: give
a channel or a picture of noise. `weave` gives the finished picture, not a layer to multiply. SLIC,
Waterpixels and GIMPressionist are planned.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels. Only the `length` of
`van_gogh` changes them much. `oilify` and it need up to 1.9 GB of memory, the others at most 0.9:

| Function | Seconds |
| --- | --- |
| `weave` | 0.4 |
| `apply_canvas` | 0.6 |
| `cartoon` | 0.6 |
| `clothify` | 0.7 |
| `photocopy` | 0.7 |
| `glass_tile` | 1.2 |
| `cubism` | 1.4 |
| `oilify` | 2.9 |
| `van_gogh` | 4.1 |
