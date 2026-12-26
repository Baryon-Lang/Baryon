# Image layers and GIMP files

`images.layers` keeps the pictures of a composition apart, as GIMP's layers do, so that any of them
can still be moved, faded or hidden before they are put together. It also opens and saves XCF
files, GIMP's own format. To lay one picture on another once and be done, use
[`with_layer`](image-filters.md#laying-one-picture-on-another).

| Call | Gives |
| --- | --- |
| [`Layer(image, mode=Blend.NORMAL, opacity=1.0, *, at=(0, 0), mask=None, name="", visible=True, composite=None)`](#a-layer) | One layer |
| [`Layer.group(layers, mode=Blend.NORMAL, opacity=1.0, *, mask=None, name="", visible=True, composite=None, pass_through=False)`](#a-group) | Several layers treated as one |
| [`merge_layers(layers, size)`](#putting-layers-together) | The picture they make |
| [`open_layers(path, max_pixels=178956970)`](#opening-an-xcf-file) | The layers, saved channels, paths, size and mode of an XCF file, and what was not read |
| [`save_layers(path, layers, size, *, channels=None, paths=None, icc_profile=None, guides=None)`](#saving-an-xcf-file) | An XCF file |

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

Five more fields are set for you: `layers` and `is_group` by `Layer.group`, `is_older` by
`open_layers`, for a layer whose mode mixes as in GIMP 2.8 and before, `text` by
[`Editor.add_text`](image-editing.md#texts), for a layer that is a text, and `depth` in the [list of
an `Editor`](image-editing.md#groups), in how many groups the layer lies. `merge_layers` and
`save_layers` take such a list too, or a part of it: `save_layers("a.xcf", editor.layers,
editor.size)`.

## A group

The layers of a group are put together first, on nothing, and the result is one layer with the
group's own mode, opacity and mask. A blend mode inside therefore does not reach what lies below
the group. A group's mask is as large as the whole picture.

With `pass_through=True` the layers mix with what lies below the group, as if there were no group,
and the group's opacity and mask still hold for all of them at once. One case differs from GIMP: a
group under full opacity that holds a layer composited by `LAYER` or `INTERSECTION`. GIMP then fades
the picture below too, until it is gone at opacity 0. Here a group at opacity 0 does nothing, which
is the published rule for groups of the PDF standard (ISO 32000-1).

## Putting layers together

`merge_layers(layers, size)` returns a picture of `size`, a width and a height, that is clear where
no layer lies. Its mode is `"RGBA"`, or `"RGBA;16"` or `"RGBA;F"` when one of the layers is that
deep. Colours are mixed as light. The lowest layer that shows covers, whatever its mode, because
there is nothing under it to mix with. For a picture without an alpha channel, lay it on a full
`Layer` and `convert("RGB")`.

The results were compared with GIMP 3.2's for every blend mode and way to composite.

## Opening an XCF file

`open_layers(path)` reads files that GIMP 2.8 to 3.2 saved, in every depth, in colour, grey or with
a palette. It gives a `LayeredImage`:

| Field | Meaning |
| --- | --- |
| `layers` | The layers, the lowest first |
| `channels` | A `dict` of the saved channels: each name with its [`Selection`](image-selections.md), as large as the picture |
| `paths` | A `dict` of the paths: each name with its [`Path`](image-paths.md), the topmost first |
| `guides` | [Lines](#guides) to put things in line by |
| `size` | The width and the height |
| `mode` | The mode of an image that holds the picture without loss, such as `"LA"` for a grey one. `merge_layers` gives colours in any case; `convert(opened.mode)` changes that |
| `left_out` | What else the file holds, in words, such as `the sample points`. Saving the layers again loses it |

A picture of more than `max_pixels`, 178,956,970 unless you say otherwise, raises `OSError` before
memory is taken for it, because a small file can claim to hold a very large picture.

Metadata and the letters of a text layer are left out; the text's pixels are kept. So is the
colour profile, which [`profile_in`](image-profiles.md) reads. Something whose absence would make
the picture look wrong is an error instead: layer effects, a floating selection, and the modes
Dissolve, Behind, Erase, Merge and Split. The message names the layer, so that you can merge it in
GIMP.

## Saving an XCF file

`save_layers(path, layers, size)` writes a file for GIMP 2.10 and later, with everything a `Layer`
holds. The file has colours when a layer has and is grey otherwise, in the depth of the deepest
layer. GIMP shows saved files as `merge_layers` puts them together, apart from the case of a
[group](#a-group) named above. A file already at `path` is replaced.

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

### Guides

`guides` keeps the lines that GIMP pulls out of its rulers. `Guides(columns, rows)` holds the
columns of the upright ones and the rows of the level ones, counted from the left and the upper edge
of the picture, so that `[0, 40]` are the two edges of one 40 wide. One outside of the picture is a
`ValueError`.

```python
from images import Image
from images.layers import Guides, Layer, open_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    ground: Array[u8, 2] = Array.zeros((30, 40), u8)
    layers = [Layer(Image.fromarray(ground), name="Sky")]
    save_layers("thirds.xcf", layers, (40, 30), guides=Guides([13, 27], [10, 20]))
    guides = open_layers("thirds.xcf").guides
    print(guides.columns, guides.rows)
    print(guides.snapped((12.0, 15.0), 3.0))
    print(guides.snapped_box((20.0, 2.0, 26.0, 12.0), 3.0))
    print(guides.snapped((3.0, 15.0), 3.0, grid=8.0))
```

It prints:

```text
[13, 27] [10, 20]
(13.0, 15.0)
(1.0, -2.0)
(0.0, 16.0)
```

`snapped(place, reach)` moves a place, a column and a row, to the guides that are at most `reach`
pixels away, each of the two by itself. `snapped_box(box, reach)` says how far right and down to
move a box, its left, top, right and bottom, so that an edge or its middle lies on a guide. With
`grid=8.0` both also find lines 8 pixels apart, where no guide is near enough.

## Errors

| What went wrong | Error |
| --- | --- |
| An opacity outside 0 to 1, a mask of another size than its layer, a channel of another size than the picture, a place of a path past 1e9 pixels, a size that is not positive | `ValueError` |
| A side longer than 524288 pixels, in `save_layers` | `ValueError` |
| A file that cannot be read or written | `OSError` |
| A file that is not XCF, is damaged, or holds something that cannot be left out | `OSError`, which says what |

## Cost

On 4 cores, three layers of 24 million 8-bit pixels, one of them in a group, are put together in
0.4 seconds, saved in 1.9 and opened in 1.4. The layers are copied for it. When one of them is
grey or has an older mode it takes 0.7 seconds, and 16 bytes a pixel and as much again for each
group inside another.

Colour layers without a group or an older mode are not copied. Two of that size with 8 bits for a
colour take 0.1 seconds, 0.2 when the upper one is half clear, and 0.2 in the mode `SCREEN`. Half
clear ones take 0.7 seconds with 16 bits and 1.4 with floats. The pixels are the same.
