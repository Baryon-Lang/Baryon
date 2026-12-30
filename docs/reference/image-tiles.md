# Pictures laid in pieces

`images.filters` lays copies of a picture from [`images`](images.md) beside each other, makes a
picture whose copies show no edge, cuts one into pieces of paper, and lays a picture into itself
again and again. These are tools of GIMP's Map menu, as are those of
[Pictures seen through another](image-mapping.md). [Image filters and layers](image-filters.md)
explains what holds for all filters. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`tile(image, size)`](#copies-beside-each-other) | Fills a picture of another size with copies |
| [`small_tiles(image, count=2, mirror=(False, False), alternate=False)`](#copies-beside-each-other) | The picture made of small copies of itself |
| [`tile_seamless(image)`](#no-edge-between-the-copies) | Changes a picture so that its copies show no edge between them |
| [`paper_tile(image, across=10, down=10, move=0.25, wrap=False, back="white", seed=0)`](#pieces-of-paper) | Cuts it into pieces that lie a little out of place |
| [`recursive_transform(image, scale=0.5, angle=0.0, move=(0.0, 0.0), times=10, fade=1.0, center=(0.5, 0.5), below=False)`](#a-picture-in-itself) | The picture in the picture in the picture |

## A wall without edges

```python
from images import Image
from images.filters import recursive_transform, tile, tile_seamless


def main() -> Raises[None, ValueError]:
    # Plaster that is darker on the right, so that copies of it show where they meet.
    plaster = Image.new("RGB", (64, 64), "black")
    for x in range(64):
        plaster.line([(x, 0), (x, 63)], (230 - x, 230 - x, 230 - x))
    for name, piece in [("as it is", plaster.copy()), ("seamless", tile_seamless(plaster))]:
        wall = tile(piece, (320, 200))
        left, right = wall.getpixel((63, 100))[0], wall.getpixel((64, 100))[0]
        print(name, wall.size, "at the seam", left, right)

    # A mirror in a dark frame, which faces a mirror.
    room = Image.new("RGB", (240, 160), "navy")
    room.rectangle((12, 12, 227, 147), "white")
    endless = recursive_transform(room, 0.5)
    dark = [x for x in range(120) if endless.getpixel((x, 80))[0] < 128]
    print("frames begin at", [x for x in dark if x - 1 not in dark])
```

It prints:

```text
as it is (320, 200) at the seam 167 230
seamless (320, 200) at the seam 199 198
frames begin at [0, 60, 90, 105]
```

The two pixels at the seam of the changed plaster are next to each other in its middle. In the
mirror each frame is half as large as the one around it.

## Copies beside each other

`tile` puts the first copy in the upper left corner and cuts off the last ones where they do not
fit. `size` is the width and the height of the new picture, larger or smaller than the old one.

`small_tiles` keeps the size and shrinks the picture to `count` by `count` copies. `mirror` turns
the copies round from left to right, from top to bottom, or both. With `alternate` it turns only
every other one, so that each copy meets its mirror image and no edge shows.

## No edge between the copies

`tile_seamless` keeps the middle of the picture. Towards the edges it goes over into the same
picture moved by half its width and half its height, so that what was in the middle meets at the
edges. That suits grass, clouds and stone. In a picture of one thing, that thing shows faintly at
the corners. There `small_tiles(image, 2, (True, True), True)` is the better way.

## Pieces of paper

`paper_tile` cuts the picture into `across` by `down` pieces and lays each back up to the share
`move` of its own width and height from its place. The later pieces lie on the earlier ones. The
gaps show the colour `back`, clear with `"#00000000"` in a picture that has an alpha, or with `None`
the picture itself. With `wrap` a piece that leaves the picture on one side comes in on the other,
so that copies of the result fit together. The same `seed` lays the pieces in the same way.

## A picture in itself

`recursive_transform` makes a copy `scale` times as large, turned by `angle` degrees with the clock
round `center`, moved by `move`, and lays it on the picture. The next copy is this one changed in
the same way, and so on, `times` in all or until a copy is smaller than half a pixel. `center` and
`move` are shares of the width and of the height. Each copy is as solid as the one before times
`fade`.

With `below=True` each copy lies under the one before, which shows where the picture is clear: a
branch cut out of its photograph grows to a tree, and a leaf to a wreath.

## Errors

| When | What |
| --- | --- |
| A `size` below 0, or an empty picture to fill a larger one with | `ValueError` |
| A `count`, `across` or `down` outside 1 to 1000000, or `times` outside 0 to 1000 | `ValueError` |
| A `move` of `paper_tile` or a `fade` outside 0 to 1 | `ValueError` |
| A `back` that is not a colour, or a `seed` below 0 | `ValueError` |
| A `scale` that is not above 0 and finite, or an `angle` or a `move` that is not finite | `ValueError` |
| A `center` more than 1e9 pictures away | `ValueError` |

## Where it differs from GIMP

`tile` gives what GIMP's does. `small_tiles` has no opacity and cannot turn round one tile alone.
`tile_seamless` weighs the two pictures by our own rule, so the picture differs. `paper_tile` has no
background of inverted colours, and chance lays its pieces otherwise. `recursive_transform` makes
one change, where GIMP takes a list of several, and fades to clear, not to a colour. Map Object, a
picture on a sphere, a box or a cylinder, is on [another page](image-lamps.md).

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels:

| Function | Seconds |
| --- | --- |
| `tile` to that size from copies of 600 by 400 | 0.03 |
| `paper_tile` with 10 by 10 pieces, 600 by 400 pieces | 0.05, 0.4 |
| `tile_seamless` | 0.5 |
| `small_tiles` with 4 by 4 copies | 0.8 |
| `recursive_transform` with 10 copies, each half or 0.9 times as large as the one before | 2.6, 7.1 |
