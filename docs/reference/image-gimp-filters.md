# Filters in GIMP's files

`images.gimp_filters` opens `.xcf` files in which GIMP 3 keeps filters on layers, and uses those
filters by GIMP's own names. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is, and a later release may
change its names and forms.

When a person uses a filter in GIMP 3, the pixels of the layer stay as they were. The file holds
those pixels and the filter's settings, and GIMP works out the rest each time it opens the file. So
a program that only reads the pixels shows another picture.
[`open_layers`](image-layers.md#opening-an-xcf-file) and [`Editor.open`](image-editing.md#files)
refuse such a file. These open it:

| Name | What it does |
| --- | --- |
| [`open_filtered(path, max_pixels=178956970)`](#opening-a-file) | What `open_layers` gives, with the filters used |
| [`open_editor(path)`](#opening-a-file) | What `Editor.open` gives, with the filters used and still there to change |
| [`use_filters(editor, filters, same_step=False)`](#opening-a-file) | Puts filters on the chosen layer of an editor |
| [`with_filters(image, filters)`](#a-filter-by-its-name) | A picture after some filters |
| [`settings_of(name)`](#a-filter-by-its-name) | The names of a filter's settings, each with its usual numbers |
| `LayerFilter(name, settings, visible=True)` | One filter, the same as [in `images.editing`](image-editing.md#filters-that-stay) |

They are a module of their own because a program that imports it holds the code of every filter in
the [table](#the-filters). That takes a few seconds more to compile, and other programs do not pay
for it.

## Opening a file

`open_filtered("card.xcf")` gives a `LayeredImage`. The `image` of a layer with filters is what they
make of it, so `merge_layers(picture.layers, picture.size)` is what GIMP shows. `layer.filtered` is
a list of one entry with the `filters`, the pixels `before` them, and where those lie in `image`,
`at`. It is
empty for a layer without filters. A blur makes a layer larger than its pixels, where GIMP does so
too.

`open_editor("card.xcf")` gives an [`Editor`](image-editing.md). `editor.filters()` are those of the
chosen layer. Change the list and hand it to `use_filters(editor, filters)`, which is one step for
`undo`. `editor.change_filters` with a picture of your own does the same for filters that are not in
the table. A layer in a file can be smaller than the picture, and a layer can reach past it.
`use_filters` lets the filters see all of it as it is, with its own edges, as GIMP does. So a blur
also brings in what lies outside of the picture, and the saved file looks the same when it is
opened.

An `OSError` with the names of the layer and the filter says when the picture would look wrong: a
filter that is not in the table, one with a blend mode or an
opacity of its own, and filters on a group. Merge those in GIMP. A filter that is turned off is kept
whatever its opacity.

A filter that was used on a selection has that as its `mask`, and changes that part alone. Such a
blur does not make its layer larger, as in GIMP. In `picture.layers` the mask is as large as
`before`, and in `editor.filters()` as large as the picture. `with_filters` and `use_filters` follow
it. GIMP takes a mask that is 0 everywhere for none, so a file holds such a filter as turned off.

A blur that reaches far takes memory for all the pixels it reaches. One that would need a picture of
more than an eighth of `max_pixels`, and more than twice as large as its layer, six times for a
Gaussian blur, is an error too, and so are blurs by which the layers grow by more than `max_pixels`
in all. `with_filters` and `use_filters` take 178956970 for it.

`gegl:gaussian-blur`, `gegl:box-blur`, `gegl:motion-blur-linear` and `gegl:dropshadow` work only on
the part around the pixels that are not 0, when that is less than half of the picture and its
samples have 8 or 16 bits. A shadow under a title costs no more on a large picture than on a small
one but for the copies: 0.03 to 0.04 s for 3000 x 2250 pixels on 4 cores.

## Saving a file

[`save_layers`](image-layers.md) and [`Editor.save`](image-editing.md#files) write the filters into
an `.xcf` file, with the pixels before them, when GIMP knows each filter of the layer: by a name of
the [table](#the-filters) and with all its settings. No import of `images.gimp_filters` is needed
for that. GIMP 3 then shows and changes them, and such a file is for GIMP 3 alone. A layer with any
other filter, such as `LayerFilter("Vignette")` for one of your own, is saved as what its filters
made of it, and so are all layers in a file of Photoshop.

Only the number of settings is looked at, so one that the filter refuses, such as a radius below 0,
goes into the file, and `open_editor` then refuses the file. Put filters on with
[`use_filters`](#opening-a-file), which tries them first.

GIMP 3.2.2 shows for each filter of a file saved here what it shows for its own file.

A shadow, a glow or an outline made with
[`change_effects`](image-editing.md#layer-effects) is written as `gegl:dropshadow` too, as
[effects in an XCF file](image-layers.md#effects-in-an-xcf-file) says.

## A filter by its name

`with_filters` needs no file. Every setting of the filter has to be there, in the order of the
table:

```python
from images import Image
from images.gimp_filters import LayerFilter, with_filters


def main() -> Raises[None, ValueError]:
    paper = Image.new("RGB", (4, 3), (200, 100, 50))
    filters = [LayerFilter("gegl:sepia", [1.0, 1.0]), LayerFilter("gegl:invert-gamma")]
    print(with_filters(paper, filters).getpixel((0, 0)))
    filters[1].visible = False
    print(with_filters(paper, filters).getpixel((0, 0)))
```

```text
[90, 108, 141, 255]
[165, 147, 114, 255]
```

`settings_of("gegl:sepia")` is `[("scale", [1.0]), ("srgb", [1.0])]`: what to start from.

The result has an alpha, and is as large as the picture given: what a blur moves past its edges is
cut off.

## The filters

GIMP's menus call a filter by another name than its files do. A yes or no is 1 or 0, a choice is
counted from 0 in the order of GIMP's list, an angle is in degrees, and a colour is four numbers
from 0 to 1: red, green and blue in sRGB, and alpha.

| Name in the file | In GIMP's menus | Settings |
| --- | --- | --- |
| `gegl:gaussian-blur` | Gaussian Blur | Sizes across and down; way: 0 chosen by the size, 1 exact, 2 fast; past the edges: 0 clear, 1 the nearest pixels; cut at the edges |
| `gegl:box-blur` | Box Blur | Radius |
| `gegl:motion-blur-linear` | Linear Motion Blur | Length, angle |
| `gegl:median-blur` | Median Blur | Shape: 0 square, 1 circle, 2 diamond; radius; percentile, and that of the alpha, 0 to 100; past the edges: 1; high precision |
| `gegl:mean-curvature-blur` | Mean Curvature Blur | Steps |
| `gegl:pixelize` | Pixelize | Shape: 0 diamond, 1 round, 2 square; width, height; start across and down; share of each block across and down; background colour |
| `gegl:unsharp-mask` | Sharpen (Unsharp Mask) | Radius, amount, threshold |
| `gegl:high-pass` | High Pass | Size, contrast |
| `gegl:difference-of-gaussians` | Difference of Gaussians | Two sizes |
| `gegl:edge` | Edge | Way: 0 Sobel, 1 Prewitt, 2 gradient, 3 Roberts, 4 differential, 5 Laplace; amount; past the edges: 0 clear, 1 the nearest pixels, 2 the picture again, 3 black, 4 white |
| `gegl:edge-sobel` | Sobel | Across, down, keep the sign |
| `gegl:edge-laplace` | Laplace | None |
| `gegl:local-threshold` | Local Threshold | Radius; smoothing: 1; low, high |
| `gimp:levels` | Levels | Samples: 0 as light, 2 as sRGB numbers; cut the input, cut the output; then for all channels, red, green, blue and alpha: low input, high input, gamma, low output, high output |
| `gimp:curves` | Curves | Samples, as for Levels; then for the same five: how many points, and two numbers for each |
| `gimp:hue-saturation` | Hue-Saturation | Hue, saturation and lightness, each -1 to 1, for all hues, reds, yellows, greens, cyans, blues and magentas; overlap |
| `gimp:colorize` | Colorize | Hue, 0 to 1; saturation; lightness, -1 to 1; the same as a colour, which is not used |
| `gimp:threshold` | Threshold | By: 0 value, 1 red, 2 green, 3 blue, 5 luminance; low, high |
| `gimp:posterize` | Posterize | Levels |
| `gimp:desaturate` | Desaturate | By: 0 lightness, 1 luma, 2 average, 3 luminance, 4 value |
| `gegl:exposure` | Exposure | Black level, stops |
| `gegl:saturation` | Saturation | Scale; colour space: 0 |
| `gegl:sepia` | Sepia | Strength; on sRGB numbers |
| `gegl:channel-mixer` | Channel Mixer | Keep the luminosity; then for red, green and blue the shares of red, green and blue |
| `gegl:mono-mixer` | Mono Mixer | Keep the luminosity; the shares of red, green and blue |
| `gegl:color-temperature` | Color Temperature | The original and the intended temperature in kelvins |
| `gegl:hue-chroma` | Hue-Chroma | Hue, chroma, lightness |
| `gegl:color-to-alpha` | Color to Alpha | Colour, transparency threshold, opacity threshold |
| `gegl:stretch-contrast` | Stretch Contrast | Keep the colours, on sRGB numbers |
| `gegl:stretch-contrast-hsv` | Stretch Contrast HSV | None |
| `gegl:color-enhance` | Color Enhance | None |
| `gegl:rgb-clip` | RGB Clip | Cut the low end, its limit, cut the high end, its limit |
| `gegl:alien-map` | Alien Map | Colour model: 0 RGB, 1 HSL; for its three channels how often each goes up and down, then where it starts in degrees, then which stay as they are |
| `gegl:dropshadow` | Drop Shadow | Across, down, blur radius; shape: 0 square, 1 circle, 2 diamond; grow radius, -100 to 100; colour; opacity |
| `gegl:convolution-matrix` | Convolution Matrix | The 25 weights a1 to e5, the letter being the column; divisor, offset; whether red, green, blue and alpha change; choose the divisor itself; colours count by their alpha; past the edges: as for Edge |
| `gegl:distance-transform` | Distance Map | Measured: 0 in a straight line, 1 across and down, 2 by the longer of the two; past the edges: 0 light, 1 dark; low and high threshold; how many maps to take the mean of; normalize |
| `gegl:image-gradient` | Image Gradient | What to show: 0 how steep, 1 which way, 2 both, which GIMP shows as 0 |
| `gegl:normal-map` | Normal Map | Scale; the channel for across and that for down: 0 red, 1 green, 2 blue; flip each; Z over its whole range; tileable |
| `gegl:invert-gamma`, `gegl:invert-linear`, `gegl:value-invert` | Invert, Linear Invert, Value Invert | None |

Each was compared with the picture that GIMP 3.2.2 shows for a file of its own, in 16 bits: they
agree within 0.0016 on a scale of 1, less than half a step of 8 bits. These are known to differ:

- The fast Gaussian, of a size of 1 and more, strays in GIMP near the edges of the layer. So do
  Unsharp Mask, High Pass, Local Threshold and Drop Shadow with such a size.
- Median Blur without high precision rounds the samples in GIMP, and here it does not. In a picture
  of 16 bits a few pixels took their neighbour's value, 0.08 away.
- Sobel is shown by GIMP 3.2.2 one pixel too far to the right and down. Here it lies where the layer
  does.
- Curves moves each point to one of 256 places in GIMP, by up to 0.002, and here it does not.

Brightness-Contrast and Color Balance are refused although [`images.filters`](image-colors.md) has
both, because ours work by a rule of their own and would show another picture. So are the noises,
which GIMP makes with its own dice, and Long Shadow, Antialias and Simple Linear Iterative
Clustering, whose pictures from [`images.filters`](image-filters.md) differ from GIMP's.
