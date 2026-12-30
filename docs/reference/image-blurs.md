# Image blurs

`images.filters` blurs a picture from [`images`](images.md) in fourteen ways, those of GIMP's
Filters > Blur menu and a few that work on areas alike. [Image filters and layers](image-filters.md)
explains what holds for all filters: a picture goes in, and a new one of the same mode comes out. It
is a **preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`gaussian_blur(image, radius=2.0, exact=False)`](#soft) | Puts it softly out of focus |
| [`box_blur(image, radius=2)`](#soft) | The plain mean of a square |
| [`tileable_blur(image, radius=2.0)`](#soft) | For a picture laid beside itself |
| [`median_blur(image, radius=3)`](#that-keep-edges) | Removes specks and keeps edges |
| [`selective_blur(image, radius=5.0, threshold=0.2)`](#that-keep-edges) | Smooths what is nearly alike |
| [`mean_curvature_blur(image, steps=20)`](#that-keep-edges) | Smooths outlines and keeps them sharp |
| [`lens_blur(image, radius=4.0, boost=0.0, low=0.0, high=1.0)`](#as-a-camera-does) | Discs, as from a lens out of focus |
| [`variable_blur(image, mask, radius=10.0)`](#as-a-camera-does) | As strong as a mask says |
| [`focus_blur(image, radius=10.0, size=100.0, center=(0.5, 0.5), shape=Shape.CIRCLE, ...)`](#as-a-camera-does) | Sharp in one place and blurred around it |
| [`motion_blur(image, length=10.0, angle=0.0)`](#as-a-camera-does) | The camera moved |
| [`zoom_blur(image, factor=0.1, center=(0.5, 0.5))`](#as-a-camera-does) | It zoomed |
| [`circular_blur(image, angle=5.0, center=(0.5, 0.5))`](#as-a-camera-does) | It turned |
| [`pixelize(image, size=(16, 16), offset=(0, 0), ratio=(1.0, 1.0), block=Block.SQUARE, background="white")`](#other-uses-of-an-area) | Tiles of one colour |
| [`convolve(image, weights, divisor=None, offset=None, border=Border.CLAMP)`](#other-uses-of-an-area) | A sum with weights of your own |

`radius` is in pixels. For `gaussian_blur` and the filters built on it, `tileable_blur`,
`variable_blur` and `focus_blur`, it is the standard deviation, as in Pillow's `GaussianBlur`, and
the blur reaches about three times as far. For the others it is how far the filter looks. The edge
pixels repeat outwards unless a section says otherwise.

**The blurs work on light**, but for the three that keep edges. This shows at bright points: a lamp
spreads into a glow as in a camera. Pillow blurs the numbers, and its glow is darker. Where a
picture has an alpha, a pixel counts by it, so that a clear one adds no colour of its own.

## Soft

- `gaussian_blur` takes about the same time at any radius. From a radius of 1 it uses a fast filter
  in place of the Gaussian, as GIMP does. In a test photograph the two differed by 0.04 of 255 steps
  on average at a radius of 1, 0.16 at 5 and 0.4 at 50, and by 1.5, 5 and 11 at most, at sharp
  edges.
- With `exact=True` it uses the Gaussian itself, cut at 5 deviations, where what is left out is less
  than one step of a 16-bit picture. Measurements should use it. The time grows with the radius.
- `box_blur` takes the plain mean of a square, whose shape shows around bright points.
- `tileable_blur` is for a texture: what is blurred over one edge comes in at the other.

## That keep edges

- `median_blur` replaces each sample by the middle one, in order, of its circle. Its time grows with
  the radius, which goes up to 1000.
- `selective_blur` mixes a pixel only with those whose numbers differ from its own by `threshold` at
  most. A `threshold` of 1 mixes all.
- `mean_curvature_blur` moves each line of equal brightness inwards where it bends, in small steps.
  Jagged outlines become smooth.

## As a camera does

This program blurs a scene behind its subject. The mask, black where the picture should stay sharp,
is a selection turned into a picture:

```python
from images import Image
from images.filters import variable_blur
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    pixels: Array[u8, 2] = Array.zeros((80, 120), u8)
    pixels[:, ::2] = u8(255)
    scene = Image.fromarray(pixels).convert("RGB")
    subject = Selection.ellipse(scene.size, (30, 10, 90, 70)).feather(4.0)
    result = variable_blur(scene, (~subject).to_image(), radius=5.0).to_array(u8)
    print("subject   ", result[40, 58:62, 0])
    print("edge      ", result[40, 36:40, 0])
    print("background", result[40, 12:16, 0])
```

It prints:

```text
subject    [255   0 255   0]
edge       [246  47 254   8]
background [188 188 188 188]
```

The stripes behind have run together into 188, which is half the light of white.

- `lens_blur` spreads each point into an even disc. `boost` lets lights stand out as bright discs:
  light above `high` then counts up to 1024 times, and light below `low` once.
- `variable_blur` takes a second picture of the same size as a mask. Where that is white the blur is
  a Gaussian of `radius` pixels, and where it is black there is none. The mask's numbers count as
  they are, without turning them into light, so a grey of 0.5 gives half the radius.
- `focus_blur` makes such a mask from a shape. Within the share `sharpness` of `size` nothing is
  blurred; at `size` pixels from the centre the blur is full; and `midpoint` says where in between
  it has half its strength. `Shape` is `CIRCLE`, `SQUARE`, `DIAMOND`, or a band, `HORIZONTAL` or
  `VERTICAL`. `aspect` and `rotation` stretch and turn it.
- `motion_blur` draws each pixel out along a line, `zoom_blur` along the line to a centre, and
  `circular_blur` along an arc round it. Centres are shares of the width and the height, so
  `(0.5, 0.5)` is the middle at any size.

`variable_blur` and `focus_blur` mix the two nearest of several blurs. The result has the width
asked for but not quite a Gaussian's shape: on a photograph with hard edges in it, it was at most
0.7 of 255 steps away on average, and 6 at a single number, or 15 for blurs of less than a pixel.

## Other uses of an area

- `pixelize` gives each tile its mean colour. With a `ratio` below 1 only a `block` in each tile
  gets it, a `SQUARE`, a `DIAMOND` or a `ROUND` one, and the rest is `background`.
- `convolve` puts your own weights over the picture. Without a `divisor` and an `offset` it chooses
  them so that the brightness stays. `Border` says what is past the edges: nothing (`NONE`), the
  nearest pixel (`CLAMP`), the other side (`LOOP`), `BLACK` or `WHITE`. For arrays of measurements
  use [`ndimage`](ndimage.md), which does not go through light.

## Errors

| What went wrong | Error |
| --- | --- |
| A radius, a length or a size below 0 or above 1,000,000 pixels, a share outside 0 to 1, or a setting that is infinite or not a number | `ValueError`, which names the setting |
| A mask of another size | `ValueError`: `images do not match` |
| Weights with an even number of rows or columns, or a divisor of 0 | `ValueError` |

## What differs from GIMP

The Gaussian, median, box, selective, curvature and lens blurs, `motion_blur`, `pixelize` and
`convolve` are compared with what GIMP 3.2.2 makes of small pictures, and agree within 0.00001 on a
scale of 1.

- `zoom_blur` and `circular_blur` take the mean along the whole line or arc, by the summed tables of
  Crow (1984), and not GIMP's samples, so their results differ from GIMP's. On a photograph they
  were within 0.02 of 255 steps, on average, of the mean of thousands of samples, and within 2.1 at
  the worst number, at the picture's edge.
- `variable_blur`, `focus_blur` and `tileable_blur` follow GIMP's manual and published papers, not
  GIMP, and give other results. They are checked against SciPy.
- GIMP lets a blur run over the edges of a layer and makes the layer larger. Here the size stays.
- GIMP's matrix is always 5 by 5. Here it has any odd size.
- `median_blur` always takes the middle of a circle, where GIMP offers other shapes and places in
  the order.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source or the measurement behind each.

## Cost

Seconds on 4 cores for a drawn picture of 24 million 8-bit RGB pixels, at the usual settings:

| Function | Seconds |
| --- | --- |
| `gaussian_blur`, `convolve` with 3 by 3 weights | 0.4, 0.2 |
| `median_blur`, `pixelize`, `tileable_blur` | 0.2, 0.1, 0.3 |
| `box_blur` | 0.15 |
| `focus_blur`, `variable_blur` | 1.1, 1.2 |
| `selective_blur` | 0.9 |
| `motion_blur`, `lens_blur` | 0.3, 0.4 |
| `zoom_blur`, `circular_blur` | 1.3, 1.4 |
| `mean_curvature_blur` | 1.4 |

`gaussian_blur` needs 0.6 GB of memory at any radius. `zoom_blur` and `circular_blur` need about 2.2
GB, and `mean_curvature_blur` 1.4 GB, or 0.5 GB for a grey picture, which takes 0.4 seconds.
`zoom_blur` and `circular_blur` take the same time however far they reach, and `box_blur` up to a
sixth more. `mean_curvature_blur` takes about as long for 5 steps as for 1, and from there on the
time grows with the steps.

`motion_blur` and `lens_blur` are that fast for 8-bit pictures without clear pixels, up to a length
of 400 pixels, no longer than the shorter side of the picture, and up to a radius of 60. `lens_blur`
also needs a `boost` of 0. With 16 bits they then take 0.5 seconds and with floats 1. Otherwise they
work on a copy of the picture in 64-bit floats, which takes 10 or more times as long as with 8 bits
and about 3 GB. The samples are the same either way.

Seconds of a Gaussian blur on one core, for standard deviations of 1, 5 and 50 pixels:

| | 1 | 5 | 50 |
| --- | --- | --- | --- |
| `gaussian_blur` | 0.90 | 0.90 | 0.92 |
| `gaussian_blur`, `exact=True` | 1.2 | 1.9 | 12 |
| Pillow 13's `GaussianBlur`, which blurs the numbers by repeated box blurs | 0.59 | 0.58 | 0.58 |
| SciPy 1.18's `gaussian_filter`, on the numbers | 0.5 | 1.5 | 13 |

On one core Pillow's blur takes two thirds of the time. The filter itself is a seventh of
`gaussian_blur`'s; turning samples into light and back is a third, which Pillow leaves out, and most
of the rest is moving the light, held in 32-bit floats, to and from memory. `gaussian_blur` shares
its work among all cores, and on 4 it takes 0.4 seconds, or 0.7 for a picture of floats.

`median_blur` takes 0.2 seconds at its usual radius of 3 on 4 cores, and 0.6 on one, where SciPy's
`median_filter` takes 26 with the same circle and Pillow's `MedianFilter(7)`, a square, 22. A 16-bit
picture takes about four times as long. That goes for radii up to 8, or 6 in 16 bits, and pictures
without clear pixels. For the others the values around each pixel are counted: at radius 3 on one
core that takes 3 seconds or more. A picture of floats takes 0.9 seconds on 4 cores at radius 3 and
2.4 at 8.
