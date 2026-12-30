# Frames, wear and stencils

`images.filters` puts a frame around a picture from [`images`](images.md), wraps it in fog, makes it
look used, or cuts a stencil into it. These are tools of GIMP's Decor menu.
[Image filters and layers](image-filters.md) explains what holds for all filters. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`add_border(image, size=(12, 12), color="#261fcf", contrast=0.1)`](#frames) | A frame with a light and a dark side |
| [`fuzzy_border(image, color="white", size=16.0, granularity=4, blur=1.0, shadow=0.0, seed=0)`](#frames) | A ragged edge, as of torn paper |
| [`round_corners(image, radius=15.0)`](#frames) | Round corners, clear outside |
| [`slide(image, text="", number="32", color="#ffb000", background="white")`](#a-piece-of-film) | A piece of film for a camera |
| [`fog(image, color="#f0b446", scale=None, roughness=0.5, opacity=1.0, seed=0)`](#fog-stains-and-age) | Drifting fog or smoke |
| [`stains(image, count=3, size=0.4, color="#8a5a2c", opacity=0.7, seed=0)`](#fog-stains-and-age) | Rings, as from cups of coffee |
| [`old_photo(image, border=20.0, blur=1.5, brown=1.0, mottle=0.3, seed=0)`](#fog-stains-and-age) | An old print |
| [`carve(image, stencil, depth=6.0, shadow=0.6, inverted=False)`](#stencils) | A stencil cut into the picture |
| [`chrome(stencil, surroundings=None, width=12.0, color="white", inverted=False)`](#stencils) | A stencil made of polished chrome |

## A badge and a card

```python
from images import Image
from images.filters import add_border, carve, chrome, drop_shadow, round_corners
from images.layers import with_layer


def main() -> Raises[None, ValueError]:
    letter = Image.new("L", (120, 80), "black")
    letter.rectangle((50, 20, 69, 59), "white")
    plate = Image.new("RGB", (120, 80), "#907050")
    carved = carve(plate, letter)
    print("wall in the dark", carved.getpixel((51, 40)))
    print("wall in the light", carved.getpixel((69, 40)))
    badge = with_layer(plate, drop_shadow(chrome(letter), (4, 4), 4.0, expand=False))
    print("sky in the chrome", badge.getpixel((60, 24)))
    card = drop_shadow(round_corners(plate, 12.0), (6, 6), 5.0)
    page = with_layer(Image.new("RGB", card.size, "white"), card)
    print("page", page.size, page.getpixel((0, 0)))
    print("framed", add_border(plate, (20, 20), "#806030").size)
```

It prints:

```text
wall in the dark [55, 41, 27]
wall in the light [152, 118, 85]
sky in the chrome [127, 171, 225]
page (152, 112) [255, 255, 255]
framed (160, 120)
```

## Frames

`add_border` makes the picture larger by `size[0]` pixels on the left and right and `size[1]` above
and below. The upper side is lighter than `color` by `contrast`, a share of the way from black to
white, and the left one by half as much; the lower and the right one are as much darker.

`fuzzy_border` lays squares of `granularity` pixels in `color` over the edge of the picture. At the
border there is hardly a gap; halfway to `size` pixels inside every other square is there, and past
that none. `blur` softens them, by so many pixels, and `shadow`, 0 to 1, puts a dark rim inside.

`round_corners` makes what lies outside a quarter of a circle of `radius` pixels clear, so the
result has an alpha. A shadow comes from [`drop_shadow`](image-shadows.md) and a page from
[`with_layer`](image-filters.md#laying-one-picture-on-another), as above.

The same `seed` gives the same edge, here and below.

## A piece of film

`slide` crops the picture to three by two and lays it on film of 35 mm, with holes, the `text`, the
`number` and the number with an A, in the sizes that film has. The holes have the colour
`background`. A picture that is higher than wide has them on its left and right. The letters are
those of plots. A picture less than about 85 pixels wide gets none, as they could not be read.

## Fog, stains and age

`fog` hides the picture behind clouds of one `color`, about `scale` pixels wide, or a quarter of the
longer side. A `roughness` near 0 gives soft clouds and near 1 torn ones.

`stains` leaves rings. While a drop dries its liquid flows to the rim, which gets dark, and the
middle stays pale. A stain is as wide as `size` times the shorter side of the picture, or down to a
third of that, and darkens what is under it as coloured glass does.

`old_photo` puts together a `blur`, less contrast, the tone of `sepia` by the share `brown`, dark
blotches by `mottle`, and a ragged white edge that reaches `border` pixels in. Each at 0 is left
out, but for the contrast.

## Stencils

A stencil is a picture whose white is the shape; with `inverted` its black is.

`carve` cuts it `depth` pixels deep into a picture of the same size. The light comes from the upper
left, so the walls there are dark and those opposite light, and the edge throws a `shadow` on the
ground.

`chrome` makes the shape of polished metal, clear outside, whose edge is round for `width` pixels.
It mirrors `surroundings`, a picture of any size, as a ball would, or without one a bright sky over
dark land. `color` tints it: `"#ffd070"` gives gold.

## Errors

| When | What |
| --- | --- |
| A side of `size` of `add_border` outside 0 to 10000 | `ValueError` |
| `contrast`, `shadow`, `roughness`, `opacity`, `brown` or `mottle` outside 0 to 1 | `ValueError` |
| A `size` of `fuzzy_border`, a `blur`, a `border` or a `radius` outside 0 to 1000000 | `ValueError` |
| `granularity` outside 1 to 1000000, or a `scale` outside 2 to 1000000 | `ValueError` |
| `count` outside 0 to 1000, or a `size` of `stains` not above 0 and at most 100 | `ValueError` |
| A `depth` outside 0 to 1000, or a `width` outside 1 to 1000000 | `ValueError` |
| A `stencil` of another size than the picture | `ValueError`: `images do not match` |
| `surroundings` without pixels, a colour that is not one, or a `seed` below 0 | `ValueError` |
| Text that the letters of plots do not have | `ValueError` |

## Where it differs from GIMP

`add_border` follows the rule of GIMP's manual; the others are our own, so the same settings give
another picture of the same kind. Each gives a finished picture, not layers. Add Bevel is
[`bevel`](image-shadows.md). Stains have one `color`, not a gradient. `chrome` gives the metal
alone, without GIMP's background and shadow, in 8 bits also from a stencil in floats.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels. They need up to 1.4 GB of
memory:

| Function | Seconds |
| --- | --- |
| `slide` | 0.1 |
| `add_border`, `round_corners`, `stains` | 0.2 |
| `chrome` | 0.6 |
| `fuzzy_border`, `carve` | 0.8 |
| `old_photo` | 1.8 |
| `fog` | 2.3 |
