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
| [`Effect.drop_shadow(color="black", *, ...)`, `inner_shadow`, `outer_glow`, `inner_glow`, `satin`, `bevel`, `stroke`, `color_overlay`, `gradient_overlay`, `pattern_overlay`](#layer-effects) | Something drawn along the shape of a layer, for `layer.effects` |
| [`merge_layers(layers, size)`](#putting-layers-together) | The picture they make |
| [`open_layers(path, max_pixels=178956970)`](#opening-an-xcf-file) | The layers, saved channels, paths, size and mode of an XCF, PSD or PSB file, and what was not read |
| [`save_layers(path, layers, size, *, channels=None, paths=None, icc_profile=None, guides=None, exif=None, xmp=None, dpi=None)`](#saving-an-xcf-file) | An XCF file, or for a name in `.psd` or `.psb` one of Photoshop |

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
| `mode` | One of the 34 [blend modes](image-filters.md#laying-one-picture-on-another) |
| `opacity` | From 0, not seen, to 1 |
| `at` | The column and row of the whole where its left upper corner lies. They may be negative; what lies outside does not show, and files keep it |
| `mask` | A [`Selection`](image-selections.md) as large as the layer: the layer shows where it selects. `None` shows all |
| `mask_is_off` | `True` to show all of the layer and keep the `mask` for later, as Disable Layer Mask does in GIMP. The files of GIMP and Photoshop keep that too |
| `name` | For people. It changes nothing |
| `visible` | `False` keeps the layer but does not show it |
| `composite` | What is kept where the layer or what lies below is clear, a `Composite`. `None` is what GIMP does for the mode: `UNION` for `NORMAL`, `BACKDROP` for the others |

`Composite.UNION` keeps both, `BACKDROP` only where something lies below, `LAYER` only
where the layer is, and `INTERSECTION` only where both are.

Two fields are for layers that mix [as in Photoshop](#photoshop-files) and are set after the layer
is made. `fill`, 1.0 at first, is how much of the layer's own pixels shows. It is one more opacity,
but in the modes `BURN`, `LINEAR_BURN`, `DODGE`, `ADDITION`, `VIVID_LIGHT`, `LINEAR_LIGHT`,
`DIFFERENCE` and `HARD_MIX` of a layer that is `in_numbers` it weakens the colour of the layer, and
not how much it covers. `alpha_fills` says that what is half clear in the layer weakens its colour
too in these modes, and that the [effects](#layer-effects) of a layer in any mode follow its mask
alone. That is Photoshop's "Transparency Shapes Layer" when it is off. A group that passes through
has no mode, so its `fill` is plain opacity. Two more are [`gamma`](#the-gamma-of-a-layer) and
[`knockout`](#knockout). Two that change no pixel are [`locks` and
`tag`](#locks-and-colour-tags).

Nine more fields are set for you: `layers` and `is_group` by `Layer.group`, `adjustment` by
[`Layer.adjust`](#adjustment-layers), `is_older` by `open_layers`, for a layer whose mode mixes as
in GIMP 2.8 and before, `in_numbers` for one that mixes [as in Photoshop](#photoshop-files), `text`
by [`Editor.add_text`](image-editing.md#texts), for a layer that is a text, `shape` by
[`Editor.add_shape`](image-editing.md#shapes), for a shape or a fill layer, `filtered` by
[`Editor.change_filters`](image-editing.md#filters-that-stay), for one whose filters stay, and
`depth` in the [list of an `Editor`](image-editing.md#groups), in how many groups the layer lies.
`merge_layers` and `save_layers` take such a list too, or a part of it: `save_layers("a.xcf",
editor.layers, editor.size)`. `layer.has_pixels()` says whether a layer has a picture of its own,
which a group and an adjustment have not.

### The gamma of a layer

`gamma` says how the edge of a layer that is `in_numbers` mixes with what lies below. At 0, as
usual, the numbers of the two colours are mixed as they are. Above 0 they are first made light, and
that a number of a curve of this gamma. So 1.0 mixes light, and a larger one lies between the two.
Photoshop mixes texts at 1.45 unless its colour settings say another, which keeps thin letters from
looking too bold. `open_layers` sets that for the texts of a Photoshop file of 8 or 16 bits:

```python
from images import Image
from images.layers import Layer, merge_layers


def main() -> Raises[None, ValueError]:
    size = (1, 1)
    layers = [Layer(Image.new("RGB", size, "white")), Layer(Image.new("RGB", size, "black"))]
    layers[1].opacity = 0.5
    for i in range(2):
        layers[i].in_numbers = True
    for gamma in [0.0, 1.0, 1.45]:
        layers[1].gamma = gamma
        print(gamma, merge_layers(layers, size).to_array(u8)[0, 0, 0])
```

It prints:

```text
0.0 128
1.0 188
1.45 163
```

A file has no room for it. The setting that a text was made with is not in the file either: for one
that was saved with "Blend Text Colors Using Gamma" off, set `gamma` to 0. `save_layers` writes a
text as pixels, and they mix as numbers when the file is opened again.

### Knockout

A layer with a `knockout` mixes with something further down than what lies right below it, and shows
that through where its own pixels let it, as a hole punched through the layers between:

| `Knockout` | What the layer lies on |
| --- | --- |
| `NONE` | All that lies below it, as usual |
| `GROUP` | The picture before its group. In a group that does not pass through, and in no group, that is nothing |
| `LOWEST` | The lowest layer of the picture |
| `CLEAR` | Nothing |

A group that does not pass through is a picture of its own, so in one all three give a clear hole in
the group. How much gives way is what the layer covers, its alpha with its mask and its `opacity`,
whatever its `fill` is. So a `fill` of 0 shows the layer further down alone:

```python
from images import Image
from images.layers import Knockout, Layer, merge_layers


def main() -> Raises[None, ValueError]:
    size = (3, 1)
    layers = [
        Layer(Image.new("RGBA", size, "#204060"), name="Sky"),
        Layer(Image.new("RGBA", size, "#c86400"), name="Wall"),
        Layer(Image.new("RGBA", (1, 1), "white"), at=(1, 0), name="Window"),
    ]
    layers[2].fill = 0.0
    layers[2].knockout = Knockout.LOWEST
    print(merge_layers(layers, size).to_array(u8)[0, :, :3])
```

It prints:

```text
[[200 100   0]
 [ 32  64  96]
 [200 100   0]]
```

A group can knock out too, and is then put together first, even when it passes through. An
adjustment cannot. In a Photoshop file `GROUP` is a "Shallow" knockout and the others a "Deep" one,
which goes down to a lowest layer without alpha, Photoshop's Background, and to nothing where that
has one. `save_layers` gives the lowest layer an alpha or takes it away as the knockouts need it,
and raises `ValueError` when it cannot, as when some are `LOWEST` and some `CLEAR`.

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
| `threshold(level=0.5, *, bits=8)` | White for what is as bright as `level` or brighter, black for the rest. `bits`, 8 or 16, are those of a sample, and say how fine the steps are |
| `posterize(count=4, *, bits=8)` | Only `count` values for each channel, 2 to 255 |
| `levels(low_input=0.0, high_input=1.0, gamma=1.0, low_output=0.0, high_output=1.0, *, red, green, blue)` | Stretches a range of numbers over another. `red`, `green` and `blue` are the same five for one channel |
| `curves(points, *, red=[], green=[], blue=[])` | A smooth curve through 2 to 19 points, each a number and what becomes of it |
| `exposure(stops=0.0, offset=0.0, gamma=1.0)` | More or less light, in stops of a camera |
| `brightness_curve(brightness=0.0, contrast=0.0)` | Brighter and with more contrast along curves that keep black and white, as Photoshop does. A brightness of 1 is its 150, and a contrast goes from -0.5 to 1 |
| `brightness_contrast(brightness=0.0, contrast=0.0, middle=127/255)` | The same along straight lines, which cuts off bright and dark parts, as Photoshop does with "Use Legacy" |
| `gradient_map(ramp)` | The colour of a [`Ramp`](#layer-effects) for each brightness: black becomes its start and white its end |
| `hue_saturation(hue=0.0, saturation=0.0, lightness=0.0, *, bands=[])` | Turns the hues by degrees and makes colours stronger or lighter; up to six `HueBand` values do more to some hues |
| `colorize(hue, saturation=0.25, lightness=0.0)` | One hue for everything |
| `channel_mixer(red, green, blue)` | Each channel from shares of all three and a number that is added |
| `black_and_white(red=0.4, yellow=0.6, green=0.4, cyan=0.6, blue=0.2, magenta=0.8, *, tint=None)` | Grey, with a brightness for each of six colours, or the `tint` that is given as red, green and blue |
| `selective_color(inks, is_absolute=False)` | More or less ink for each of nine ranges of colours |
| `color_lookup(table)` | What a table says, which is often called a LUT: see [below](#a-table-of-colours) |

Numbers go from 0, black, to 1, white, and changes from -1 to 1. A setting out of range raises
`ValueError`. An `Adjustment` can be read, in its fields `kind`, an `AdjustmentKind`, and
`settings`, a list of numbers in the order of the function; to change one, make another. The
formulas are Photoshop's, which work on the sRGB numbers of a picture even when the layers mix
light. The functions of [`images.filters`](image-colors.md) follow GIMP and give somewhat other
colours.

A [Photoshop file](#photoshop-files) keeps adjustment layers. An XCF file has no room for them, and
`save_layers` raises `ValueError`, which names the layer; merge it down first.

### A table of colours

`Adjustment.color_lookup` takes an array with a new colour for each of a grid of old ones, as the
"LUTs" that give films and photographs their look are made. `table[i, j, k]` is the red, green and
blue that become of the colour whose red is the `i`th of evenly spread ones from 0 to 1, whose green
is the `j`th and whose blue the `k`th. There are 2 to 255 along each side; 17 or 33 are usual. What
lies between is mixed from the four nearest corners.
[`load_color_lookup`](image-resources.md#tables-of-colours) reads one from a `.cube` file.

```python
from images import Image
from images.layers import Adjustment, Layer, merge_layers


def main() -> Raises[None, ValueError]:
    table: Array[f64, 4] = Array.zeros((2, 2, 2, 3), f64)
    for i in range(2):
        for j in range(2):
            for k in range(2):
                red, green, blue = f64(i), f64(j), f64(k)
                table[i, j, k, 0] = 0.1 + 0.9 * red  # lifts the red of the shadows
                table[i, j, k, 1] = green
                table[i, j, k, 2] = 0.8 * blue
    photo = Layer(Image.new("RGB", (1, 1), "#204060"))
    layers = [photo, Layer.adjust(Adjustment.color_lookup(table))]
    print(merge_layers(layers, (1, 1)).getpixel((0, 0)))
```

```text
[54, 64, 77, 255]
```

## Layer effects

An effect is drawn from the shape of a layer: a shadow behind it, a line around it, a colour over
it. It is worked out each time the layers are put together, so it follows when the layer moves or
is painted on. `effects` is a list, empty at first, on a layer or a group. The shape of a group is
that of all it holds, as far as it lies in the picture; one that passes through is put together
first when it has an effect.

```python
from images import Image
from images.layers import Effect, Layer, Ramp, StrokeSide, merge_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    size = (12, 12)
    badge = Layer(Image.new("RGB", (4, 4), "#4080c0"), at=(4, 4), name="Badge")
    sunset = Ramp.through([(0.0, "darkred"), (1.0, "gold")], angle=0.0)
    badge.effects = [
        Effect.drop_shadow(opacity=0.5, distance=3.0, size=0.0),
        Effect.stroke("white", 1.0, StrokeSide.OUTSIDE),
        Effect.gradient_overlay(sunset),
    ]
    layers = [Layer(Image.new("RGB", size, "#c0c0a0"), name="Paper"), badge]
    made = merge_layers(layers, size)
    print("in the badge", made.getpixel((4, 5)), made.getpixel((7, 5)))
    print("its stroke", made.getpixel((3, 5)), "its shadow", made.getpixel((9, 9)))
    badge = layers[1].copy()
    badge.at = (0, 0)  # the effects come along
    layers[1] = badge
    print("moved", merge_layers(layers, size).getpixel((4, 1)))
    save_layers("badge.psd", layers, size)
```

```text
in the badge [139, 0, 0, 255] [231, 171, 0, 255]
its stroke [255, 255, 255, 255] its shadow [140, 140, 116, 255]
moved [255, 255, 255, 255]
```

| Function of `Effect` | What it draws |
| --- | --- |
| `drop_shadow(color="black", *, opacity=0.75, angle=120.0, distance=5.0, spread=0.0, size=5.0, mode=Blend.MULTIPLY, contour=None)` | The shape once more behind the layer, `distance` pixels away from the light, which comes from `angle`, and blurred over `size` pixels, of which the share `spread` stays solid |
| `inner_shadow(...)`, with the same arguments | The shadow of the edge of the layer on the layer, as if it were cut out of the picture |
| `outer_glow(color="lightyellow", *, opacity=0.75, spread=0.0, size=5.0, is_even=False, mode=Blend.SCREEN, ramp=None, contour=None)` | A light around the layer. `is_even` fades it by the distance from the shape, in place of a blur. A `ramp` gives it many colours, the first of them at the layer |
| `inner_glow(...)`, with the same arguments and `is_inverted=False` | A light on the layer, which comes from its edge, or from its middle when `is_inverted` |
| `satin(color="black", *, opacity=0.5, angle=19.0, distance=11.0, size=14.0, is_inverted=True, mode=Blend.MULTIPLY, contour=None)` | A sheen as on cloth, from two copies of the shape, blurred over `size` pixels and moved by `distance` to both sides along `angle`. It shows where they are alike, or where they differ when not `is_inverted` |
| `bevel(style=BevelStyle.INNER, *, size=5.0, depth=1.0, angle=120.0, altitude=30.0, soften=0.0, is_down=False, is_chiselled=False, light="white", shadow="black", opacity=0.75, shadow_opacity=0.75, mode=Blend.SCREEN, shadow_mode=Blend.MULTIPLY, contour=None)` | A slanted edge with [light on it](#a-bevel) |
| `stroke(color="black", size=3.0, side=StrokeSide.OUTSIDE, *, opacity=1.0, mode=Blend.NORMAL, ramp=None, pattern=None)` | A line `size` pixels wide along the edge: `OUTSIDE`, `INSIDE` or half of it on each side with `CENTER`. A `ramp` gives it many colours, and a `pattern` those of a picture |
| `color_overlay(color, *, opacity=1.0, mode=Blend.NORMAL)` | One colour over the layer |
| `gradient_overlay(ramp, *, opacity=1.0, mode=Blend.NORMAL)` | The colours of a `Ramp` over the layer |
| `pattern_overlay(pattern, *, opacity=1.0, mode=Blend.NORMAL)` | A `Pattern`, a small picture that is repeated, over the layer |

What an effect is given can be read and changed in its fields of the same names, and four more:
`color`, as three numbers from 0 to 1, `reach`, for how much of a blurred glow is solid,
`is_cut`, `True` when a shadow is left out under the layer, which shows when `fill` is low, and
`visible`. The order in the list does not count: shadows lie lowest, then glows, then strokes, and
over the layer patterns, gradients, colours, satins, inner glows, inner shadows, strokes inside and
bevels, in this order. Of two of a kind the first covers.

The opacity of the layer counts for its effects too, its `fill` only for the layer: with
`layer.fill = 0.0` the effects are all that shows.

`Ramp.through(stops, shape=RampShape.LINEAR, *, angle=90.0, scale=1.0, offset=(0.0, 0.0),
smoothness=1.0, mix=RampMix.CLASSIC, is_reversed=False, middles=[], follows_layer=True)` makes the
colours that run into each other, from edge to edge of the layer, or of the whole picture where
`follows_layer` is `False`. Each stop is a place from 0 to 1 and a colour, which may be partly
clear. At an `angle` of 0 it runs to the right, at 90 up. The shapes are `LINEAR`, `RADIAL`,
`ANGLE`, once around the middle, `REFLECTED`, the same on both sides of it, and `DIAMOND`. With a
`smoothness` of 1 the colours go through the stops along one curve, and with 0 straight from each to
the next. `middles` has a number for each two neighbours: at which share of the way the colour is
half way, 0.5 when there are none. `mix` is Photoshop's "Method": `CLASSIC`, `PERCEPTUAL`, `LIGHT`,
which Photoshop calls "Linear", or `SMOOTH`, which has a curve of its own, whatever `smoothness` is.

`Pattern(tile, *, scale=1.0, angle=0.0, offset=(0.0, 0.0), follows_layer=True)` repeats the image
`tile` without a gap. `scale` is 0.01 to 100, and `angle` turns it in degrees against the clock. Its
first corner lies `offset` pixels right and down of the layer's, or of the picture's when it does
not follow the layer:

```python
from images import Image
from images.layers import Effect, Layer, Pattern, merge_layers


def main() -> Raises[None, ValueError]:
    tile = Image.new("RGB", (2, 1), "gold")
    tile.putpixel((1, 0), (139, 0, 0))
    flag = Layer(Image.new("RGB", (6, 2), "white"), at=(1, 0))
    for scale in [1.0, 2.0]:
        flag.effects = [Effect.pattern_overlay(Pattern(tile, scale=scale))]
        made = merge_layers([flag.copy()], (8, 2))
        print([made.getpixel((column, 0))[0] for column in range(8)])
```

```text
[0, 255, 139, 255, 139, 255, 139, 0]
[0, 255, 197, 139, 197, 255, 197, 0]
```

#### The contour of an effect

A shadow, a glow and a satin fade from strong to nothing. A `contour` is a curve that says how
strong they are on that way: from 0, where nothing is left, to 1, where they are solid.
`Contour.through(points, *, is_round=True)` makes one from pairs of how strong the effect was and
becomes, joined by a smooth curve or by straight lines. This one makes a ring of a glow:

```python
from images import Image
from images.layers import Blend, Contour, Effect, Layer, merge_layers


def main() -> Raises[None, ValueError]:
    even = Contour.through([(0.0, 0.0), (1.0, 1.0)])  # as without one
    ring = Contour.through([(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)], is_round=False)
    moon = Layer(Image.new("RGB", (4, 4), "white"), at=(8, 0))
    moon.in_numbers = True
    for contour in [even, ring]:
        moon.effects = [
            Effect.outer_glow("white", size=8.0, is_even=True, opacity=1.0, mode=Blend.NORMAL,
                              contour=contour.copy())
        ]
        made = merge_layers([moon.copy()], (12, 4))
        print([made.getpixel((column, 2))[3] for column in range(8)])
```

```text
[28, 57, 85, 113, 142, 170, 198, 227]
[57, 113, 170, 227, 227, 170, 113, 57]
```

#### A bevel

`Effect.bevel` makes a layer look raised, or pressed into the picture with `is_down`. Its edge is
slanted over `size` pixels: on the layer with `BevelStyle.INNER`, around it with `OUTER`, half on
each side with `EMBOSS`, and with `PILLOW` too, where the edge is pressed down like a seam. `depth`
is how steep it is, 1 being Photoshop's 100 %. The light comes from `angle`, and stands `altitude`
degrees above the horizon. The side towards it gets the colour `light` in `mode`, the other one
`shadow` in `shadow_mode`. `soften` blurs both over so many pixels. An edge is round, or an even
slope when `is_chiselled`, and a `contour` changes how it shines, as on metal.

```python
from images import Image
from images.layers import BevelStyle, Effect, Layer, merge_layers


def main() -> Raises[None, ValueError]:
    button = Layer(Image.new("RGB", (8, 8), "#808080"), at=(2, 2))
    button.in_numbers = True
    for style in [BevelStyle.INNER, BevelStyle.OUTER]:
        button.effects = [Effect.bevel(style, size=3.0, angle=90.0)]
        made = merge_layers([Layer(Image.new("RGB", (12, 12), "#808080")), button.copy()], (12, 12))
        print([made.getpixel((6, row))[0] for row in range(12)])
```

```text
[128, 128, 212, 192, 154, 128, 128, 99, 44, 32, 128, 128]
[192, 212, 128, 128, 128, 128, 128, 128, 128, 128, 32, 44]
```

What is on the settings of a bevel alone is in the field `edge` of the effect, a `Bevel`: `depth`,
`altitude`, `soften`, `shadow`, as three numbers, `shadow_opacity`, `shadow_mode`, `style`,
`is_down` and `is_chiselled`. The others, with `color` for the light, are fields of the effect.

An adjustment layer, a layer whose `composite` is `LAYER` or `INTERSECTION` and one with an older
mode of GIMP cannot have effects, which `merge_layers` says with a `ValueError`. A `.psd` file keeps
effects. GIMP has none, but its filter Drop Shadow draws a shadow, a glow and an outline too, so an
`.xcf` file holds [that in their place](#effects-in-an-xcf-file).

#### Effects in an XCF file

`save_layers` and `Editor.save` write a drop shadow, an outer glow and a stroke of one colour
outside the layer as GIMP's Drop Shadow, `gegl:dropshadow`, a filter that stays on the layer. GIMP
3 shows them, and changes them in its list of filters. Opened here again, with
[`images.gimp_filters`](image-gimp-filters.md), the layer has these filters and no effects.

A shadow looks the same to about one step of 255. A stroke does too, but at its corners, which are
rounded a little otherwise, and where the layer is half clear, where it is weaker. A glow falls off
in another way: by 2 to 13 steps in the mean where it shows, and by up to 65 in some pixels, around
a layer with sharp edges. **Around a layer with wide soft edges, such as a feathered one, it is
another glow**: 50 steps off in the mean and up to 200, most of all with `is_even`. So is one around
lines a few pixels thin, up to 110. Turn such a glow into pixels first, as the end of this section
says, when it has to look the same. A shadow in Multiply or a glow in Screen is written as Normal,
which is the same for black and for white; with a part of its colour more than an eighth from that
it is refused.

Where GIMP could not draw it, `save_layers` raises a `ValueError` that names the effect or the
layer: for an overlay, a satin, a bevel and what lies inside the layer, a stroke in the middle of
the edge, one of many colours, a contour, a shadow and a glow on the same layer or two of a kind,
one that grows by more than 100 pixels, and for any effect of a group, of a layer with a mask that
is on, with another mode than `NORMAL` or with `fill` below 1. A `.psd` file holds all of
these. Or turn the effect into pixels first: put the layer in a group of its own, and call
`merge_group()` of an [`Editor`](image-editing.md#groups).

## Locks and colour tags

People mark the layers of a large picture with colours, and lock those that are finished.
`layer.tag` is that colour, a `ColorTag`: `NONE`, `RED`, `ORANGE`, `YELLOW`, `GREEN`, `BLUE`,
`VIOLET`, `GRAY` or `BROWN`. `layer.locks` is a `Locks` of four, each `False` at first:

| Field of `Locks` | What should stay as it is | In GIMP | In Photoshop |
| --- | --- | --- | --- |
| `pixels` | The colours: no painting | Lock pixels | Lock image pixels |
| `place` | Where the layer lies: no moving | Lock position and size | Lock position |
| `alpha` | How solid each pixel is: a brush colours only what is there | Lock alpha | Lock transparent pixels |
| `visibility` | Whether it shows | Lock visibility | None |

Neither changes a pixel, and **nothing here obeys a lock**: a program that shows the layers to a
person asks `layer.locks` before it lets them paint or pull.

```python
from images import Image
from images.layers import ColorTag, Layer, Locks, open_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    layers = [Layer(Image.new("RGB", (60, 40), "navy"), name="Sky")]
    layers.append(Layer(Image.new("RGBA", (20, 20), "gold"), name="Moon"))
    layers[0].locks = Locks(pixels=True, place=True)
    layers[1].tag = ColorTag.YELLOW
    save_layers("night.psd", layers, (60, 40))
    for layer in open_layers("night.psd").layers:
        print(layer.name, layer.locks.pixels, layer.locks.place, layer.tag)
```

```text
Sky True True ColorTag.NONE
Moon False False ColorTag.YELLOW
```

The files of GIMP and Photoshop keep both. Photoshop has no brown, so that becomes orange in a
`.psd` file, and no lock of the visibility, so that is lost there. A layer that others are clipped
to is read as a group of them all, and both the layer and the group have its locks and its tag. The
Background of a Photoshop file, the lowest layer without an alpha, is always locked in its place and
its alpha there; that is not read as locks, so a lowest layer that is as solid as the whole picture
and has just these two loses them. An [`Editor`](image-editing.md#layers) keeps both through every
step, but layers that are merged lose them.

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
| `guides` | [Lines](#guides) to put things in line by |
| `size` | The width and the height |
| `mode` | The mode of an image that holds the picture without loss, such as `"LA"` for a grey one. `merge_layers` gives colours in any case; `convert(opened.mode)` changes that |
| `linked` | The pictures that [smart objects](#smart-objects) of a Photoshop file show, as bytes for `save_layers` |
| `left_out` | What else the file holds, in words, such as `the sample points`. Saving the layers again loses it |

A picture of more than `max_pixels`, 178,956,970 unless you say otherwise, raises `OSError` before
memory is taken for it, because a small file can claim to hold a very large picture.

Metadata and data that plug-ins attached to the picture are left out. So is the colour profile,
which [`profile_in`](image-profiles.md) reads. Something whose absence would make the picture look
wrong is an error instead: the modes Behind, Erase, Merge and Split. The message names the
layer, so that you can merge it in GIMP. What was pasted and still floated above a layer when the
file was saved becomes a layer of its own, as GIMP's To New Layer makes it one. It is an
error when it has a mode other than Normal, or floats above a mask, a channel or a layer that is
hidden, faded, masked, filtered, in another mode or locked against a change of its alpha: GIMP mixes
the two first. Names from before GIMP 2, which had one byte a letter, are read as Latin-1.
Layers with filters, which GIMP 3 marks with fx, are read by [`open_filtered`](image-gimp-filters.md) of `images.gimp_filters`.

### Data of plug-ins

A layer of GIMP can carry data that a plug-in attached to it, and belong to a chain of layers as in
GIMP 2. Neither changes a pixel. `layer.kept` holds both as the bytes that the file had,
`save_layers` and `Editor.save` write them into the next XCF file, and GIMP finds them there.
`other.kept = layer.kept.copy()` gives them to another layer. A chain is not written with
[filters](image-gimp-filters.md), since files that new have none. Layers that are merged lose both,
and so does a Photoshop file.

What is attached to the picture itself an [`Editor`](image-editing.md#files) keeps too, while
`open_layers` names it in `left_out`. A piece whose name says that it holds a camera's notes or a
caption (Exif, IPTC, XMP, metadata) never comes along: those go [their own way](#notes-and-caption),
where a program decides about them.

### The letters of a text

For a text layer, `layer.text` is a [`Text`](image-editing.md#texts) with its words, size, colour,
font and lines, laid `as_gimp`, and `layer.image` shows it as GIMP drew it. An
[`Editor`](image-editing.md#texts) writes the letters anew when something is changed. A size in
points becomes pixels by the resolution in the file.

The `font` is the name by which the file of the font is most often called, such as
`"DejaVuSans-Bold"`. It need not be installed to open the file, but to change the text: give
`text.font` another name then. GIMP before 3.0 writes names like `Sans`, which stand for a font that
the computer picks, and no file has.

A text in a box of a fixed size has that as its [`box`](image-editing.md#a-text-in-a-box), and its
lines break where they do in GIMP. The space between its letters is its `letter_spacing`. An outline
is its [`stroke`](image-editing.md#a-line-along-the-edges-of-letters). Letters with a size, a
colour, a font or a line of their own, bold and italic ones too, are its
[`parts`](image-editing.md#letters-that-look-different). Some texts have more to them than a `Text`
can say: small raised letters that GIMP's markup calls `<sup>` or `<sub>`, an indent, lines that go
down, or an outline with dashes or a pattern. Those stay pixels, `text` is `None`, and `left_out`
names the layer. So do texts that a person painted on. One with [filters](image-gimp-filters.md) is
a text that [keeps them](image-editing.md#a-text-with-filters).

`save_layers` and `Editor.save` write the letters back with the pixels, so that GIMP 3 opens the
layer as a text. When its words change there, GIMP draws it anew in the font of that name, or in one
it picks when there is none; for the font that is part of Baryon it takes DejaVu Sans. Lines of a
text that is not `as_gimp` can then lie a little closer or wider. A layer is as large as the box of
its text, so a box of more than 178,956,970 pixels, the most that `open` takes, raises `ValueError`.
GIMP counts the size of a part in points, so a file with one says how many pixels are an inch: the
`dpi` that is given, or 72.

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

Their numbers are rounded to the depth of the file, 1 part in 255 for 8 bits.
So are the [masks](#a-layer) of layers: where a mask lets little of a dark layer through, a colour can
change by up to 8 of 255 after saving and opening. The colour that GIMP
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

`guides` keeps the lines that GIMP and Photoshop pull out of their rulers. In a Photoshop file one
can lie between two pixels: it is read as the nearer edge of its pixel. `Guides(columns, rows)`
holds the columns of the upright ones and the rows of the level ones, counted from the left and the
upper edge of the picture, so that `[0, 40]` are the two edges of one 40 wide. One outside of the
picture is a `ValueError`.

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

### Notes and caption

`exif` puts the [notes of a camera](image-exif.md) into the file and `xmp` a
[caption](image-captions.md), as `Image.save` does. `exif_in` and `caption_in` read them again, from
files that GIMP 2.8 and later or Photoshop saved too:

```python
from images import Image
from images.captions import Caption, caption_in
from images.layers import Layer, save_layers


def main() -> Raises[None, OSError | ValueError]:
    layers = [Layer(Image.new("RGB", (40, 30), "#8899aa"), name="Sky")]
    caption = Caption(title="Morning fog", creators=["Ada Example"])
    for name in ["fog.xcf", "fog.psd"]:
        save_layers(name, layers, (40, 30), xmp=caption.to_xmp())
        found = caption_in(name)
        if found is not None:
            print(name, found.title, found.creators)
```

It prints:

```text
fog.xcf Morning fog ['Ada Example']
fog.psd Morning fog ['Ada Example']
```

`dpi=(300.0, 300.0)` says how many pixels are an [inch in print](image-printing.md).

The notes go in as you hand them over, the place where a photograph was taken too: `without_place`
takes it out. `open_layers` reads neither, and names them in `left_out`. GIMP keeps the notes by
their names in a text of its own. The form was read off files that GIMP 3.2.2 saved, and GIMP finds
every note and field in a file that is written here. Of a note without a name in the Exif standard
only GIMP reads what is written, by its number. GIMP 3.2.2 itself loses three when it opens a
photograph: `UserComment`, `GPSProcessingMethod` and `GPSAreaInformation`.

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
nothing that changes the look, but for the edges of some texts and outlines. Set `in_numbers` to
`True` on each of your own layers, the groups too, to see before saving what Photoshop will make of
them. In a file of 32-bit floats Photoshop mixes light, and so does this.

| In the file | In `Layer` |
| --- | --- |
| Layers, groups, opacity, hidden layers, names | The same. A file holds opacity in steps of 1/255. The fill opacity is `fill` |
| 28 blend modes and Pass Through | The mode with the same formula. Hue, Saturation, Color and Luminosity are `LCH_HUE`, `LCH_CHROMA`, `LCH_COLOR` and `LCH_LIGHTNESS`, Lighter Color and Darker Color `LUMA_LIGHTEN` and `LUMA_DARKEN`, Linear Dodge `ADDITION`. `DISSOLVE` leaves out as many pixels as Photoshop does, but not the same ones, and the soft edge of a shape becomes grain too |
| A layer mask, an outline as a mask, or both, each with its density and its soft edge | `mask`, as it shows, with everything outside the layer cut off |
| A clipping mask, layers clipped to the one below | A group of that layer and the clipped ones, which have `composite=Composite.BACKDROP`. Such a group is written as a clipping mask again |
| The same on a group that passes through, or with "Blend Clipped Layers as Group" off | A group with `pass_through`, which lets the clipped layers mix with what lies below too. Its mask, or that of a group named `clipped` in it, says where they show |
| The [adjustment layers](#adjustment-layers) of the thirteen kinds above | `adjustment` |
| Knockout, shallow or deep, but of a clipped layer | [`knockout`](#knockout) |
| Locks of a layer or a group, and its colour | [`locks` and `tag`](#locks-and-colour-tags) |
| An artboard | A group with a `mask` where a layer goes on beyond its edges, and its background as the lowest layer in it, called `Artboard Background` |
| Shadows and glows outside and inside, satins, bevels, strokes, colour, gradient and pattern overlays | [`effects`](#layer-effects) |
| A text with one font, size and colour, at a point or in a box | [`text`](#the-texts-of-a-photoshop-file), beside its pixels |
| A smart object, without filters of its own | [`smart`](#smart-objects), beside its pixels |
| Alpha channels and paths | `channels` and `paths` |
| 8, 16 and 32 bits; RGB, grey, a palette, bitmap, duotone | Images of 8 or 16 bits or floats, in colour or grey |

Kept as pixels, and named in `left_out`: other texts, some shapes and fills, and smart objects whose
picture is not in the file or that have filters of their own. Shapes and fills are drawn where the
file has no pixels of them, as in 32 bits. Left out, and named there too: gradients of noise in an
effect, the noise of a shadow or a glow, the texture of a bevel and its contour across the edge, and
a bevel of a stroke; the channels that a layer leaves alone; a range of colours to blend in, the
other adjustment layers, which are Vibrance, Color Balance, Photo Filter, a Color Lookup whose table
is not of RGB, a gradient map of noise or of inks, curves drawn by hand and any in a file of 32
bits. The fill opacity is named for a group that passes through, the effects of a group that goes on
beside the picture, or of a fill whose shadow falls in from further away than the picture is large,
and the line of a shape that others are clipped to, which Photoshop draws over them. Whatever
changes how the picture looks says so in `left_out`. The edges of a text agree when it was saved
with the usual [gamma](#the-gamma-of-a-layer), and can be up to 40 of 255 away otherwise, and so can
those of an outline that has a soft mask or, in 32 bits, of any shape. An adjustment is within 6 of
255 but in a few pixels: those that Threshold or Posterize puts on the other side of a step, those
at a steep place of a curve, and nearly grey ones whose saturation is raised far. A gradient of the
method "Smooth" is mostly within 3 of 255, and up to 23 away just in front of two stops at one
place. A turned pattern, whose pixels Photoshop mixes in a way of its own, is named. CMYK, Lab and
multichannel pictures raise an `OSError`; change them to RGB in Photoshop first.

A shape or a fill layer has its pixels and, as `shape` of the layer, what they were drawn from,
which an [`Editor`](image-editing.md#shapes) can change: one colour, a gradient or a pattern, inside
of paths that join, with a line of one solid colour along the edge or without. Drawn anew it is
within 27 of 255 of Photoshop's pixels and mostly within 11, but can be 72 away on the edge of a
line much thinner than a pixel or one that begins between two pixels. Only pixels, and named in
`left_out`, are shapes of which one path takes away from another, those with a soft edge, a dashed
line or one that is half clear, gradients under a painted mask, and all in a file of 32 bits.
`save_layers` writes the pixels alone.

A Photoshop file often says how a layer is drawn and does not hold its pixels: a fill of one colour,
an outline, a soft mask, an artboard. A file of a few hundred bytes can ask for hundreds of those,
each as large as the picture. `open_layers` makes at most as many bytes of them as `max_pixels`
pixels of four channels take in the depth of the file, and 1032 more for each byte of the file,
then raises an `OSError`; give a larger `max_pixels` for a file you trust. A fill whose settings
cannot be, such as a gradient without colours or a pattern of size 0, is left out and named in
`left_out`, and so are the effects of a layer that has more than 100. A layer more than 1e9 pixels
away is an `OSError`.

A layer in Hue, Saturation, Color, Luminosity, Lighter Color or Darker Color looks different once it
is saved in an [XCF file](#saving-an-xcf-file). A file whose layers are all left out opens as an
empty list, and a `.psd` file saved from that shows white.

Every file also gets the flat picture that programs without layers show. `ValueError` says which
layer Photoshop has no room for: one of the modes `HSV_HUE`, `HSV_SATURATION`, `HSV_VALUE`,
`HSL_COLOR`, `GRAIN_EXTRACT` and `GRAIN_MERGE`, of an effect too, two outer glows, inner glows or
satins or bevels on one layer, a glow whose ramp does not mix as `CLASSIC`, or the ways to
composite `LAYER`, `INTERSECTION` and, outside a clipping mask, `BACKDROP`.

### Smart objects

A smart object is a layer that shows a whole picture placed in the file: made small, that picture
still has all its pixels, and Photoshop can make the layer large again without loss. Here the layer
shows the pixels that Photoshop made of it, and `layer.smart` says which picture it is. The pictures
themselves are in `linked` of what `open_layers` gives, once each, though many layers may show one.
Hand them to `save_layers`, and the file has its smart objects back:

```python
import sys

from images.layers import open_layers, save_layers


def main() -> Raises[None, OSError | ValueError]:
    for path in sys.argv[1:]:  # such as poster.psd
        opened = open_layers(path)
        for i in range(len(opened.layers)):
            if opened.layers[i].smart is not None:
                left, top = opened.layers[i].at
                opened.layers[i].at = (left + 20, top)  # its corners go along
        save_layers("moved.psd", opened.layers, opened.size, linked=opened.linked)
```

An [`Editor`](image-editing.md#files) does this by itself. Moving, scaling, turning, slanting and
mirroring a layer or the whole picture moves the four corners of the smart object, and whatever else
changes its pixels, such as a brush, a filter or a change of perspective, ends it: Photoshop would
make the pixels anew from the placed picture, and the change would be gone. A layer that you change
by hand needs `layer.smart = None` for the same reason.

- What the file says of a layer and of its picture is written byte for byte as it was, but for the
  corners. A picture that no layer shows any more is not written.
- **The placed picture is whole.** What `crop` cuts off is still in it, and so are its own notes,
  such as the place where a photograph was taken. Save without `linked`, or from an `Editor` with
  `notes=False`, for a file that only has the pixels.
- A picture that stays in a file of its own is found by the name of that file, which is written as
  it was too.
- An `.xcf` file gets the pixels alone: GIMP has nothing like it in the files written here.

`opened.placed_file(layer)` gives the file inside, a `PlacedFile` with a `name`, its bytes in `data`
and `image()`, the picture in it, or `None` for a layer that shows none. `replace_placed(old, new)`
puts another in its place, in all layers that show the same one, and draws them anew:

```python
import sys

from images.filters import gaussian_blur
from images.layers import PlacedFile, open_layers, save_layers


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    for path in sys.argv[1:]:  # such as poster.psd
        opened = open_layers(path)
        logo = opened.placed_file(opened.layers[-1])
        if logo is not None:
            print(logo.name, logo.image().size)
            soft = PlacedFile.of("soft.png", gaussian_blur(logo.image(), 3.0))
            opened.replace_placed(logo, soft)
            save_layers("changed.psd", opened.layers, opened.size, linked=opened.linked)
```

In an `Editor`, `placed_file()` gives the file of the chosen layer, or `None`, and
`replace_placed(file)` puts another in as one step, which `undo` takes back.

| What | What becomes of it |
| --- | --- |
| A file | A PNG, JPEG, PSD or PSB file. `PlacedFile.of(name, image)` makes a PNG file of an image |
| A picture of the same size | It goes to the four corners where the old one was, turned or in perspective too |
| A picture of another size | It keeps the scale, the turn and the middle, so it covers more or less of the picture. Only pixels count: Photoshop may also go by how many the file says are an inch |
| The mask, the effects and the look of a layer | They stay. The mask goes on outside of the old picture as it is at its edge |
| Colours | Turned from the profile of the file put in, or sRGB, into the `profile` given to `replace_placed`, or sRGB. An `Editor` takes its own |

The pixels are made from all of the placed picture, with the rule of
[`resample`](image-transforms.md). Where a picture lies at its full size they are the same as
Photoshop's; where it is made small, soft edges differ a little. Photoshop draws the layer itself
once somebody changes it there.

A `ValueError` says what cannot be done, and nothing changes then: a picture that stays in a file of
its own, whose name the message has; one that is bent in Photoshop; and in an `Editor`, a layer with
filters.

### The texts of a Photoshop file

A text layer keeps the pixels that Photoshop made of its letters, so a file looks the same with or
without its fonts. `layer.text` is the [`Text`](image-editing.md#texts) that it says, and an
[`Editor`](image-editing.md#texts) writes the letters anew when something about it is changed:

```python
import sys

from images.editing import Editor


def main() -> Raises[None, OSError | ValueError]:
    for path in sys.argv[1:]:  # such as poster.psd
        editor = Editor.open(path)
        for i in range(len(editor.layers)):
            editor.choose(i)
            text = editor.text()
            if text is not None:
                text.text = text.text.replace("2026", "2027")
                text.font = "DejaVuSans-Bold"
                editor.change_text(text)
        editor.save(path.replace(".psd", ".xcf"))
```

The first line begins where Photoshop's does, lines keep their distance, and the space between
letters is `letter_spacing`. With a font of the same measures the letters lie within 2 pixels of
Photoshop's. `text.font` is the name that the file has, such as `ArialMT`, which is not always that
of the font's file: set another when `change_text` raises an `OSError`. Letters under "All Caps"
become capitals, and those with a font, a size or a colour of their own are
[`parts`](image-editing.md#letters-that-look-different) of the text. One that is turned, slanted or
stretched has that as its [`matrix`](image-editing.md#a-text-that-is-turned).

All of 306 texts in files that came with free programs are read. Others stay pixels, `text` is
`None`, and `left_out` names the layer: those that are bent, indented, downwards, in
a made up bold or along a path, and those where some letters stand higher than the others, or
letters or lines lie further apart. So do the texts of a file of 32 bits. Where lines end can differ
from Photoshop's once a text in a box is changed, since words are not hyphenated here.

`save_layers` writes a text into an [XCF file](#the-letters-of-a-text) as one that GIMP can change,
and into a `.psd` file as pixels.

## Errors

| What went wrong | Error |
| --- | --- |
| An opacity or a fill outside 0 to 1, a mask of another size than its layer, a channel of another size than the picture, a place of a path past 1e9 pixels, a size that is not positive | `ValueError` |
| A side longer than 524288 pixels in an XCF file, 30000 in a `.psd` and 300000 in a `.psb` file, in `save_layers` | `ValueError` |
| A setting of an `Adjustment`, an `Effect` or a `Ramp` out of its range, or an adjustment layer or an [effect that GIMP does not draw](#effects-in-an-xcf-file) in an XCF file | `ValueError` |
| A layer that a [Photoshop file](#photoshop-files) has no room for | `ValueError`, which names it |
| A file that cannot be read or written | `OSError` |
| A file that is not XCF, PSD or PSB, is damaged, or holds something that cannot be left out | `OSError`, which says what |

## Cost

On 4 cores, three layers of 24 million 8-bit pixels, one of them in a group, are put together in
0.4 seconds, saved in 1.9 and opened in 1.4. The layers are copied for it. When one of them is
grey or has an older mode it takes 0.7 seconds, and 16 bytes a pixel and as much again for each
group inside another. An `.xcf` file of GIMP 2.8 with 11 layers of a million pixels opens in an
`Editor` in 0.3 seconds, and takes 0.5 on one core.

Colour layers without a group or an older mode are not copied. Two of that size with 8 bits for a
colour take 0.1 seconds, 0.2 when the upper one is half clear, and 0.2 in the mode `SCREEN`. Half
clear ones take 0.7 seconds with 16 bits and 1.4 with floats. The pixels are the same.

The same three layers as a Photoshop file, whose numbers are mixed, are put together in 0.4 seconds,
saved in 2.4 and opened in 0.4. An `Editor` opens that file in 0.9 seconds, and takes 0.4 after a
change that the whole picture shows, such as another opacity.

An adjustment over a layer of 12 million pixels takes 0.01 to 0.1 seconds more where numbers are
mixed, and 0.3 to 0.5 where light is.

A layer with effects is mixed one pixel at a time. For one of 12 million pixels a shadow, a stroke,
a colour or a gradient takes 0.2 to 0.5 seconds, and four of them together 0.6. The size of a shadow
does not count.
