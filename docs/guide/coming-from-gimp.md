# Coming from GIMP

If you know where something is in GIMP's menus, this page tells you what to write in a program
instead, and what is not here. The image library is no editor: it has no window, no brush in the
hand and no undo. In return, a program does to a thousand pictures what a menu does to one. The
library is a **preview**, which [1.0.0 does not promise](../reference/README.md#what-100-promises)
to keep as it is: a later release may change its names and forms.

## A first program

Say you brighten a dark photograph with Colors > Levels, but only the dark ground, and then sharpen
it with Filters > Enhance > Sharpen. This program draws a small sunset in place of the photograph.

File `sunset/main.byn`:

```python
from images import Image
from images.filters import levels, unsharp_mask
from images.selections import Selection


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    photo = Image.fromarray(Array.fill((40, 60, 3), u8(180)))
    photo.rectangle((0, 25, 59, 39), fill="#203010")
    photo.save("sunset.png")

    photo = Image.open("sunset.png").convert("RGB;16")
    ground = Selection.by_color(photo, "#203010")
    photo = ground.apply(photo, levels(photo, gamma=1.8))
    photo = unsharp_mask(photo, radius=1.5, amount=0.6)
    photo.convert("RGB").save("done.png")

    before, after = Image.open("sunset.png").to_array(u8), Image.open("done.png").to_array(u8)
    print("sky   ", before[5, 30, :], after[5, 30, :])
    print("ground", before[35, 30, :], after[35, 30, :])
```

```text
$ baryon run sunset
sky    [180 180 180] [180 180 180]
ground [32 48 16] [ 80 101  55]
```

To treat a folder of pictures, put the steps in a function and call it for each name.

## What works differently

- **You always get a new picture.** `levels(photo)` leaves `photo` as it was. That takes the place
  of undo, and of filters that can be edited later: change a number and run the program again. Only
  drawing and `paste` change the picture they are called on, as in Pillow.
- **Layers are a list.** `with_layer` lays one picture on another at once. To move, fade or hide
  them until the end, keep a list of `Layer` values and call `merge_layers`.
- **Settings are shares of 1, not steps of 255.** A level of 128 is written 0.5, at any precision.
- **Precision belongs to the picture.** `convert("RGB;16")` is Image > Encoding > 16 bit integer,
  and `convert("RGB;F")` is 32 bit floating point. Do it first when several filters follow each
  other.
- **A selection is a value**, with a name and as many as you like. `ground.apply(photo, changed)`
  takes the ground from `changed` and the rest from `photo`.
- **Many filters give GIMP's result.** They are compared with what GIMP 3.2.2 makes, and most agree
  within 0.00001 on a scale of 1. The mark ≠ in the tables stands where ours works by another method
  or has not been compared, so the same settings can give another picture. Each reference page says
  how.

## File and Edit

All of these are in [`images`](../reference/images.md).

| GIMP | Write |
| --- | --- |
| Open | `Image.open("a.png")`: PNG, JPEG, TIFF, GIF, BMP, PNM, TGA, QOI, ICO, PCX, DDS and others |
| Export As | `image.save("b.jpg", quality=90)`, by the extension; `Image.save_all` for an animated GIF |
| Open, Save an XCF file | [`open_layers("a.xcf")`, `save_layers("b.xcf", layers, size)`](../reference/image-layers.md) |
| New | `Image.fromarray(Array.fill((height, width, 3), u8(255)))` |
| Copy, Paste | `image.crop(box)`, `image.paste(other, place)` |
| Fill with FG Color | `image.rectangle(box, fill="red")` |

Not here: PSD, WebP and camera raw files, pattern fills, printing and the clipboard.

## Select

`Selection` is in [`images.selections`](../reference/image-selections.md).

| GIMP | Write |
| --- | --- |
| Rectangle, Rounded Rectangle, Ellipse, Free Select | `Selection.rectangle` with its `radius`, `Selection.ellipse`, `Selection.polygon` |
| Fuzzy Select, Select by Color | `Selection.region` ≠, `Selection.by_color` ≠ |
| Scissors, Foreground Select | `Selection.scissors` ≠, `Selection.foreground` ≠ |
| Add, Subtract, Intersect, Invert | `a \| b`, `a - b`, `a & b`, `~a` |
| Feather, Sharpen, Shrink, Grow | `feather` ≠, `sharpen` ≠, `shrink` ≠, `grow` ≠ |
| Border, Remove Holes | `border` ≠, `remove_holes` ≠ |
| Save to Channel, Channel to Selection | `selection.to_image()`, `Selection.from_image(image)`; `save_layers` keeps channels too |

Not here: Distort. Quick Mask and Float belong to an editor.

## Image and Layer

`with_layer` and the calls for a stack of layers are in `images.layers`, on the pages
[Image filters and layers](../reference/image-filters.md#laying-one-picture-on-another) and
[Image layers and GIMP files](../reference/image-layers.md).

| GIMP | Write |
| --- | --- |
| Mode > RGB, Grayscale | `image.convert("RGB")`, `image.convert("L")` |
| Mode > Indexed | `image.quantize(colors=256)` ≠, and `image.palette()` for its colours |
| Encoding | `image.convert("RGB;16")`, `image.convert("RGB;F")` |
| Scale Image, Scale Layer | `image.resize(size)`, or `image.thumbnail(size)` to fit into a size |
| Canvas Size, Crop to Selection | `image.crop(box)`, which may reach past the edges |
| Transform > Flip, Rotate 90° | `image.transpose(...)` |
| Transform > Arbitrary Rotation | `image.rotate(angle)` |
| Transform > Offset | `image.offset(across, down)` |
| Merge Down, layer modes, opacity | `with_layer(image, layer, Blend.SCREEN, opacity=0.4)` |
| New Layer, New Layer Group | `Layer(picture, at=(40, 60), name="Glow")`, `Layer.group(layers)` |
| Flatten Image, Merge Visible Layers | `merge_layers(layers, size)` |
| Layer mask | `with_layer(..., selection=mask)`, or `Layer(picture, mask=mask)` |
| Transparency > Add, Remove Alpha Channel | `image.convert("RGBA")`, `image.convert("RGB")` |
| Transparency > Color to Alpha | `color_to_alpha(image, "white")` |

Remove Alpha Channel in GIMP lays the picture on the background colour, and `convert("RGB")` only
drops the alpha. For the former, lay the picture on a plain one with `with_layer`.

Not here: colour profiles, the blend mode Dissolve, filters that stay editable on a layer, Zealous
Crop, Threshold Alpha and Semi-Flatten.

## Colors

All are in `images.filters`, on the page [Image colours](../reference/image-colors.md).

| GIMP | Write |
| --- | --- |
| Color Balance, Color Temperature | `color_balance` ≠, `color_temperature` ≠ |
| Hue-Chroma, Hue-Saturation, Saturation | `hue_chroma`, `hue_saturation`, `saturation` |
| Exposure, Levels, Curves | `exposure`, `levels`, `curves` |
| Brightness-Contrast | `brightness_contrast` ≠ |
| Invert, Value Invert | `invert`, `value_invert` |
| Auto > Equalize, White Balance, Color Enhance | `equalize`, `white_balance` ≠, `color_enhance` |
| Auto > Stretch Contrast, Stretch Contrast HSV | `stretch_contrast`, `stretch_contrast_hsv` |
| Components > Channel Mixer, Mono Mixer | `channel_mixer`, `mono_mixer` |
| Components > Extract Component, Decompose, Compose | `image.getchannel("R")`, `decompose(image, Model.HSV)`, `compose(parts, Model.HSV)` |
| Desaturate, Sepia, Colorize | `desaturate`, `sepia`, `colorize` |
| Posterize, Threshold, Local Threshold | `posterize`, `threshold`, `local_threshold` |
| Map > Gradient Map, Palette Map | `gradient_map`, `palette_map` |
| Map > Rotate Colors, Sample Colorize | `rotate_colors` ≠, `match_colors` ≠ |
| Info > Histogram, Border Average | Work on the numbers of `image.to_array(f32)` |

Not here: Shadows-Highlights, Linear Invert, RGB Clip, Hot, Color to Gray, Dither, Tone Mapping, Map
> Alien Map and Color Exchange.

## Filters

[Blurs](../reference/image-blurs.md) and [detail, edges and noise](../reference/image-detail.md) are
in `images.filters` too.

| GIMP | Write |
| --- | --- |
| Blur > Gaussian, Selective Gaussian | `gaussian_blur`, `selective_blur` |
| Blur > Median, Mean Curvature | `median_blur`, `mean_curvature_blur` |
| Blur > Lens, Focus, Variable, Tileable | `lens_blur`, `focus_blur` ≠, `variable_blur` ≠, `tileable_blur` ≠ |
| Blur > Linear, Zoom, Circular Motion Blur | `motion_blur`, `zoom_blur` ≠, `circular_blur` ≠ |
| Blur > Pixelize | `pixelize` |
| Enhance > Sharpen (Unsharp Mask), High Pass | `unsharp_mask`, `high_pass` |
| Enhance > Noise Reduction, Wavelet-decompose | `noise_reduction` ≠, `wavelet_decompose` ≠ |
| Enhance > Symmetric Nearest Neighbor, Deinterlace | `symmetric_nearest_neighbor` ≠, `deinterlace` ≠ |
| Enhance > Despeckle | `median_blur` ≠, its plain form |
| Edge-Detect > Edge, Laplace | `edge` ≠, `laplace` ≠ |
| Edge-Detect > Sobel, Difference of Gaussians, Image Gradient | `sobel`, `difference_of_gaussians`, `image_gradient` |
| Generic > Convolution Matrix, Dilate, Erode | `convolve`, `dilate`, `erode` |
| Generic > Distance Map, Normal Map | `distance_map`, `normal_map` |
| Noise > RGB Noise, Hurl, Pick, Slur, Spread | `rgb_noise` ≠, `hurl` ≠, `pick` ≠, `slur` ≠, `spread` ≠ |

Not here: Red Eye Removal, Antialias, NL Filter, Neon, HSV Noise and CIE LCh Noise. The menus
Distorts, Light and Shadow, Map, Artistic, Decor, Combine, Web, Animation and Render are planned.

## Tools

| GIMP | Write |
| --- | --- |
| Pencil lines and shapes | `image.line`, `image.rectangle`, `image.ellipse` |
| Color Picker | `image.to_array(u8)[row, column, :]` |

Tools for the hand, such as brushes, Clone, Heal, Smudge, Cage and Warp, have no counterpart here.

## Where to go next

[Images](../reference/images.md) has every call of `Image` with its limits, and
[Image filters and layers](../reference/image-filters.md) what holds for all filters.
[Roadmap](../../ROADMAP.md) 4.8 lists what follows, and
[where each filter comes from](../../crates/driver/tests/fixtures/gimp/sources.md) names the paper,
standard or manual behind each.
