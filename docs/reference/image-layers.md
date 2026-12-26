# Image layers, GIMP and Photoshop files

`images.layers` keeps the pictures of a composition apart, as GIMP's layers do, so that any of them
can still be moved, faded or hidden before they are put together. It also opens and saves XCF
files, GIMP's own format, and [PSD and PSB files](#photoshop-files), Photoshop's. To lay one picture
on another once and be done, use [`with_layer`](image-filters.md#laying-one-picture-on-another).

| Call | Gives |
| --- | --- |
| [`Layer(image, mode=Blend.NORMAL, opacity=1.0, *, at=(0, 0), mask=None, name="", visible=True, composite=None)`](#a-layer) | One layer |
| [`Layer.group(layers, mode=Blend.NORMAL, opacity=1.0, *, mask=None, name="", visible=True, composite=None, pass_through=False)`](#a-group) | Several layers treated as one |
| [`Layer.adjust(adjustment, mode=Blend.NORMAL, opacity=1.0, *, mask=None, name="", visible=True)`](#adjustment-layers) | A layer that changes the colours of those below it |
| [`merge_layers(layers, size)`](#putting-layers-together) | The picture they make |
| [`open_layers(path, max_pixels=178956970)`](#opening-an-xcf-file) | The layers, saved channels, paths, size and mode of an XCF, PSD or PSB file, and what was not read |
| [`save_layers(path, layers, size, *, channels=None, paths=None, icc_profile=None)`](#saving-an-xcf-file) | An XCF file, or for a name in `.psd` or `.psb` one of Photoshop |

A stack of layers is an ordinary list, the lowest layer first. `append`, `pop`, slices and
loops work on it as on any list.

```python
from images import Image
from images.layers import Blend, Layer, merge_layers, open_layers, save_layers
from images.selections import Selection


def plain(size: tuple[int, int], red: int, green: int, blue: int) -> Raises[Image, ValueError]:
    """A picture of `size` in one colour."""
    pixels: Array[u8, 3] = Array.zeros((size[1], size[0], 3), u8)
    pixels[:, :, 0] = u8(red)
    pixels[:, :, 1] = u8(green)
    pixels[:, :, 2] = u8(blue)
    return Image.fromarray(pixels)


def main() -> Raises[None, OSError | ValueError]:
    size = (40, 30)
    layers = [
        Layer(plain(size, 20, 30, 60), name="Sky"),
        Layer(plain((20, 10), 200, 100, 0), Blend.SCREEN, 0.5, at=(10, 5), name="Glow"),
    ]
    print(merge_layers(layers, size).to_array(u8)[8, 15, :])

    # Everything about a layer can be changed until the end.
    layers[1].opacity = 1.0
    layers[1].at = (0, 0)
    layers[1].mask = Selection.ellipse((20, 10), (0, 0, 20, 10))
    save_layers("sky.xcf", layers, size)

    opened = open_layers("sky.xcf")
    print(opened.size, opened.mode, len(opened.left_out))
    for layer in opened.layers:
        print(layer.name, layer.opacity, layer.at, layer.mask is not None)
    merged = merge_layers(opened.layers, opened.size).to_array(u8)
    print(merged[5, 10, :], merged[0, 0, :])

```

It prints:

```text
[150  88  60 255]
(40, 30) RGBA 0
Sky 1.0 (0, 0) False
Glow 1.0 (0, 0) True
[204 118  60 255] [ 20  30  60 255]
```

## A layer

Every argument of `Layer` is also a field that can be read and changed.

| Field | Meaning |
| --- | --- |
| `image` | The picture. It may be smaller or larger than the whole, and of any mode |
| `mode` | One of the 33 [blend modes](image-filters.md#laying-one-picture-on-another) |
| `opacity` | From 0, not seen, to 1 |
| `at` | The column and row of the whole where its left upper corner lies. They may be negative; what lies outside is cut off |
| `mask` | A [`Selection`](image-selections.md) as large as the layer: the layer shows where it selects. `None` shows all |
| `name` | For people. It changes nothing |
| `visible` | `False` keeps the layer but does not show it |
| `composite` | What is kept where the layer or what lies below is clear, a `Composite`. `None` is what GIMP does for the mode: `UNION` for `NORMAL`, `BACKDROP` for the others |

`Composite.UNION` keeps both, `BACKDROP` only where something lies below, `LAYER` only
where the layer is, and `INTERSECTION` only where both are.

Two fields are for layers that mix [as in Photoshop](#photoshop-files) and are set after the layer
is made. `fill`, 1.0 at first, is how much of the layer's own pixels shows. It is one more opacity,
but in the modes `BURN`, `LINEAR_BURN`, `DODGE`, `ADDITION`, `VIVID_LIGHT`, `LINEAR_LIGHT` and
`DIFFERENCE` of a layer that is `in_numbers` it weakens the colour of the layer, and not how much it
covers. `alpha_fills` says that what is half clear in the layer weakens its colour too in these
modes, which Photoshop calls "Transparency Shapes Layer" when it is off. A group that passes through
has no mode, so its `fill` is plain opacity.

Seven more fields are set for you: `layers` and `is_group` by `Layer.group`, `adjustment` by
[`Layer.adjust`](#adjustment-layers), `is_older` by
`open_layers`, for a layer whose mode mixes as in GIMP 2.8 and before, `in_numbers` for one that
mixes [as in Photoshop](#photoshop-files), `text` by [`Editor.add_text`](image-editing.md#texts),
for a layer that is a text, and `depth` in the [list of an `Editor`](image-editing.md#groups), in
how many groups the layer lies. `merge_layers` and `save_layers` take such a list too, or a part of
it: `save_layers("a.xcf", editor.layers, editor.size)`. `layer.has_pixels()` says whether a layer
has a picture of its own, which a group and an adjustment have not.

## A group

The layers of a group are put together first, on nothing, and the result is one layer with the
group's own mode, opacity and mask. A blend mode inside therefore does not reach what lies below
the group. A group's mask is as large as the whole picture.

With `pass_through=True` the layers mix with what lies below the group, as if there were no group,
and the group's opacity and mask still hold for all of them at once. One case differs from GIMP: a
group under full opacity that holds a layer composited by `LAYER` or `INTERSECTION`. GIMP then fades
the picture below too, until it is gone at opacity 0. Here a group at opacity 0 does nothing, which
is the published rule for groups of the PDF standard (ISO 32000-1).

## Adjustment layers

An adjustment layer has no picture. It changes the colours of all that lies below it, and leaves
those pixels as they are, so that it can be changed later or taken away. In a group it changes only
what lies below it in the group, unless that passes through. Its mask, as large as the whole
picture, says where it works, its opacity how strongly, and its mode how the changed colours mix
with those before. It never changes what is clear.

```python
from images import Image
from images.layers import Adjustment, Layer, merge_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    size = (4, 1)
    photo = Layer(Image.new("RGB", size, "#804020"), name="Photo")
    for adjustment in [
        Adjustment.levels(0.0, 0.8, 1.2), Adjustment.hue_saturation(120.0),
        Adjustment.black_and_white(),
    ]:
        layers = [photo.copy(), Layer.adjust(adjustment.copy(), name="Look")]
        print(adjustment.kind.name, merge_layers(layers, size).getpixel((0, 0)))
        save_layers("look.psd", layers, size)
```

```text
LEVELS [173, 97, 54, 255]
HUE_SATURATION [32, 128, 64, 255]
BLACK_AND_WHITE [77, 77, 77, 255]
```

| Function of `Adjustment` | What it does |
| --- | --- |
| `invert()` | Each colour becomes its opposite |
| `threshold(level=0.5)` | White for what is as bright as `level` or brighter, black for the rest |
| `posterize(count=4)` | Only `count` values for each channel, 2 to 255 |
| `levels(low_input=0.0, high_input=1.0, gamma=1.0, low_output=0.0, high_output=1.0, *, red, green, blue)` | Stretches a range of numbers over another. `red`, `green` and `blue` are the same five for one channel |
| `curves(points, *, red=[], green=[], blue=[])` | A smooth curve through 2 to 19 points, each a number and what becomes of it |
| `exposure(stops=0.0, offset=0.0, gamma=1.0)` | More or less light, in stops of a camera |
| `brightness_contrast(brightness=0.0, contrast=0.0, middle=127/255)` | As Photoshop does with "Use Legacy" |
| `hue_saturation(hue=0.0, saturation=0.0, lightness=0.0, *, bands=[])` | Turns the hues by degrees and makes colours stronger or lighter; up to six `HueBand` values do more to some hues |
| `colorize(hue, saturation=0.25, lightness=0.0)` | One hue for everything |
| `channel_mixer(red, green, blue)` | Each channel from shares of all three and a number that is added |
| `black_and_white(red=0.4, yellow=0.6, green=0.4, cyan=0.6, blue=0.2, magenta=0.8)` | Grey, with a brightness for each of six colours |
| `selective_color(inks, is_absolute=False)` | More or less ink for each of nine ranges of colours |

Numbers go from 0, black, to 1, white, and changes from -1 to 1. A setting out of range raises
`ValueError`. An `Adjustment` can be read, in its fields `kind`, an `AdjustmentKind`, and
`settings`, a list of numbers in the order of the function; to change one, make another. The
formulas are Photoshop's, which work on the sRGB numbers of a picture even when the layers mix
light. The functions of [`images.filters`](image-colors.md) follow GIMP and give somewhat other
colours.

A [Photoshop file](#photoshop-files) keeps adjustment layers. An XCF file has no room for them, and
`save_layers` raises `ValueError`, which names the layer; merge it down first.

## Putting layers together

`merge_layers(layers, size)` returns a picture of `size`, a width and a height, that is clear where
no layer lies. Its mode is `"RGBA"`, or `"RGBA;16"` or `"RGBA;F"` when one of the layers is that
deep. Colours are mixed as light, but in the layers of a [Photoshop file](#photoshop-files). The
lowest layer that shows covers, whatever its mode, because there is nothing under it to mix with.
For a picture without an alpha channel, lay it on a full `Layer` and `convert("RGB")`.

The results were compared with GIMP 3.2's for every blend mode and way to composite.

## Opening an XCF file

`open_layers(path)` reads files that GIMP 2.8 to 3.2 saved, in every depth, in colour, grey or with
a palette. It gives a `LayeredImage`:

| Field | Meaning |
| --- | --- |
| `layers` | The layers, the lowest first |
| `channels` | A `dict` of the saved channels: each name with its [`Selection`](image-selections.md), as large as the picture |
| `paths` | A `dict` of the paths: each name with its [`Path`](image-paths.md), the topmost first |
| `size` | The width and the height |
| `mode` | The mode of an image that holds the picture without loss, such as `"LA"` for a grey one. `merge_layers` gives colours in any case; `convert(opened.mode)` changes that |
| `left_out` | What else the file holds, in words, such as `the guides`. Saving the layers again loses it |

A picture of more than `max_pixels`, 178,956,970 unless you say otherwise, raises `OSError` before
memory is taken for it, because a small file can claim to hold a very large picture.

Guides, metadata and the letters of a text layer are left out; the text's pixels are kept. So is the
colour profile, which [`profile_in`](image-profiles.md) reads. Something whose absence would make
the picture look wrong is an error instead: layer effects, a floating selection, and the modes
Dissolve, Behind, Erase, Merge and Split. The message names the layer, so that you can merge it in
GIMP.

## Saving an XCF file

`save_layers(path, layers, size)` writes a file for GIMP 2.10 and later, with everything a `Layer`
holds. The file has colours when a layer has and is grey otherwise, in the depth of the deepest
layer. GIMP shows saved files as `merge_layers` puts them together, apart from the case of a
[group](#a-group) named above and of some layers of a [Photoshop file](#photoshop-files). A file
already at `path` is replaced.

GIMP mixes `LCH_HUE`, `LCH_CHROMA`, `LCH_COLOR`, `LCH_LIGHTNESS`, `LUMA_LIGHTEN` and `LUMA_DARKEN`
in one way alone, and never as sRGB numbers. A layer in one of these modes that is `in_numbers`, as
those of a Photoshop file are, loses that in an XCF file, and the picture can change by more than
half of the scale. Save such layers as a `.psd` file, or merge them first. The same goes for a
[`fill`](#a-layer) below 1 in the seven modes where it weakens the colour of a layer: an XCF file has
no place for it and keeps it as plain opacity.

`channels` keeps selections in the file under a name, where GIMP lists them under Channels and can
select by them again:

```python
from images import Image
from images.layers import Layer, open_layers, save_layers
from images.selections import Selection


def main() -> Raises[None, OSError | ValueError]:
    ground: Array[u8, 2] = Array.zeros((30, 40), u8)
    layers = [Layer(Image.fromarray(ground), name="Sky")]
    channels = {"Moon": Selection.ellipse((40, 30), (5, 5, 25, 25))}
    save_layers("moon.xcf", layers, (40, 30), channels=channels)
    opened = open_layers("moon.xcf")
    for name in opened.channels:
        print(name, opened.channels[name].to_array()[15, 0:8])
```

It prints:

```text
Moon [0.        0.        0.        0.        0.        0.9843137 1.
 1.       ]
```

Their numbers are rounded to the depth of the file, 1 part in 255 for 8 bits. The colour that GIMP
shows a channel in is not kept: a saved one is black and hidden.

`paths` does the same for [paths](image-paths.md), which GIMP lists under Paths. A path that came
from GIMP can be stroked, turned into a selection, or changed and saved again:

```python
from images import Image
from images.layers import Layer, open_layers, save_layers
from images.paths import Path


def main() -> Raises[None, OSError | ValueError]:
    ground: Array[u8, 2] = Array.zeros((30, 40), u8)
    layers = [Layer(Image.fromarray(ground), name="Sky")]
    paths = {"Horizon": Path.polygon([(0.0, 20.0), (40.0, 20.0)], closed=False)}
    save_layers("horizon.xcf", layers, (40, 30), paths=paths)
    opened = open_layers("horizon.xcf")
    for name in opened.paths:
        print(name, opened.paths[name].length(), opened.paths[name].bounds())
    pen = opened.paths["Horizon"].stroke(opened.size, 3.0)
    print(pen.to_array()[17:23, 5])
```

It prints:

```text
Horizon 40.0 (0.0, 20.0, 40.0, 20.0)
[0.  0.5 1.  1.  0.5 0. ]
```

The places are kept as 32-bit floats, about seven digits. Whether GIMP shows a path, its colour tag,
its locks and the pen pressure at its nodes are not kept: a saved path shows.

## Photoshop files

`open_layers` reads `.psd` and `.psb` files too, whatever their name, and `save_layers` writes one
when the name ends so. A `.psb` file, "Large Document Format", may have sides of 300,000 pixels in
place of 30,000, and more than 2 GB.

```python
from images import Image
from images.layers import Blend, Layer, merge_layers, open_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    size = (4, 1)
    layers = [
        Layer(Image.new("RGB", size, "#204060"), name="Sky"),
        Layer(Image.new("RGB", size, "#c86400"), Blend.SCREEN, 0.5, name="Glow"),
    ]
    print(merge_layers(layers, size).to_array(u8)[0, 0, :])
    save_layers("sky.psd", layers, size)

    opened = open_layers("sky.psd")
    for layer in opened.layers:
        print(layer.name, layer.mode.name, f"{layer.opacity:.3f}", layer.in_numbers)
    print(merge_layers(opened.layers, opened.size).to_array(u8)[0, 0, :])
```

It prints:

```text
[153 110  96 255]
Sky NORMAL 1.000 True
Glow SCREEN 0.502 True
[120 102  96 255]
```

The two pictures differ because Photoshop mixes the numbers of a file as they are, and GIMP and
`Layer` mix light. A layer that `open_layers` read from a Photoshop file has `in_numbers` set, and
`merge_layers` then shows what Photoshop shows: within about 2 steps of 255 where `left_out` names
nothing that changes the look, but for the edges of texts. Set `in_numbers` to `True` on each of
your own layers, the groups too, to see before saving what Photoshop will make of them. In a file of
32-bit floats Photoshop mixes light, and so does this.

| In the file | In `Layer` |
| --- | --- |
| Layers, groups, opacity, hidden layers, names | The same. A file holds opacity in steps of 1/255. The fill opacity is `fill` |
| 27 blend modes and Pass Through | The mode with the same formula. Hue, Saturation, Color and Luminosity are `LCH_HUE`, `LCH_CHROMA`, `LCH_COLOR` and `LCH_LIGHTNESS`, Lighter Color and Darker Color `LUMA_LIGHTEN` and `LUMA_DARKEN`, Linear Dodge `ADDITION`. Dissolve is read as `NORMAL` |
| A layer mask, an outline as a mask, or both, each with its density | `mask`, with everything outside the layer cut off |
| A clipping mask, layers clipped to the one below | A group of that layer and the clipped ones, which have `composite=Composite.BACKDROP`. Such a group is written as a clipping mask again |
| The same on a group that passes through, or with "Blend Clipped Layers as Group" off | A group with `pass_through`, which lets the clipped layers mix with what lies below too. Its mask, or that of a group named `clipped` in it, says where they show |
| The [adjustment layers](#adjustment-layers) of the twelve kinds above | `adjustment` |
| Alpha channels and paths | `channels` and `paths` |
| 8, 16 and 32 bits; RGB, grey, a palette, bitmap, duotone | Images of 8 or 16 bits or floats, in colour or grey |

Kept as pixels, and named in `left_out`: texts, shapes, fills, smart objects. Left out, and named
there too: layer effects such as shadows, knockout, a range of colours to blend in, the other
adjustment layers, which are Vibrance, Color Balance, Photo Filter, Gradient Map, Color Lookup,
Brightness/Contrast without "Use Legacy", curves drawn by hand, a tint in Black & White and any in a
file of 32 bits, the soft edge of a mask, the edges and the background of an artboard, guides, locks
and colour tags. The fill opacity is named in Linear Light, Difference and Hard Mix, where it could
not be compared with Photoshop, and for a group that passes through. Whatever changes how the
picture looks says so in `left_out`. The edges of a text can be up to 40 of 255 away from Photoshop,
which blends them by a rule of its own. An adjustment is within 5 of 255 but in a few pixels: those
that Threshold or Posterize puts on the other side of a step, those at a steep place of a curve, and
nearly grey ones whose saturation is raised far. CMYK, Lab and multichannel pictures raise an
`OSError`; change them to RGB in Photoshop first.

A layer in Hue, Saturation, Color, Luminosity, Lighter Color or Darker Color looks different once it
is saved in an [XCF file](#saving-an-xcf-file). A file whose layers are all left out opens as an
empty list, and a `.psd` file saved from that shows white.

Every file also gets the flat picture that programs without layers show. `ValueError` says which
layer Photoshop has no room for: one of the modes `HSV_HUE`, `HSV_SATURATION`, `HSV_VALUE`,
`HSL_COLOR`, `GRAIN_EXTRACT` and `GRAIN_MERGE`, or the ways to composite `LAYER`, `INTERSECTION` and,
outside a clipping mask, `BACKDROP`.

## Errors

| What went wrong | Error |
| --- | --- |
| An opacity or a fill outside 0 to 1, a mask of another size than its layer, a channel of another size than the picture, a place of a path past 1e9 pixels, a size that is not positive | `ValueError` |
| A side longer than 524288 pixels in an XCF file, 30000 in a `.psd` and 300000 in a `.psb` file, in `save_layers` | `ValueError` |
| A setting of an `Adjustment` out of its range, or an adjustment layer in an XCF file | `ValueError` |
| A layer that a [Photoshop file](#photoshop-files) has no room for | `ValueError`, which names it |
| A file that cannot be read or written | `OSError` |
| A file that is not XCF, PSD or PSB, is damaged, or holds something that cannot be left out | `OSError`, which says what |

## Cost

On 4 cores, three layers of 24 million 8-bit pixels, one of them in a group, are put together in
0.4 seconds, saved in 1.9 and opened in 1.4. The layers are copied for it. When one of them is
grey or has an older mode it takes 0.7 seconds, and 16 bytes a pixel and as much again for each
group inside another.

Colour layers without a group or an older mode are not copied. Two of that size with 8 bits for a
colour take 0.1 seconds, 0.2 when the upper one is half clear, and 0.2 in the mode `SCREEN`. Half
clear ones take 0.7 seconds with 16 bits and 1.4 with floats. The pixels are the same.

The same three layers as a Photoshop file, whose numbers are mixed, are put together in 0.4 seconds,
saved in 2.4 and opened in 0.4. An `Editor` opens that file in 0.9 seconds, and takes 0.4 after a
change that the whole picture shows, such as another opacity.

An adjustment over a layer of 12 million pixels takes 0.01 to 0.1 seconds more where numbers are
mixed, and 0.3 to 0.5 where light is.
