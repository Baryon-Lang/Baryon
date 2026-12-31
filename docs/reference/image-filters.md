# Image filters and layers

`images.filters` changes how a picture from [`images`](images.md) looks, with the adjustments of
GIMP's Colors menu and the effects of its Filters menu. `images.layers` lays one picture on another
through a blend mode. Both are a **preview**: [1.0.0 does not promise](README.md#what-100-promises)
to keep them as they are, and a later release may change their names and forms. What is still to
come is in [roadmap](../../ROADMAP.md) 4.8.

| Name | What it does |
| --- | --- |
| [Colour adjustments](image-colors.md) | 33 functions, from `levels` and `curves` to `decompose`, which have a page of their own |
| [Blurs and area filters](image-blurs.md) | 14 functions, from `gaussian_blur` to `focus_blur` and `pixelize`, on a page of their own |
| [Detail, edges and noise](image-detail.md) | 25 functions, from `unsharp_mask` and `noise_reduction` to `edge` and `distance_map`, on a page of their own |
| [Bending](image-distorts.md) | 14 functions, from `ripple` and `lens_distortion` to `page_curl`, on a page of their own |
| [Relief, prints and tiles](image-prints.md) | 5 functions, `emboss`, `engrave`, `newsprint`, `video_degradation` and `mosaic`, on a page of their own |
| [Pictures seen through another](image-mapping.md) | 6 functions, from `bump_map` and `displace` to `little_planet` and `fractal_trace`, on a page of their own |
| [Pictures laid in pieces](image-tiles.md) | 5 functions, from `tile` and `tile_seamless` to `paper_tile` and `recursive_transform`, on a page of their own |
| [Light in a photograph](image-lights.md) | 6 functions, `bloom`, `vignette`, `supernova`, `sparkle`, `lens_flare` and `gradient_flare`, on a page of their own |
| [Lamps, and pictures on solid bodies](image-lamps.md) | 5 functions, `lighting`, `on_plane`, `on_sphere`, `on_box` and `on_cylinder`, and the structs `Lamp` and `Material`, on a page of their own |
| [Shadows, glows and edges of a shape](image-shadows.md) | 6 functions, `drop_shadow`, `long_shadow`, `perspective_shadow`, `inner_glow`, `bevel` and `lift`, on a page of their own |
| [Pictures by depth, film strips and image maps](image-combine.md) | `depth_merge` and `filmstrip`, on a page of their own |
| [Frames, wear and stencils](image-decor.md) | 9 functions, from `add_border` and `round_corners` to `stains` and `chrome`, on a page of their own |
| [Drawings and paintings](image-paintings.md) | 12 functions, from `cartoon` and `oilify` to `brush_strokes` and `weave`, on a page of their own |
| [Tone mapping and dithering](image-range.md) | 5 functions, `tone_map`, `stress`, `retinex`, `color_to_grey` and `dither`, on a page of their own |
| [`crop_to_content(image, inside=False, tolerance=0.0)`](#empty-edges) | The picture without its empty edges |
| [`with_layer(image, layer, mode=Blend.NORMAL, opacity=1.0, selection=None)`](#laying-one-picture-on-another) | The picture with another on top |

Each is a function that takes the picture first and gives a new one of the same mode. The old one
stays as it is.

## A first edit

This program draws a street at night in place of a photograph. It opens the picture, brightens it,
blurs a copy, lays the copy on top so that the lamps glow, and saves the result:

```python
from images import Image
from images.filters import gaussian_blur, levels
from images.layers import Blend, with_layer


def night() -> Raises[None, OSError | ValueError]:
    """Draws a dim street at night and saves it, in place of a photograph."""
    dark: Array[u8, 2] = Array.zeros((400, 600), u8)
    scene = Image.fromarray(dark).convert("RGB")
    scene.rectangle((0, 0, 599, 399), fill="#0c1020")
    scene.rectangle((0, 300, 599, 399), fill="#14120f")
    for lamp in range(4):
        across = 90 + 140 * lamp
        scene.line([(across, 320), (across, 150)], fill="#2a2a2a", width=6)
        scene.ellipse((across - 12, 130, across + 12, 154), fill="#c89040")
    scene.save("night.png")


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    night()
    photo = Image.open("night.png").convert("RGB;16")
    photo = levels(photo, low_input=0.05, high_input=0.8)
    glow = gaussian_blur(photo, 14.0)
    photo = with_layer(photo, glow, Blend.ADDITION, opacity=0.9)
    photo.convert("RGB").save("glow.png")

    before, after = Image.open("night.png").to_array(u8), Image.open("glow.png").to_array(u8)
    print("lamp", before[142, 90, :], after[142, 90, :])
    print("beside it", before[142, 115, :], after[142, 115, :])
    print("sky", before[20, 300, :], after[20, 300, :])
```

It prints:

```text
lamp [200 144  64] [255 196  81]
beside it [12 16 32] [77 54 42]
sky [12 16 32] [ 0  8 38]
```

## Modes and rounding

A result has the mode of the picture given: 8-bit colour gives 8-bit colour, and a grey picture
stays grey even where a layer in colour is laid on it. Convert it first for another.

An 8-bit picture is rounded to 8 bits after every filter. One filter does no harm, but several in a
row can turn a smooth sky into bands. `convert("RGB;16")` first, as above, keeps 256 times finer
steps, and `convert("RGB;F")` keeps values above white and below black as well.

Samples are taken to be sRGB numbers, as nearly every file holds
([light is not linear in these numbers](images.md#pixels-as-numbers)). The blurs, sharpening and
layers turn them into light, work on that and turn it back, as GIMP does.
[Image colours](image-colors.md) says which of the adjustments work on light and which on the
numbers themselves.

## Empty edges

`crop_to_content` cuts off the rows and columns at the edges that hold nothing but the background,
such as the paper round a scanned drawing. With `inside` it takes out every such row and column,
also between things, which moves these together:

```python
from images import Image
from images.filters import crop_to_content


def main() -> Raises[None, ValueError]:
    page = Image.new("RGB", (300, 200), "white")
    page.rectangle((40, 30, 59, 49), fill="red")
    page.rectangle((200, 130, 219, 159), fill="blue")
    print(crop_to_content(page).size)
    print(crop_to_content(page, inside=True).size)
    page.putpixel((290, 10), (250, 250, 250))
    print("with a speck", crop_to_content(page).size, crop_to_content(page, tolerance=0.05).size)
```

It prints:

```text
(180, 130)
(40, 50)
with a speck (251, 150) (180, 130)
```

The background is the colour of the corner that most other corners are like. A pixel belongs to it
when none of its samples, alpha included, is further than `tolerance` away, as a share of the way
from black to white. A scan or a JPEG file needs 0.1 or so, as its paper is not of one colour. Clear
pixels are all alike, whatever colour they hide. A picture without anything else stays whole. A
photograph of 24 million pixels takes 0.1 seconds on 4 cores.

## Laying one picture on another

`with_layer(image, layer, mode, opacity)` puts `layer`, of the same size, on `image`. `opacity`
from 0 to 1 is how much of it shows, and each pixel of it also counts by its alpha. `mode` is one of
the 34 modes of `Blend`, with GIMP's names:

| Modes | What they do |
| --- | --- |
| `NORMAL` | Covers |
| `DISSOLVE` | Covers whole pixels or leaves them out, as many as the opacity and the alpha say |
| `LIGHTEN`, `LUMA_LIGHTEN`, `SCREEN`, `DODGE`, `ADDITION` | Lighten |
| `DARKEN`, `LUMA_DARKEN`, `MULTIPLY`, `BURN`, `LINEAR_BURN` | Darken |
| `OVERLAY`, `SOFT_LIGHT`, `HARD_LIGHT`, `VIVID_LIGHT`, `PIN_LIGHT`, `LINEAR_LIGHT`, `HARD_MIX` | Darken the dark and lighten the light |
| `DIFFERENCE`, `EXCLUSION`, `SUBTRACT`, `GRAIN_EXTRACT`, `GRAIN_MERGE`, `DIVIDE` | Compare or combine the two |
| `HSV_HUE`, `HSV_SATURATION`, `HSV_VALUE`, `HSL_COLOR` | Take one part of the layer's colour |
| `LCH_HUE`, `LCH_CHROMA`, `LCH_COLOR`, `LCH_LIGHTNESS`, `LUMINANCE` | The same, by how colours look to the eye |

To keep several pictures apart, each with its own place, mask and opacity, see
[Image layers, GIMP and Photoshop files](image-layers.md).

With a `selection` the layer shows only there. [Image selections](image-selections.md) has those,
and limits any filter to a part of the picture as well.

`NORMAL` and `DISSOLVE` also fill in where `image` is clear. Every other mode changes only what is there. Half a
white layer on black gives 188 of 255, half the light, where the mean of the numbers would be 128.

## A filter of your own

The functions use only what `images` offers every program, so your own filter is a function of the
same form:

```python
from images import Image
from images.filters import levels


def negative(image: Image) -> Raises[Image, ValueError]:
    """The picture with black and white changed over."""
    return Image.fromarray(1 - image.convert("RGB;F").to_array(f32)).convert(image.mode)


def main() -> Raises[None, ValueError]:
    greys: Array[u8, 2] = Array.zeros((2, 2), u8)
    greys[0, 1] = u8(200)
    print(levels(negative(Image.fromarray(greys)), high_output=0.5).to_array(u8)[0, :, 0])
```

It prints:

```text
[128  28]
```

## Errors

| What went wrong | Error |
| --- | --- |
| A share outside its range, a `radius` or `threshold` below 0, or a setting that is infinite or not a number | `ValueError`, which names the setting |
| A layer of another size | `ValueError`: `images do not match` |

## Cost

On 4 cores, a drawn picture of 24 million 8-bit pixels takes 0.15 seconds for `with_layer` with 0.6 GB
of memory, and 0.1 with a small selection. A 16-bit picture takes somewhat longer. The pages on
[colours](image-colors.md#cost), [blurs](image-blurs.md#cost) and [detail](image-detail.md#cost),
[bending](image-distorts.md#cost), [prints](image-prints.md#cost), [mapping](image-mapping.md#cost),
[tiles](image-tiles.md#cost), [light](image-lights.md#cost),
[shadows](image-shadows.md#cost), [lamps](image-lamps.md#cost),
[paintings](image-paintings.md#cost) and [frames](image-decor.md#cost) have the others.