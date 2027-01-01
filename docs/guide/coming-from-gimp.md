# Coming from GIMP

If you know where something is in GIMP's menus, this page tells you what to write in a program
instead, and what is not here. A program does to a thousand pictures what a menu does to one. To
work on one picture by hand there is [an example editor with a window](#an-editor-with-a-window).
The library is a **preview**, which [1.0.0 does not
promise](../reference/README.md#what-100-promises) to keep as it is: a later release may change its
names and forms.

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
  of undo: change a number and run the program again. An [`Editor`](../reference/image-editing.md)
  has undo, and [layers that adjust colours](../reference/image-editing.md#adjustment-layers), and
  [filters that stay on a layer](../reference/image-editing.md#filters-that-stay), as GIMP's fx
  list. Only drawing, `paste`, `thumbnail` and `putalpha` change the picture they are called on, as
  in Pillow.
- **A layer is laid on at once.** `with_layer` gives the picture with another on top. For a stack to
  come back to, keep a list of `Layer` and call `merge_layers` on it.
- **Settings are shares of 1, not steps of 255.** A level of 128 is written 0.5, at any precision.
- **Precision belongs to the picture.** `convert("RGB;16")` is Image > Encoding > 16 bit integer,
  and `convert("RGB;F")` is 32 bit floating point. Do it first when several filters follow each
  other. For all layers of an `Editor` it is
  [`editor.convert("RGBA;16")`](../reference/image-editing.md#more-than-8-bits-for-a-colour).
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
| Open | `Image.open("a.png")`: PNG, JPEG, TIFF, GIF, WebP, BMP, PNM, TGA, QOI, ICO, PCX, DDS and others |
| Open and export an OpenEXR file | [`to_screen(Image.open("a.exr"))`, `to_light(image).save("b.exr")`](../reference/image-exr.md) of `images.exr` |
| Export As | `image.save("b.jpg", quality=90)`, or `b.webp`, by the extension; `Image.save_all` for an animated GIF or WebP file |
| New | `Image.fromarray(Array.fill((height, width, 3), u8(255)))` |
| Cut, Copy, Paste | `image.crop(box)`, `image.paste(other, place)`; with layers `editor.cut()`, `editor.copied()` and `editor.paste(cutout)` of an [`Editor`](../reference/image-editing.md#cut-copy-and-paste) |
| Open an XCF file whose layers have filters (fx) | [`open_filtered("a.xcf")`](../reference/image-gimp-filters.md) of `images.gimp_filters` |
| Open and save an XCF file | [`open_layers("a.xcf")`, `save_layers("b.xcf", layers, size)`](../reference/image-layers.md) |
| Open and save a Photoshop file | [`open_layers("a.psd")`, `save_layers("b.psd", layers, size)`](../reference/image-layers.md#photoshop-files) ≠ |
| Metadata: View Metadata | [`exif_in("a.jpg")`, `exif.tags()`; `image.save("b.jpg", exif=exif.without_place().data)`](../reference/image-exif.md) keeps the notes without the place. An XCF file is read and written too ≠ |
| Metadata: Edit Metadata | [`caption_in("a.jpg")`, `image.save("b.jpg", xmp=caption.to_xmp())`](../reference/image-captions.md): the title, author, copyright, keywords and place; an `Editor` [keeps them](../reference/image-captions.md#in-an-editor) ≠ |
| Color Management: Convert to Color Profile, Assign | [`profile_in("a.jpg")`, `profile.converted(image, other)`, `image.save("b.jpg", icc_profile=profile.data)`](../reference/image-profiles.md) ≠; an `Editor` [keeps the profile](../reference/image-editing.md#colours) and takes another by `assign_profile` |
| Color Management: Soft-Proof Profile, and View > Color Management: Proof Colors | [`Proof.from_bytes(data).shown(image)`](../reference/image-profiles.md#as-it-looks-in-print), with `intent`, `black_point`, `paper`, and `mark` for Mark Out Of Gamut Colors ≠; an `Editor` shows it while you work, by `assign_proof` |
| Image > Print Size | [`dpi_in("a.jpg")`, `image.save("b.jpg", dpi=(300.0, 300.0))`](../reference/image-printing.md), or `editor.dpi` of an `Editor`, which keeps it |
| Image > Guides | [`editor.put_guides(Guides([50], [20]))`](../reference/image-editing.md#guides) of an `Editor` |
| Move tool, on a layer | `editor.move_layer((right, down))` of an [`Editor`](../reference/image-editing.md#moving-a-layer) |
| Undo, Redo | `editor.undo()`, `editor.redo()` of an [`Editor`](../reference/image-editing.md), which holds a picture in layers |
| The Layers list, and Undo History | `editor.thumbnail(layer, size)`, `put_layer(at, depth)` and `rename_layer(name)`, and `editor.steps()` with `go_to_step(count)`, [for a window of your own](../reference/image-editing.md#a-list-of-layers-in-a-window) |
| Fill with FG Color | `image.rectangle(box, fill="red")`, or `fill(image, "red", selection)` |
| Fill with Pattern | `editor.fill(pattern)` of [an `Editor`](../reference/image-editing.md#a-part-of-the-picture), or [`fill(image, tiled(pattern, image.size), selection)`](../reference/image-fills.md) |

The clipboard belongs to a window:
[`window.copy_png` and `pasted_png`](../reference/window.md#the-clipboard), which the example photo
editor uses to exchange pictures with GIMP and other programs.

Not here: camera raw files, and printing.

## Select

`Selection` is in [`images.selections`](../reference/image-selections.md).

| GIMP | Write |
| --- | --- |
| Rectangle, Rounded Rectangle, Ellipse, Free Select | `Selection.rectangle` with its `radius`, `Selection.ellipse`, `Selection.polygon` |
| Fuzzy Select, Select by Color | `Selection.region` ≠, `Selection.by_color` ≠ |
| Scissors, Foreground Select | `Selection.scissors` ≠, `Selection.foreground` ≠ |
| Add, Subtract, Intersect, Invert | `a \| b`, `a - b`, `a & b`, `~a` |
| Feather, Sharpen, Shrink, Grow | `feather` ≠, `sharpen` ≠, `shrink` ≠, `grow` ≠ |
| Border, Remove Holes, Distort | `border` ≠, `remove_holes` ≠, `distort` ≠ |
| Save to Channel, Channel to Selection | `selection.to_image()`, `Selection.from_image(image)`; of an `Editor` [`put_channel(name, selection)`, `channels`](../reference/image-editing.md#kept-selections) |

Quick Mask and Float belong to an editor.

## Image and Layer

| GIMP | Write |
| --- | --- |
| Mode > RGB, Grayscale | `image.convert("RGB")`, `image.convert("L")` |
| Mode > Indexed | `image.quantize(colors=256)` ≠, and `image.palette()` for its colours |
| Encoding | `image.convert("RGB;16")`, `image.convert("RGB;F")` |
| Scale Image, Scale Layer | `image.resize(size)`, or `image.thumbnail(size)` to fit into a size |
| Canvas Size | `image.crop(box)`, which may reach past the edges |
| Crop to Selection | `image.crop(selection.bounds())` |
| Crop to Content, Zealous Crop | [`crop_to_content(image)`](../reference/image-filters.md#empty-edges), `crop_to_content(image, inside=True)` ≠ |
| Transform > Flip, Rotate 90° | `image.transpose(...)` |
| Transform > Arbitrary Rotation | `image.rotate(angle)`, or [`editor.rotate(angle)`](../reference/image-editing.md#straightening) of an `Editor`, which cuts the corners off |
| Transform > Offset | `image.offset(across, down)` |
| Merge Down, Flatten Image | [`editor.merge_down()`, `editor.flatten()`](../reference/image-editing.md#layers) of an `Editor` ≠ |
| Layer modes, opacity | [`with_layer(image, layer, Blend.SCREEN, opacity=0.4)`](../reference/image-filters.md#laying-one-picture-on-another) |
| Layer mask | `with_layer(..., selection=mask)`; to paint on one, `editor.add_mask()` of an [`Editor`](../reference/image-editing.md#masks) |
| Layer groups, several layers | [`merge_layers([Layer(below), Layer(above, opacity=0.5)], size)`](../reference/image-layers.md); `editor.add_group(name)` of an [`Editor`](../reference/image-editing.md#groups) |
| Transparency > Add, Remove Alpha Channel | `image.convert("RGBA")`, `image.convert("RGB")` |
| Transparency > Color to Alpha | `color_to_alpha(image, "white")` |
| Transparency > Semi-Flatten, Threshold Alpha | `semi_flatten(image, "navy")`, `threshold_alpha(image, 0.5)` |

Remove Alpha Channel in GIMP lays the picture on the background colour, and `convert("RGB")` only
drops the alpha. For the former, lay the picture on a plain one with `with_layer`.

## Colors

All are in `images.filters`, on the page [Image colours](../reference/image-colors.md).

| GIMP | Write |
| --- | --- |
| Color Balance, Color Temperature | `color_balance` ≠, `color_temperature` ≠ |
| Hue-Chroma, Hue-Saturation, Saturation | `hue_chroma`, `hue_saturation`, `saturation` |
| Shadows-Highlights | [`shadows_highlights`](../reference/image-colors.md#photographs) ≠ |
| Exposure, Levels, Curves | `exposure`, `levels`, `curves`; `channel="B"` for one channel |
| Brightness-Contrast | `brightness_contrast` ≠ |
| Invert, Linear Invert, Value Invert | `invert`, `invert(image, as_light=True)`, `value_invert` |
| RGB Clip | `Image.fromarray(image.to_array(f32).clip(0.0, 1.0))` |
| Map > Color Exchange | `Selection.by_color(image, "#c02020").apply(image, other)` ≠, where `other` is a picture of the new colour |
| Auto > Equalize, White Balance, Color Enhance | `equalize`, `white_balance` ≠, `color_enhance` |
| Auto > Stretch Contrast, Stretch Contrast HSV | `stretch_contrast`, `stretch_contrast_hsv` |
| Components > Channel Mixer, Mono Mixer | `channel_mixer`, `mono_mixer` |
| Components > Extract Component, Decompose, Compose | `decompose(image, Model.HSV)`, `compose(parts, Model.HSV)` |
| Desaturate, Sepia, Colorize | `desaturate`, `sepia`, `colorize` |
| Posterize, Threshold, Local Threshold | `posterize`, `threshold`, `local_threshold` |
| Map > Gradient Map, Palette Map | `gradient_map`, `palette_map` |
| Dither | [`dither(image, levels)`](../reference/image-range.md) ≠ |
| Tone Mapping > Reinhard, Stress, Retinex | [`tone_map`, `stress`, `retinex`](../reference/image-range.md) ≠ |
| Desaturate > Color to Gray | [`color_to_grey`](../reference/image-range.md) ≠ |
| Map > Rotate Colors, Sample Colorize | `rotate_colors` ≠, `match_colors` ≠ |
| Map > Alien Map | `alien_map` |
| Hot | [`broadcast_safe`](../reference/image-colors.md#colours-too-strong-for-television) ≠ |
| Info > Histogram, Border Average | Work on the numbers of `image.to_array(f32)` |

`broadcast_safe` works out the light of a colour first, as the television standards do, where GIMP's
Hot puts the numbers of the file in its place. Near the limit the two find different colours too
strong.

## Filters

[Blurs](../reference/image-blurs.md), [bending](../reference/image-distorts.md),
[relief, prints and tiles](../reference/image-prints.md) and
[detail, edges and noise](../reference/image-detail.md) are in `images.filters` too.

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
| Enhance > Red Eye Removal | [`remove_red_eye`](../reference/image-colors.md#photographs) ≠, on a selection |
| Edge-Detect > Edge, Laplace | `edge` ≠, `laplace` ≠ |
| Edge-Detect > Sobel, Difference of Gaussians, Image Gradient | `sobel`, `difference_of_gaussians`, `image_gradient` |
| Distorts > Ripple, Waves, Shift | `ripple` ≠, `waves` ≠, `shift` ≠ |
| Distorts > Whirl and Pinch, Spherize, Apply Lens | `whirl_pinch` ≠, `spherize` ≠, `apply_lens` ≠ |
| Distorts > Lens Distortion, Polar Coordinates, Kaleidoscope | `lens_distortion` ≠, `polar_coordinates` ≠, `kaleidoscope` ≠ |
| Distorts > Emboss, Engrave, Newsprint | `emboss` ≠, `engrave` ≠, `newsprint` ≠ |
| Distorts > Mosaic, Video Degradation | `mosaic` ≠, `video_degradation` ≠ |
| Distorts > Wind, Value Propagate | `wind` ≠, `value_propagate` ≠ |
| Distorts > Blinds, Curve Bend, Page Curl | `blinds` ≠, `curve_bend` ≠, `page_curl` ≠ |
| Map > Bump Map, Displace | `bump_map` ≠, `displace` |
| Map > Little Planet, Panorama Projection | [`little_planet`, `panorama_view`](../reference/image-mapping.md) ≠ |
| Map > Fractal Trace, Illusion | `fractal_trace` ≠, `illusion` ≠ |
| Map > Tile, Small Tiles, Tile Seamless | [`tile`, `small_tiles`, `tile_seamless` ≠](../reference/image-tiles.md) |
| Map > Paper Tile, Recursive Transform | `paper_tile` ≠, `recursive_transform` ≠ |
| Light and Shadow > Bloom, Supernova, Lens Flare | [`bloom`](../reference/image-lights.md) ≠, `supernova` ≠, `lens_flare` ≠ |
| Light and Shadow > Gradient Flare | [`gradient_flare`](../reference/image-lights.md#a-flare-of-your-own) ≠ |
| Light and Shadow > Sparkle, Vignette | `sparkle` ≠, `vignette` ≠ |
| Light and Shadow > Drop Shadow, Long Shadow | [`drop_shadow`, `long_shadow`](../reference/image-shadows.md) |
| Light and Shadow > Perspective, Inner Glow | `perspective_shadow`, `inner_glow` ≠ |
| Light and Shadow > Bevel, Xach-Effect | `bevel` ≠, `lift` ≠ |
| Light and Shadow > Lighting Effects | [`lighting`](../reference/image-lamps.md) ≠ |
| Artistic > Cartoon, Photocopy, Softglow | [`cartoon`, `photocopy`](../reference/image-paintings.md) ≠, `bloom(limit=True)` ≠ |
| Artistic > Oilify, Cubism, Glass Tile | `oilify` ≠, `cubism` ≠, `glass_tile` ≠ |
| Artistic > Apply Canvas, Clothify, Weave, Van Gogh | `apply_canvas` ≠, `clothify` ≠, `weave` ≠, `van_gogh` ≠ |
| Artistic > SLIC, Waterpixels, GIMPressionist | `superpixels`, `waterpixels` ≠, `brush_strokes` ≠ |
| Decor > Add Border, Fuzzy Border, Round Corners, Slide | [`add_border`](../reference/image-decor.md), `fuzzy_border` ≠, `round_corners`, `slide` ≠ |
| Decor > Fog, Stain, Old Photo, Add Bevel | `fog` ≠, `stains` ≠, `old_photo` ≠, `bevel` ≠ |
| Decor > Stencil Carve, Stencil Chrome | `carve` ≠, `chrome` ≠ |
| Combine > Depth Merge, Filmstrip | [`depth_merge`](../reference/image-combine.md) ≠, `filmstrip` ≠ |
| Web > Image Map, Semi-Flatten | [`image_map`](../reference/image-combine.md#an-image-map) of `images.web`, `semi_flatten` |
| Animation > Blend, Burn-In | [`blend_frames`, `burn_in`](../reference/image-animation.md) ≠ of `images.animation` |
| Animation > Rippling, Waves, Spinning Globe | `ripple_frames` ≠, `wave_frames` ≠, `globe_frames` ≠ |
| Animation > Optimize, Unoptimize | `Image.save_all` stores only what changes, and `Image.open_all("a.gif")` gives whole pictures |
| Map > Map Object | `on_plane`, `on_sphere`, `on_box`, `on_cylinder` ≠ |
| Generic > Convolution Matrix, Dilate, Erode | `convolve`, `dilate`, `erode` |
| Generic > Distance Map, Normal Map | `distance_map`, `normal_map` |
| Noise > HSV Noise, CIE LCh Noise | `hsv_noise` ≠, `lch_noise` ≠ |
| Edge-Detect > Neon | `neon` ≠ |
| Enhance > Antialias, NL Filter | `antialias`, `nl_filter` ≠ |
| Noise > RGB Noise, Hurl, Pick, Slur, Spread | `rgb_noise` ≠, `hurl` ≠, `pick` ≠, `slur` ≠, `spread` ≠ |

`gradient_flare` has the parts of GIMP's Gradient Flare, but rules of its own, so a flare looks
different. It takes gradients as lists and reads none of GIMP's flare files, and its parts cannot be
painted with Overlay.

What Render makes is in [`images.render`](../reference/image-render.md),
[`images.fills`](../reference/image-fills.md) and `images.flames`. The numbers behind it are ours,
so the same settings give another picture of the same kind.

| GIMP | Write |
| --- | --- |
| Render > Noise > Perlin Noise, Simplex Noise, Solid Noise, Plasma | `noise` ≠ |
| Render > Noise > Cell Noise | `cells`, `cell_colors` ≠ |
| Render > Pattern > Checkerboard, Grid, Diffraction Patterns | `checkerboard`, `grid`, `ripples` ≠ |
| Render > Pattern > CML Explorer | `coupled_maps` ≠ |
| Render > Fractals > Fractal Explorer | `mandelbrot`, `julia` ≠ |
| Render > Pattern > Maze, Spyrogimp | [`maze`, `spirograph`](../reference/image-render.md) in `images.figures` ≠ |
| Render > Fractals > Flame | [`images.flames`](../reference/image-render.md) ≠ |

## Tools

| GIMP | Write |
| --- | --- |
| Pencil lines and shapes | `image.line`, `image.rectangle`, `image.ellipse`, `image.arc`, `image.pieslice`, `image.polygon` |
| Color Picker | `image.to_array(u8)[row, column, :]` |
| Paintbrush, Pencil, Airbrush | [`Brush(12.0).paint(image, path, "red")`](../reference/image-brushes.md), with `hard=True` or a `rate` ≠ |
| Eraser, Smudge | `brush.erase(image, path)`, `brush.smudge(image, path)` ≠ |
| Paint Dynamics, brushes from files and into them | `Dynamic`, [`load_brush("a.gbr")`](../reference/image-resources.md) and [`save_brush`](../reference/image-resources.md#save-a-brush), also in [`Editor.paint`](../reference/image-editing.md#a-pen-and-brushes-from-files), and a tablet's [pen](../reference/window.md#a-pen) |
| Clone, Heal, Dodge / Burn | [`clone`, `heal`, `dodge`](../reference/image-retouch.md) ≠, or a piece at a time [in an `Editor`](../reference/image-editing.md#retouching) ≠ |
| Warp Transform | [`warp(image, places, brush, Warp.GROW, 0.2)`](../reference/image-retouch.md#warp), or a piece at a time [in an `Editor`](../reference/image-editing.md#retouching) ≠ |
| Cage Transform | [`cage(image, corners, moved)`](../reference/image-retouch.md#cage) ≠ |
| Ink | A [`Brush` with a flat tip](../reference/image-brushes.md#airbrush-and-ink) that gets thinner with speed or tilt ≠ |
| Symmetry Painting | [`mirrored_copies`, `turned_copies`, `tiled_copies`](../reference/image-symmetry.md) |
| Paths, Edit > Stroke Path | [`Path`](../reference/image-paths.md) and its `stroke`; an `Editor` [keeps them](../reference/image-editing.md#paths) |
| Vector layers of GIMP 3.2, Path to a vector layer | [`editor.add_shape(Shape("teal", [path]))`](../reference/image-editing.md#shapes) of an `Editor`; an `.xcf` file gets their pixels ≠ |
| Bucket Fill | `editor.fill(color, area)` of [an `Editor`](../reference/image-editing.md#a-part-of-the-picture), or `fill` of [`images.fills`](../reference/image-fills.md) ≠ |
| Gradient | [`Gradient(stops, start, end)`](../reference/image-fills.md) ≠ |
| Text | [`editor.add_text(Text("Hello"))`](../reference/image-editing.md#texts) of an `Editor`, `image.text(...)` or [`Font.default(24.0).path("Hello")`](../reference/image-text.md) ≠ |
| Rotate, Scale, Shear, Perspective | [`resample(image, Transform.rotation(5.0))`](../reference/image-transforms.md) ≠, or on a layer of an `Editor` [`editor.transform_layer(...)`](../reference/image-editing.md#scaling-and-turning-a-layer) ≠ |

The MyPaint tool has no counterpart here.

## An editor with a window

[`photo_editor`](../examples/photo_editor/main.byn) is an example program of about 5,600 lines, a
window around `Editor`. Change it to suit you, or run it with a picture from the
repository's folder: `baryon run --release docs/examples/photo_editor -- holiday.jpg`.

This is where it has what GIMP has. Its single keys are GIMP's. A photograph is chosen once it is
open, as in GIMP, and has a clear layer above it: choose that one to paint without touching the
photograph.

| GIMP | In the example editor |
| --- | --- |
| File > New, Open, Export As, Close View | File: New, Open, Save as, Close. A name in `.xcf` or `.psd` keeps the layers, and one in `.exr` light in floats |
| File > Open with its preview | File: Open, with a small picture of each file and a large one of the chosen: every kind that `Image.open` reads. The pictures of an animated GIF or WebP file, and the pages of a TIFF file, are a layer each, and the name of the layer says how long it shows, `(80ms)` |
| Filters > Animation > Playback, and "As animation" of Export as GIF or WebP | Filter: Animation plays the layers and sets how long each shows, or all of them. A name with `(combine)` or `(replace)` counts as in GIMP. Save as with a name in `.gif` or `.webp` then asks whether to save them all; how a file repeats is asked too, and not read from it |
| What an import could not keep | File: Not kept lists it, with the layers that had it, and what changes the look comes first |
| File > Open as Layers | File: Open as layer, which makes one layer of all in the file |
| Image > Print Size | Edit: Size in print |
| Image > Metadata > Edit Metadata | File: Title and author, with who made it, whose it is, keywords and the place |
| Edit > Undo, Redo, Cut, Copy, Paste, Clear, Fill with FG Color | Edit, or the same keys with Control |
| Edit > Undo History | The list of steps at the lower right |
| Select > All, None, Invert, Feather, Grow, Shrink, Border, Distort | The tool Select, and its menu Change |
| View > Zoom, Fit Image in Window | Control and the wheel; Whole picture |
| View > Flip & Rotate, `!`, and Shift, Control and the middle button | The menu beside View, whose name is the angle, with the same key and the same buttons |
| Windows > Dockable Dialogs > Histogram | View: Histogram |
| View > Show Guides, Show Grid, Snap to Guides | View. A pull out of a ruler makes a guide |
| Image > Guides > New Guide, by Percent, from Selection | View: Guide at, Guides around selection |
| Quick Mask, to paint what is selected | Select with the shape Brush, or Shift and Q. A stroke adds to the selection, with Control it takes from it. The picture gets no red veil: the edge of the selection shows |
| Image > Scale Image, Canvas Size | Edit: Scale, Canvas size. What GIMP calls Fill with is New room there: the colour is a layer of its own. No layer is cut, as with Resize layers: None |
| Image > Crop to Selection, Transform | Edit: Crop to selection, Turn left, Turn right, Mirror, Upside down |
| Image > Transform > Arbitrary Rotation, the Measure tool's Straighten | Edit: Straighten |
| Image > Encoding | Edit: 16 bits a colour |
| Image > Mode > Grayscale, Indexed | Save as, for a PNG file: its colours |
| Colormap: change a colour of the table | Save as, for a PNG file with few colours: click a colour, among the squares or in the picture |
| Image > Flatten Image, Layer > Merge Down | Layer: Flatten, Merge down |
| Layer > New Layer, New Layer Group, Duplicate, Delete, Stack | Layer, or a pull in the list of layers |
| Layer > Mask | Layer: Add mask, Mask by brightness (GIMP's Grayscale copy of layer), Apply mask, Delete mask, Select by mask, Turn mask off; Mask above the list |
| Mode, opacity | Blending and Opacity below the list of layers |
| Layer mode in perceptual or linear light | More, beside Blending: "Mix as Photoshop does" is perceptual |
| Colors > Levels, Curves, Brightness-Contrast, Hue-Saturation, Color Balance, Invert, Desaturate | Filter: Colours; most also in Adjust, as a layer that changes no pixel |
| Levels: pick black, gray and white point for all channels | Filter: Colours, Levels, or Adjust: Levels; the buttons after Pick. White balance has one for the grey |
| Split view and Presets of a filter | The box Split view beside Drop; the menu Settings beside the title of the panel |
| A look from a `.cube` file, for which GIMP needs a plug-in | Adjust: Table from a file |
| Colors > Exposure, Mono Mixer, Colorize, Threshold, Posterize | Adjust |
| Filters > Blur > Gaussian, Median, Pixelize, Selective Gaussian, Linear Motion, Lens | Filter: Blur; Remove specks is in Improve |
| Filters > Enhance > Sharpen, High Pass, Noise Reduction, Antialias | Filter: Improve |
| Filters > Distorts, Light and Shadow | Filter: Distort, Light and shadow, with ten and seven of them; Gradient Flare is Sun with rays |
| Filters > Noise > RGB Noise, Hurl, Spread; Edge-Detect > Edge, Neon | Filter: Noise, Edges |
| Filters > Artistic, Decor | Filter: Painting, Decoration, with nine and five of them |
| Filters > Map > Tile Seamless | Filter: Decoration, as Seamless tile |
| Colors > White Balance, Color Temperature, Sepia, Threshold Alpha | Filter: Colours |
| Colors > Map > Alien Map; Hot | Filter: Colours, as Strange colours; Safe for television, which darkens for NTSC |
| Filters that stay on a layer, and the fx mark in the list of layers | The same mark; Layer: Filters, Merge filters. Those of an XCF file from GIMP 3 are there with their settings, but the points of Curves. They stay on what was selected, and when the picture or the layer is scaled or turned. A blur then becomes as much smaller as the picture; GIMP leaves its number, so it blurs more. A brush paints below them and shows them meanwhile, as in GIMP. Those that move pixels or lay a pattern, such as Ripples and Tiles, are off until its button comes up. A filter on a mask does not stay |
| Colors > Shadows-Highlights; Filters > Enhance > Red Eye Removal | Filter: Shadows and lights in Colours, Red eyes in Improve |
| Filters > Light and Shadow > Drop Shadow | Layer: Effects, also a glow, an outline, one colour, a shadow and a glow inside the layer, a satin and a bevel. In an `.xcf` file the first three are GIMP's Drop Shadow, and the others need a `.psd` file |
| Paintbrush, Pencil, Eraser, Ink, Bucket Fill, Gradient, Text, Color Picker | Paint, where Ink is the tip Nib, Erase, Fill, Gradient, Write, Pick a colour. A click with Shift draws a straight line from the last stroke, with Control too at 15 degrees or a multiple |
| Pattern fill, the Patterns dialog, Edit > Paste as > New Pattern | With, below the colours while the tool is Fill: patterns from `.pat` files and pictures, or kept from what is selected. None is there from the start, and the brush does not paint with one |
| The colour dialog, HTML notation | A click on one of the two colours beside the strip, then #e0a040, a name such as orange, or red, green and blue from 0 to 255 |
| Smart objects of a Photoshop file | Kept while a layer is only moved, scaled or turned, and written into the next Photoshop file. The picture inside cannot be opened yet |
| Lock pixels, position, alpha and visibility, colour tags | More, beside Blending: Lock and Colour. A lock of a group goes for all it holds, and a tag colours the edge of the small picture |
| The data of plug-ins | Kept in an XCF file and not shown |
| Text layers of an XCF or a Photoshop file, whose words can be changed | Write, and a click on the text to type on the picture. Size, font, colour, bold and italic are for the letters that are selected in the field, or for all without a look of their own when none are; the space between letters and lines holds for the whole text. Their filters, such as a shadow, stay. A pull makes a box of a fixed size, where lines break as in GIMP, but a word too long for one has no hyphen. A text stays one when it is scaled and keeps its shape, with sharp letters. On puts a text on a path that the tool Path drew, where it can still be typed; GIMP makes such a text a path. Texts with an outline or underlined letters are pixels |
| Clone, Heal, Smudge, Dodge / Burn, Blur / Sharpen, Warp Transform | Retouch |
| Cage Transform | Layer: Cage |
| Rectangle, Ellipse, Free and Fuzzy Select | Select, with a choice of the shape |
| Select > Save to Channel, Channel to Selection | Select: Kept |
| Scissors Select | Path: a point here and there on the edge, then Along edges |
| Foreground Select | Select: a rough selection, also round legs and other thin parts, then Change: Fine edges |
| Paths, Edit > Stroke Path, Select > From Path, To Path | Path: Select inside, Paint along, From selection. Line says whether that paints with the brush or draws a full line, dashes or dots |
| Color Management: Assign, Convert | Edit: Colour profile says what the numbers of the picture mean. Save as writes a file in the colours of sRGB; the open picture is not converted |
| View > Color Management: Proof Colors, with its profile and intent | View: Look in print, and Look on the screen to go back. With "Show the paper and its black" it is what GIMP shows once Display Rendering Intent is Absolute Colorimetric, within 4 of 255 on a photograph. As GIMP starts, it shows white paper with the ink's dark grey for black, which has no setting here |
| Precision | Edit: 16 bits a colour, 32-bit floats |
| A brush from the clipboard or a picture, also with layers that take turns | Tip: Brush from selection, Brush of all layers, Save this brush |
| Palettes, also from the picture or a `.gpl` file | View: Palette of the picture, Open a palette, Save palette. A click on a square paints with it, one with the right button takes it as the second colour |
| Import and Export Path | Path: Open SVG and Save SVG. A file gives its outlines alone, in one path; styles, texts and pictures in it are left out |
| Text to Path | Path: Path of text, while the layer of the text is chosen |
| Vector layers of GIMP 3.2 | Path: As shape. While the layer is chosen, a click of Fill gives it another colour, Path of shape takes its path out and Put in shape fills the one that shows |
| Move, Scale, Rotate, Shear, Perspective | Move the layer, which takes what shows under the mouse, as in GIMP, but a photograph that fills the picture only once it is chosen; with Shift the chosen one. Layer: Scale and turn, where a pull with Control takes one corner anywhere, as Perspective does |

Not in its window, though a program can do most of them: the other filters. The window works in
colours throughout, and only a file is grey or has a palette. Printing is nowhere.

## Where to go next

[Images](../reference/images.md) has every call of `Image` with its limits, and
[Image filters and layers](../reference/image-filters.md) what holds for all filters.
[Roadmap](../../ROADMAP.md) 4.8 lists what follows, and
[where each filter comes from](../../crates/driver/tests/fixtures/gimp/sources.md) names the paper,
standard or manual behind each.
