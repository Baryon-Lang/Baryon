# Drawings and paintings from a photograph

`images.filters` turns a picture from [`images`](images.md) into one that looks drawn, copied,
painted in oil, laid of paper or seen through glass bricks. These are tools of GIMP's Artistic menu.
[Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`cartoon(image, radius=7.0, black=0.2)`](#ink) | Outlines in black ink |
| [`photocopy(image, radius=8.0, sharpness=0.8, black=0.2, white=0.2)`](#ink) | The toner of an old copier on white paper |
| [`oilify(image, radius=8.0, sharpness=8.0)`](#oil) | Oil paint, laid on with a round brush |
| [`cubism(image, size=10.0, opacity=0.8, background="black", seed=0)`](#squares-of-paper) | Squares of thin paper, piled up by chance |
| [`glass_tile(image, size=(25, 25))`](#glass-bricks) | A wall of glass bricks before the picture |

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

`cartoon`, `oilify` and `cubism` keep what is clear as clear as it was. `photocopy` gives grey in
the mode of the picture.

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

## Errors

| When | What |
| --- | --- |
| A `radius` outside 0 to 1000000 | `ValueError` |
| `black`, `white`, `opacity` or the `sharpness` of `photocopy` outside 0 to 1 | `ValueError` |
| A `sharpness` of `oilify` outside 0 to 100 | `ValueError` |
| A `size` of `cubism` outside 2 to 1000000, or a side of `glass_tile`'s outside 1 to 1000000 | `ValueError` |
| A `background` that is not a colour, or a `seed` below 0 | `ValueError` |

## Where it differs from GIMP

The rules are published ones or our own, so the same settings give another picture of the same kind.
GIMP's Oilify picks the most frequent brightness under the brush; `oilify` keeps edges with means of
even places, and so has no number of intensities, but a `sharpness`. `opacity` is what GIMP calls
Tile saturation, as a share from 0 to 1. GIMP's Softglow is [`bloom`](image-lights.md) with
`limit=True`. The other tools of the menu are planned.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels. No setting changes them much.
`oilify` needs 1.8 GB of memory, the others at most 0.9:

| Function | Seconds |
| --- | --- |
| `cartoon` | 0.6 |
| `photocopy` | 0.7 |
| `glass_tile` | 1.2 |
| `cubism` | 1.4 |
| `oilify` | 2.9 |
