# Pictures by depth, film strips and image maps

`images.filters` puts two pictures together by how far away their parts are, and several on a strip
of film. `images.web` writes the HTML that makes parts of a picture links. They stand for GIMP's
menus Combine and Web; Semi-Flatten of the second is
[`semi_flatten`](image-filters.md). All are a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep them as they are.

| Name | What it does |
| --- | --- |
| [`depth_merge(first, second, first_depth, second_depth, overlap=0.0, offset=0.0, scales=(1.0, 1.0))`](#two-pictures-by-depth) | At each pixel the nearer of two pictures |
| [`filmstrip(images, height=None, number=1, color="black", number_color="#ffb000", background="white")`](#a-strip-of-film) | Pictures side by side on film |
| [`image_map(source, size, areas, name="map", text="", link=None)`](#an-image-map), in `images.web` | The HTML of a picture whose parts are links |
| [`Area.rectangle`, `Area.circle`, `Area.polygon`](#an-image-map), in `images.web` | One such part |

## A ball behind a wall

```python
from images import Image
from images.filters import depth_merge, filmstrip
from images.web import Area, image_map


def main() -> Raises[None, ValueError]:
    size = (160, 100)
    # A wall that goes from near, black, on the left to far, white, on the right.
    slope = Array.zeros((100, 160), f32)
    for column in range(160):
        slope[:, column] = f32(f64(column) / 159.0)
    wall, wall_far = Image.new("RGB", size, "#806040"), Image.fromarray(slope)
    # A ball halfway back, before a sky as far as can be.
    ball, ball_far = Image.new("RGB", size, "skyblue"), Image.new("L", size, "white")
    ball.ellipse((50, 20, 109, 79), "crimson")
    ball_far.ellipse((50, 20, 109, 79), "#808080")
    made = depth_merge(ball, wall, ball_far, wall_far)
    print("left", made.getpixel((60, 50)), "right", made.getpixel((100, 50)))
    strip = filmstrip([ball, wall, made.copy()], 72)
    print("strip", strip.size)
    areas = [Area.circle((80, 50), 30, "ball.html", "The ball")]
    print(image_map("made.png", size, areas, "scene", "A ball in a wall"), end="")
```

It prints:

```text
left [128, 96, 64] right [220, 20, 60]
strip (363, 105)
<img src="made.png" width="160" height="100" alt="A ball in a wall" usemap="#scene">
<map name="scene">
  <area shape="circle" coords="80,50,30" href="ball.html" alt="The ball">
</map>
```

## Two pictures by depth

A depth map is a picture of the same size, black where something is near and white where it is far.
Programs that draw in three dimensions write one, and so does a camera with a depth sensor. The
sRGB numbers of the map count, from 0 to 1, and a coloured map counts by its brightness.

At each pixel the picture with the lower depth shows, and the first where both are equal. With an
`overlap` they mix where the depths differ by less than half of it, in light, not in sRGB numbers.
`scales` multiplies the two depths, and `offset`, added to the second, brings the first forward.

The mode is that of the first picture, with an alpha when either has one.

## A strip of film

The pictures keep their shapes and become `height` pixels high, or as high as the highest. Film,
holes, gaps and letters have the sizes of 35 mm film for that height, so a strip is 35/24 times as
high as its pictures. The numbers count from `number`; None leaves them out, and pictures less than
about 57 pixels high have none, as they could not be read. [`slide`](image-decor.md#a-piece-of-film)
frames a single picture.

## An image map

`image_map` gives text to put into a page. The areas are counted in pixels of `size`, from the upper
left corner:

- `Area.rectangle((left, top, right, bottom), link, text)`
- `Area.circle((x, y), radius, link, text)`
- `Area.polygon([(x, y), ...], link, text)`

Where two lie on each other the first counts. `link`, if given, is where a click outside them leads.
A browser counts the pixels of `size`, so a page must show the picture in that size.

The texts are made safe to stand in HTML. Where a link leads is not looked at, so do not take links
from strangers: one can begin with `javascript:`.

## Errors

| When | What |
| --- | --- |
| The four pictures of `depth_merge` have not one size | `ValueError`: `images do not match` |
| `overlap` outside 0 to 1000000, or an `offset` or a scale that is not finite | `ValueError` |
| `filmstrip` without a picture, or with one without pixels | `ValueError` |
| A `height` outside 1 to 10000, a `number` below 0, or a colour that is not one | `ValueError` |
| A rectangle without a width or height, a `radius` not above 0, or fewer than 3 corners | `ValueError` |
| An area with a number below 0 | `ValueError` |
| The `name` of a map that is not one word, or a `size` below 0 | `ValueError` |

## Where it differs from GIMP

GIMP's manual says what the settings of Depth Merge are for, but not how their numbers count, so
the same numbers can give another border. `filmstrip` takes its sizes from the standard for film in
place of six settings, and its letters from plots. GIMP draws image maps with the mouse; here the
program names the areas.

## Cost

For pictures of 24 million 8-bit RGB pixels on 4 cores: `depth_merge` takes 0.4 seconds and needs
about 1.3 GB of memory, and `filmstrip` of four such pictures takes 0.2, in full size or 400 pixels
high.
