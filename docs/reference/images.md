# Images

`images` opens picture files, gives their pixels as arrays, and saves arrays as pictures. It is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is, and a later
release may change its names and forms and will say so in the [change log](../../CHANGELOG.md). Its
names are those of [Pillow](https://pillow.readthedocs.io), the image library of Python, so a Pillow
program needs a changed import and the few changes [listed below](#differences-from-pillow), and
[Coming from Pillow](../guide/coming-from-pillow.md) has its tutorial's programs ([decision
0102](../decisions/0102-image-library-named-images.md)). It reads and writes PNG, JPEG, TIFF, GIF
and WebP files and a dozen older formats.

If you are new to pictures in Baryon, begin with
[Pictures and windows](../guide/pictures-and-windows.md). This page has `Image` itself. The other
modules work on an `Image`, and have pages of their own:

| To | Read |
| --- | --- |
| Change colours, blur, sharpen or bend, and lay one picture on another | [Image filters and layers](image-filters.md), and [Pillow's filters and tools](image-pillow.md) for Pillow's own results |
| Change only a part of a picture | [Image selections](image-selections.md) |
| Write, draw curves, paint, fill | [Image text](image-text.md), [paths](image-paths.md), [brushes](image-brushes.md) with [symmetry](image-symmetry.md), [fills](image-fills.md) with [gradients and patterns from files](image-resources.md) |
| Repair a photograph by hand | [Image retouching](image-retouch.md) |
| Keep pictures apart in layers, and open the files of GIMP and Photoshop | [Image layers, GIMP and Photoshop files](image-layers.md), and [filters in GIMP's files](image-gimp-filters.md) |
| Write an editor, with undo and redo | [Image editing](image-editing.md), in a window of [`gui`](gui.md) |
| Find, count and measure things | [Finding and measuring things in pictures](image-analysis.md) |
| Turn, line up and stack frames | [Moving pictures](image-transforms.md), [stacking](image-stacking.md), [drizzle](image-drizzle.md) |
| Make pictures of numbers alone, or animations | [Image render](image-render.md), [animations from pictures](image-animation.md) |
| Read and write what else a file holds | [Camera notes](image-exif.md), [captions](image-captions.md), [colour profiles](image-profiles.md), [size in print](image-printing.md) |
| Work with light in floats | [OpenEXR files](image-exr.md) |

| Name | What it is |
| --- | --- |
| [`Image.open(fp, upright=True, max_pixels=178956970, page=0)`](#opening-a-file) | The picture in the file at `fp`, of [any kind that is read](#opening-a-file) |
| [`Image.open_all(fp, upright=True, max_pixels=178956970)`](#animations) | Every page of a TIFF file or picture of an animation, in a list |
| [`Image.new(mode, size, color=None)`](#a-new-picture) | A picture of one colour, black without one |
| [`Image.fromarray(obj)`](#from-an-array) | A picture from an array of `u8`, `u16` or `f32` |
| [`image.to_array(dtype)`](#pixels-as-numbers) | The pixels as an array of `u8`, `u16` or `f32` |
| [`image.size`, `image.width`, `image.height`](#pixels-as-numbers) | The size in pixels; `size` is `(width, height)` |
| [`image.mode`](#modes) | What a pixel holds, such as `"RGB"` |
| [`image.format`](#opening-a-file) | The kind of file it was opened from, such as `"JPEG"`, or `None` |
| [`image.getpixel(xy)`, `image.putpixel(xy, value)`](#pixels-as-numbers) | One pixel read or changed |
| [`image.convert(mode)`](#modes) | The picture in another mode |
| [`image.getchannel(channel)`](#channels-and-alpha) | One channel, such as `"A"`, as a grey picture |
| [`image.putalpha(alpha)`](#channels-and-alpha) | Makes a grey picture, or one number, the alpha of this one |
| [`image.split()`, `Image.merge(mode, bands)`](#channels-and-alpha) | All channels as grey pictures, and a picture made of such |
| [`image.point(function)`](#samples-changed-one-at-a-time) | Every sample put through a function |
| [`Image.blend(im1, im2, alpha)`](#samples-changed-one-at-a-time) | Two pictures mixed |
| [`Image.composite(image1, image2, mask)`, `Image.alpha_composite(im1, im2)`](#cropping-and-pasting) | One picture over another, by a mask or by its alpha |
| [`image.convert(mode, matrix)`](#colours-through-a-matrix) | Red, green and blue mixed by weights of your own |
| [`image.filter(filter)`](image-pillow.md#filters) | The picture blurred, sharpened or put through another filter |
| [`image.histogram(mask=None)`](#what-a-picture-holds) | How many pixels have each value |
| [`image.getbbox(alpha_only=True)`](#what-a-picture-holds) | The box around what is not black |
| [`image.getextrema()`](#what-a-picture-holds) | The smallest and largest sample of each channel |
| [`image.getcolors(maxcolors=256)`](#what-a-picture-holds) | Every colour, with the number of its pixels |
| [`Image.from_indexes(indexes, palette)`](#palettes) | A picture of at most 256 colours, from their numbers and a table of them |
| [`image.indexes()`, `image.palette()`](#palettes) | The two parts of such a picture |
| [`image.quantize(colors=256)`](#palettes) | The picture in the colours that fit it best |
| `image.copy()` | The same picture in memory of its own |
| [`image.resize(size, resample=Resampling.BICUBIC, box=None)`](#resizing) | The picture larger or smaller |
| [`image.thumbnail(size, resample=Resampling.BICUBIC)`](#resizing) | Shrinks the picture itself to fit in `size` |
| [`image.reduce(factor)`](#resizing) | The picture shrunk by a whole number |
| [`image.rotate(angle, resample=Resampling.NEAREST, expand=False, center=None, translate=None, fillcolor=None)`](#turning) | The picture turned by any angle |
| [`image.transpose(method)`](#turning) | The picture turned by quarters or mirrored |
| [`image.transform(size, method, data, resample, fillcolor)`](#turning) | The picture tilted, slanted or pulled by its corners |
| [`image.offset(xoffset, yoffset)`](#drawing) | The picture moved round: what leaves on one side comes in on the other |
| [`image.crop(box)`](#cropping-and-pasting) | A rectangle of it |
| [`image.paste(im, box=(0, 0), mask=None)`](#cropping-and-pasting) | Puts another picture, or a colour, into this one |
| [`image.line`, `rectangle`, `rounded_rectangle`, `ellipse`, `arc`, `pieslice`, `chord`, `polygon`, `regular_polygon`](#drawing) | Draws a shape on the picture |
| [`image.text(xy, text, fill, font, anchor="la", ...)`](image-text.md#writing-on-a-picture) | Writes text on the picture |
| [`image.save(fp, format=None, compress_level=6, quality=75)`](#saving) | Writes a file of the kind the name or `format` says: `.png`, `.jpg`, `.tif`, `.bmp` and more |
| [`Image.save_all(fp, frames, duration=100, loop=None)`](#animations) | Writes a list of pictures as an animated GIF file |

## A first picture

This program draws a ramp from black to white, saves it, opens it again and makes a negative:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    ramp: Array[u8, 2] = Array.zeros((64, 256), u8)
    for column in range(256):
        ramp[:, column] = u8(column)
    Image.fromarray(ramp).save("ramp.png")

    image = Image.open("ramp.png")
    print(image.size, image.mode)
    pixels = image.to_array(u8)
    print(pixels.shape, pixels[0, 200, 0])

    negative = 255 - pixels
    Image.fromarray(negative).save("negative.png")
    print(Image.open("negative.png").to_array(u8)[0, 200, 0])
```

It prints:

```text
(256, 64) L
(64, 256, 1) 200
55
```

`size` is the width first, as in Pillow. An array's shape is the height first, then the width, then
the channels.

Calculated numbers are usually `f64`. Give them as `f32`, where 0 is black and 1 is white, and
choose the 8 or 16 bits that a PNG file holds:
`Image.fromarray(values.astype(f32)).convert("RGB;16").save("scaled.png")`. A TIFF file keeps the
floats.

## Pixels as numbers

`image.to_array(dtype)` gives a new array of the number type named, always height by width by
channels. A grey picture has one channel, so `pixels[:, :, 0]` is its plane.

| `dtype` | Black | White | Use it for |
| --- | --- | --- | --- |
| `u8` | 0 | 255 | Screens, most files, and the least memory |
| `u16` | 0 | 65535 | Astronomy and photographs before editing |
| `f32` | 0 | 1 | Arithmetic: sums, filters and curves that must not round or overflow |

The numbers cover the type's whole range whatever the file held, so the same code works on an
8-bit and a 16-bit picture. A type wider than the file's loses nothing, and a narrower one takes
the nearest step:

| From | To | Rule |
| --- | --- | --- |
| `u8` | `u16` | Times 257, exact |
| `u16` | `u8` | `(v + 128) // 257` |
| `u8`, `u16` | `f32` | Divided by 255 or 65535; converting back gives the same numbers |
| `f32` | `u8`, `u16` | Below 0 is 0, above 1 is the top value, NaN is 0, and the rest goes to the nearest |

A float picture's own numbers come out of `to_array(f32)` unchanged, below 0 and above 1 included.

**One pixel** is `image.getpixel((x, y))`, a list with a number for each channel, so
`r, g, b = image.getpixel((10, 20))` reads a colour. `image.putpixel((x, y), (255, 0, 0))` changes
one. Both count columns first, and a negative place from the right or the bottom. They are for a few
pixels of 8 or 16 bits: a loop over a whole picture is far faster on its array.

**For the file's counts as floats**, 0 to 255 or 0 to 65535 rather than 0 to 1, name the integer
type and change the array: `image.to_array(u16).astype(f32)`.

**Light is not linear in these numbers.** Most files hold sRGB, in which twice the number is far
more than twice the light. `images` never changes that, so an average of sRGB samples is not the
average of the light. [`to_light`](image-exr.md) of `images.exr` gives a picture of
the light itself, and `to_screen` turns it back.

## Opening a file

`Image.open(fp)` reads the whole file at once, unlike Pillow, which waits until the pixels are
needed. The first bytes of the file say what it is, so a wrong extension does no harm:

| Format | What opens |
| --- | --- |
| PNG | Every file the specification allows |
| JPEG | Grey and colour, baseline and progressive: what cameras, phones and web pages use. Files in four inks (CMYK), of 12 bits or without loss are an `OSError` that says so |
| TIFF | Grey, RGB and palettes, with alpha, of 1 to 16 bits or in floats of 16 and 32; whole numbers of 32 bits or with a sign and floats of 64, which become floats of 32; stored plainly or as PackBits, LZW, deflate, Zstandard, fax compression (CCITT groups 3 and 4) or JPEG, in YCbCr colours too; strips or tiles; BigTIFF too. Other kinds, such as ink colours (CMYK) or JPEG 2000 compression, are an `OSError` that names them |
| BMP | Every kind Windows and OS/2 wrote, but not those with a JPEG or PNG inside |
| GIF | Every file, with its palette. `page=3` gives what an [animation](#animations) shows in the turn of its fourth picture |
| WebP | Every file, with or without loss, with alpha; `page=3` for an animation, as for GIF. The colours of a lossy one can differ from Pillow's by 1 of 255 |
| PBM, PGM, PPM, PAM, PFM | Netpbm's files, as text or as bytes, of 8 or 16 bits; PFM has floats |
| TGA, QOI, Sun raster | 8 bits, compressed or not |
| PCX | The same, but not the colours of the old CGA screens |
| farbfeld, SGI | 16 bits, for SGI 8 too |
| ICO, CUR | The largest picture of the icon or cursor |
| XPM, XBM | X11's icons and bitmaps |
| Radiance HDR | Red, green and blue in floats, as stored: the file's `EXPOSURE` is not divided out, and is not kept |
| OpenEXR | The picture in floats, in light: [`to_screen`](image-exr.md#a-picture) turns it into sRGB. Every way of packing but five; `page=1` for a second part. Other channels are read by [`images.exr`](image-exr.md#channels) |
| DDS | The textures of games: BC1 to BC7 (DXT1 to DXT5, ATI1, ATI2, BC6H), and pixels stored plainly in 8 to 32 bits, 16-bit samples or floats of 16 and 32. The first and largest picture, without its smaller copies or the other sides of a cube |

- 16-bit samples stay 16-bit, in colour too, and floats stay floats. Samples of 1, 2 or 4 bits
  become 8-bit, 0 to 255.
- A TIFF file's samples of 12 bits are spread over 16 in the same way. Whole numbers of 32 bits or
  with a sign, and floats of 64 bits, become 32-bit floats of the same value. When one of them has
  no equal there, such as 16,777,217 or the 64-bit float nearest 0.1, the file is an `OSError` that
  says so, and nothing is rounded.
- A PNG or TIFF file with a palette opens in mode `"P"` and [keeps it](#palettes). In the older
  formats, and in TIFF beside an alpha channel, a palette gives its colours.
- One colour marked transparent, a PNG file's `tRNS` chunk, becomes an alpha channel.
- Text and other notes in the file are not kept. Those of a camera are read by
  [`exif_in`](image-exif.md) and written with `exif`, and a title, an author and a copyright by
  [`caption_in`](image-captions.md) and with `xmp`. A colour profile is read by
  [`profile_in`](image-profiles.md) and written with `icc_profile`, and the size in print by
  [`dpi_in`](image-printing.md) and with `dpi`.

**Photographs come upright.** A phone often stores a picture as its sensor saw it, with a note that
says how to turn it. `Image.open` turns it, as every photo viewer does, so the width and the height
can be swapped against Pillow, which turns TIFF files but not JPEG. `Image.open("photo.jpg",
upright=False)` gives the picture as stored; use it when places or masks were made with Pillow for
the same file. The note counts in JPEG, PNG, TIFF and WebP files. A saved picture has no note and
needs none.

**A picture over 178,956,970 pixels is refused**, the size at which Pillow refuses one too, before
any memory is taken for it: a small file can hold an enormous picture, and one from a stranger could
take all your memory. A mosaic of the sky can honestly be larger. Then say how large it may be:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    counts: Array[u16, 2] = Array.zeros((3000, 4000), u16)
    counts[1500, 2000] = u16(40000)
    Image.fromarray(counts).save("mosaic.tif")

    try:
        Image.open("mosaic.tif", max_pixels=10_000_000)
    except OSError as error:
        print(error.strerror)
    mosaic = Image.open("mosaic.tif", max_pixels=1_000_000_000)
    print(mosaic.size, mosaic.mode, mosaic.to_array(u16)[1500, 2000, 0])
```

It prints:

```text
TIFF file: it is 4000 by 3000, more than the limit of 10000000 pixels
(4000, 3000) I;16 40000
```

**A TIFF file can hold several pages.** `page=1` opens the second.

`OSError` is raised, too, when the file cannot be read, is of another kind, is damaged, or has no
such page. `error.strerror` says which, as `PNG file: it ends before its IEND chunk`.

`image.format` is the kind of file, `"PNG"`, `"JPEG"`, `"TIFF"`, `"GIF"`, `"WEBP"` or another of
Pillow's names, and `None` for a picture made in the program. The file is closed as soon as
`Image.open` has read it. `with Image.open(fp) as image:` works as in Pillow and changes nothing.

`fp` is text or a [`Path`](files-and-processes.md#paths-and-directories), such as one that
`Path.iterdir` gives; `Image.open_all`, `image.save` and `Image.save_all` take both too.

A picture can also be read from memory and written there, with a
[`BytesIO`](python-modules.md#io) in place of `fp`: one that came over a network, or one whose size
as a file is to be known first. Since such a file has no name, `save` needs its `format`:

```python
from io import BytesIO

from images import Image


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (400, 300), "navy")
    photo.ellipse((100, 50, 300, 250), fill="gold")
    for quality in [90, 30]:
        memory = BytesIO()
        photo.save(memory, format="JPEG", quality=quality)
        print(quality, len(memory.getvalue()), Image.open(memory).size)
```

```text
90 7995 (400, 300)
30 4232 (400, 300)
```

`Image.open` reads such a file from its beginning, and `save` writes it from its position on.

## A new picture

`Image.new(mode, size, color=None)` makes a picture of one colour: text as for [`line`](#drawing),
or its numbers, as `(255, 0, 0)` or 128 for a grey picture. Without one it is black, and clear when
the mode has alpha:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    page = Image.new("RGB", (320, 200), "white")
    page.paste("steelblue", (20, 20, 120, 180))
    photo = Image.new("RGB", (160, 160), (255, 165, 0))
    page.paste(photo.crop((0, 0, 100, 60)), (180, 20))
    page.save("page.png")
    with Image.open("page.png") as image:
        print(image.format, image.size, image.mode, image.getpixel((30, 30)))
```

```text
PNG (320, 200) RGB [70, 130, 180]
```

## From an array

`Image.fromarray(obj)` copies an array of `u8`, `u16` or `f32` into a picture, with black and white
as in [the table above](#pixels-as-numbers). An array of height by width is grey. One of height by
width by channels is grey with 1 channel, grey and alpha with 2, red, green and blue with 3, and
those and alpha with 4; any other number raises `ValueError`.

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    counts: Array[u16, 2] = Array.zeros((100, 100), u16)
    counts[40:60, 40:60] = u16(52000)
    square = Image.fromarray(counts)
    square.save("square.png")
    print(square.mode, square.convert("L").to_array(u8)[50, 50, 0])

    red: Array[f32, 3] = Array.zeros((100, 100, 3), f32)
    red[:, :, 0] = 1
    print(Image.fromarray(red).mode)
```

It prints:

```text
I;16 202
RGB;F
```

An array of `f64` or `int` must be changed first, `Image.fromarray(values.astype(f32))`, so that its
scale is the program's choice.

## Modes

A mode names what a pixel holds. The 8-bit ones and `"I;16"` are Pillow's; the others put the same
suffixes on them.

| | 8-bit | 16-bit | Float |
| --- | --- | --- | --- |
| Grey | `"L"` | `"I;16"` | `"L;F"` |
| Grey and alpha | `"LA"` | `"LA;16"` | `"LA;F"` |
| Red, green and blue | `"RGB"` | `"RGB;16"` | `"RGB;F"` |
| Red, green, blue and alpha | `"RGBA"` | `"RGBA;16"` | `"RGBA;F"` |

`image.convert(mode)` gives the picture in another of them:

- Colour becomes grey by Pillow's weights, 0.299 of red, 0.587 of green and 0.114 of blue (ITU-R
  BT.601), and 8-bit results are Pillow's exactly.
- Grey becomes colour with three equal channels.
- An added alpha channel is opaque. Dropping one leaves the colours as they are, with no background
  put behind them.
- Samples change type as [`to_array`](#pixels-as-numbers) changes them.
- `"P"`, a picture with a [palette](#palettes) of at most 256 colours, chooses the colours that fit
  it.

Any other mode raises `ValueError` with Pillow's `image has wrong mode`.

## Channels and alpha

`image.getchannel(channel)` gives one channel as a grey picture of the same depth: `"R"`, `"G"`,
`"B"` or `"A"`, or `"L"` of a grey one. `image.putalpha(alpha)` changes the image: the grey picture
`alpha`, of the same size, becomes its alpha, where white is opaque and black clear. A picture that
had none gets it, and its mode goes from `"RGB"` to `"RGBA"` or from `"L"` to `"LA"`.

Together they lock the alpha of a picture, as the "Lock alpha channel" button of GIMP does for a
layer: keep the alpha, make any change, and put it back. Here a star with soft edges is painted
blue, with [`with_layer`](image-filters.md#laying-one-picture-on-another), which lays one picture on
another. The paint covers the whole square, yet only the star is seen:

```python
from images import Image
from images.layers import with_layer


def main() -> Raises[None, ValueError]:
    pixels: Array[f32, 3] = Array.ones((41, 41, 4), f32)
    for row in range(41):
        for column in range(41):
            distance = f64((row - 20) ** 2 + (column - 20) ** 2) ** 0.5
            pixels[row, column, 3] = f32(max(0.0, 1.0 - distance / 20.0))
    star = Image.fromarray(pixels).convert("RGBA")

    paint: Array[u8, 3] = Array.zeros((41, 41, 3), u8)
    paint[:, :, 2] = u8(255)
    alpha = star.getchannel("A")
    painted = with_layer(star, Image.fromarray(paint), opacity=0.5)
    print(painted.mode, painted.to_array(u8)[0, 0, :], painted.to_array(u8)[20, 20, :])
    painted.putalpha(alpha)
    print(painted.mode, painted.to_array(u8)[0, 0, :], painted.to_array(u8)[20, 20, :])
```

It prints:

```text
RGBA [  0   0 255 128] [188 188 255 255]
RGBA [  0   0 255   0] [188 188 255 255]
```

`image.split()` gives all the channels at once, and `Image.merge(mode, bands)` puts grey pictures
together, in a list, or a tuple of three. Swapping red and blue:

```python
from images import Image


def main() -> Raises[None, ValueError]:
    image = Image.new("RGB", (4, 4), "orange")
    r, g, b = image.split()
    swapped = Image.merge("RGB", (b, g, r))
    print(image.getpixel((0, 0)), swapped.getpixel((0, 0)))
```

```text
[255, 165, 0] [0, 165, 255]
```

A channel the mode lacks, an `alpha` of another size and one that is not grey raise `ValueError`
with Pillow's messages.

## Samples changed one at a time

`image.point(function)` puts every sample of every channel through a function of one `int`, 0 to 255,
or to 65535 in 16 bits, as in `image.point(lambda v: 255 - v)`. The function, a `lambda` or one
defined with `def`, may give an `int` or a float, which is rounded, and what leaves the range is
clipped. It is called once for each value, not for each pixel, so it may be slow. Float pictures
have no such table and raise `ValueError`: change their array.

`Image.blend(im1, im2, alpha)` is `im1 * (1 - alpha) + im2 * alpha`, for two pictures of one size and
mode. An `alpha` beyond 1 goes on past `im2`, which makes any difference stronger.

```python
from images import Image


def main() -> Raises[None, ValueError]:
    sand = Image.new("RGB", (8, 8), (230, 190, 130))
    print(sand.point(lambda v: v * 1.2).getpixel((0, 0)))
    print(Image.blend(sand, Image.new("RGB", (8, 8), "navy"), 0.25).getpixel((0, 0)))
```

```text
[255, 228, 156]
[172, 142, 129]
```

## Colours through a matrix

`image.convert("RGB", matrix)` mixes the channels of an `"RGB"` picture. `matrix` is a tuple of 12
numbers, four for each new channel: how much of the old red, green and blue it takes, and what is
added. With `"L"` and four numbers the result is grey, by weights of your own.

```python
from images import Image


def main() -> Raises[None, ValueError]:
    photo = Image.new("RGB", (4, 4), (60, 120, 200))
    sepia = (0.393, 0.769, 0.189, 0.0, 0.349, 0.686, 0.168, 0.0, 0.272, 0.534, 0.131, 0.0)
    print(photo.convert("RGB", sepia).getpixel((0, 0)))
    print(photo.convert("L", (0.2126, 0.7152, 0.0722, 0.0)).getpixel((0, 0)))
```

```text
[154, 137, 107]
[113]
```

Every number has its point, `0.0` and not `0`. A picture in another mode raises `ValueError`:
`convert("RGB")` first.

## What a picture holds

`image.histogram(mask=None)` counts the pixels with each value: 256 numbers for each channel, the
first channel's first, or 65,536 in 16 bits. With `mask`, a grey picture of the same size, only the
pixels count where it is not black. `image.getbbox(alpha_only=True)` gives the smallest box that
holds everything not black, ready for `crop`, or `None` when nothing is. A picture with alpha is
measured by its alpha, unless `alpha_only=False`.

`image.getextrema()` gives the smallest and the largest sample of each channel, in a list of pairs.
`image.getcolors(maxcolors=256)` gives every colour with the number of its pixels, the most frequent
first, or `None` when there are more colours than `maxcolors`. A photograph has many thousands, so
shrink it or raise the limit. Means and spreads are in
[`images.ImageStat`](image-pillow.md#measures-of-a-picture).

```python
from images import Image


def main() -> Raises[None, ValueError]:
    image = Image.new("L", (50, 40))
    image.rectangle((10, 5, 19, 14), fill="white")
    counts = image.histogram()
    print(counts[0], counts[255])
    box = image.getbbox()
    if box is not None:
        print(box, image.crop(box).size)
    print(image.getextrema())
    colors = image.getcolors()
    if colors is not None:
        for count, samples in colors:
            print(count, samples)
```

```text
1900 100
(10, 5, 20, 15) (10, 10)
[(0, 255)]
1900 [0]
100 [255]
```

## Resizing

`image.resize(size, resample=Resampling.BICUBIC)` gives the picture made `size`, a width and a
height. The two sides are taken as given: to keep the proportion, work out one from the other. A
side below 1, or a picture with no pixels, raises `ValueError`. `box=(left, upper, right, lower)`
resizes only that part; its edges may be fractions of a pixel, and must lie inside the picture.

| `resample` | Each new pixel is | Use it for |
| --- | --- | --- |
| `Resampling.NEAREST` | The one old pixel under its centre | Labels, masks and pixel art, where a mix of two values means nothing |
| `Resampling.BOX` | The mean of the pixels it covers | Shrinking by a whole number, and counts, whose mean it keeps |
| `Resampling.BILINEAR` | Weighed by a triangle | A fast, slightly soft result |
| `Resampling.HAMMING` | Weighed by a windowed sine of the same reach | As fast to shrink as `BILINEAR`, and sharper |
| `Resampling.BICUBIC` | Weighed by Keys's cubic (1981) | Photographs, the default |
| `Resampling.LANCZOS` | Weighed by a sine windowed over 3 pixels | The most detail, at the most cost |

When a picture shrinks, the filter widens by the same factor, so every old pixel counts and fine
patterns blur instead of turning into false ones. `BICUBIC` and `LANCZOS` weigh some pixels
negatively, which can leave a faint dark or light line along a hard edge; float samples may then go
below 0 or above 1.

Colours count by their alpha, so a transparent pixel's colour does not bleed into its neighbours.
The sums are over the numbers as they are, sRGB included, as Pillow's are.

`image.thumbnail(size, resample)` shrinks the picture itself, keeping its proportions, until it fits
in `size`. A picture that fits already is left alone; it never grows.

`image.reduce(factor)` shrinks by a whole number, or by `(across, down)`: each new pixel is the mean
of a block of old ones. Where the size is no multiple, the blocks at the right and lower edge have
the pixels that are left, so a picture 451 pixels wide becomes 226 wide with a factor of 2.

## Turning

`image.transpose(method)` turns or mirrors without changing a sample. `Transpose.ROTATE_90`,
`ROTATE_180` and `ROTATE_270` are counterclockwise; `FLIP_LEFT_RIGHT` and `FLIP_TOP_BOTTOM` mirror;
`TRANSPOSE` swaps rows and columns, and `TRANSVERSE` does so in the other diagonal.

`image.rotate(angle, resample, expand)` turns by any number of degrees, counterclockwise about the
centre:

- The result has the size of the old picture and loses its corners. `expand=True` makes it large
  enough for all of it instead.
- `center=(x, y)` is another place to turn about, in pixels from the upper left corner, and
  `translate=(right, down)` moves the picture after the turn. As in Pillow, `expand` works out the
  size as if neither were given, so with them a part may be lost.
- What was outside is black, and transparent when there is alpha. `convert("RGBA")` first gives
  clean edges to paste, and `fillcolor="white"` another colour, written as in [drawing](#drawing).
- Positions count from the corner of the picture, as in Pillow, so the middle of the first pixel is
  at (0.5, 0.5) and the centre of a picture 100 pixels wide at 50. Star positions from Photutils
  count from the middle of that pixel, half a pixel apart.
- `Resampling.NEAREST`, the default, takes one old pixel for each new one and gives jagged lines.
  `BILINEAR` takes a mean of four and `BICUBIC` a cubic through sixteen. The other filters raise
  `ValueError`.

`image.transform(size, method, data, resample, fillcolor)` makes a picture of `size` whose pixels are
looked up in this one. `method` and the numbers of `data`, a tuple or an array, say where:

| Method | Numbers | The new pixel at `x`, `y` comes from |
| --- | --- | --- |
| `Transform.AFFINE` | `(a, b, c, d, e, f)` | `a * x + b * y + c`, `d * x + e * y + f`: shifts, turns, scales and shears |
| `Transform.PERSPECTIVE` | `(a, b, c, d, e, f, g, h)` | The same two, each divided by `g * x + h * y + 1` |
| `Transform.EXTENT` | `(left, upper, right, lower)` | The part of the old picture between these edges, stretched to fill the new one |
| `Transform.QUAD` | The upper left, lower left, lower right and upper right corner, `x` and `y` of each | The part of the old picture between these corners, stretched the same way |

`resample` and `fillcolor` are those of `rotate`, and places count from the corner of the picture, as
there. The formula leads from the new picture back to the old one, so `(1, 0, 5, 0, 1, 0)` moves the
picture 5 pixels to the left. To write down where the picture goes instead, to join steps, to
straighten a page from its corners, or to shrink with every pixel weighed, use
[`images.transforms`](image-transforms.md). It has a `Transform` of its own, a struct, so a program
that needs both writes `from images import Transform as Method`.

```python
from images import Image, Resampling, Transform


def main() -> Raises[None, ValueError]:
    pixels: Array[u8, 2] = Array.zeros((60, 80), u8)
    pixels[20:40, 30:50] = u8(200)
    picture = Image.fromarray(pixels)
    shear = (1.0, 0.5, -15.0, 0.0, 1.0, 0.0)
    sheared = picture.transform(picture.size, Transform.AFFINE, shear, Resampling.BICUBIC)
    print(sheared.getbbox())
    part = picture.transform((100, 100), Transform.EXTENT, (30, 20, 50, 40))
    print(part.size, part.getextrema())
```

It prints:

```text
(25, 20, 55, 40)
(100, 100) [(200, 200)]
```

```python
from images import Image, Resampling, Transpose


def main() -> Raises[None, OSError | ValueError]:
    bar: Array[u8, 2] = Array.zeros((100, 200), u8)
    bar[45:55, :] = u8(255)
    picture = Image.fromarray(bar)
    print(picture.transpose(Transpose.ROTATE_90).size)
    tilted = picture.rotate(30.0, Resampling.BICUBIC, expand=True)
    print(tilted.size, tilted.to_array(u8)[93, 111, 0])
    tilted.thumbnail((64, 64))
    print(tilted.size)
```

It prints:

```text
(100, 200)
(224, 188) 255
(64, 54)
```

## Cropping and pasting

`image.crop((left, upper, right, lower))` copies a rectangle. The edges are counted in pixels from
the upper left corner, and the right and lower ones are left out, so its size is `right - left` by
`lower - upper`. A part outside the picture is black, and transparent when there is alpha. Edges the
wrong way round raise `ValueError`.

`image.paste(im, (left, upper), mask)` puts `im` into `image`, changing it. `im` is converted to the
mode of `image`, and what falls outside is left out. `mask`, a picture of the size of `im`, says how
much of each pixel to take: all where it is white, none where it is black, and a mix between. A mask
with alpha counts by its alpha, so `image.paste(im, box, im)` lays a picture with transparent parts
over another. The place may also be all four edges, `image.paste(im, box)` with the box that `im` was
cropped from. A colour fills a rectangle: `image.paste("red", (left, upper, right, lower), mask)`. A
mask of another size, or one of colour without alpha, raises `ValueError`.

Two functions give a new picture instead. `Image.composite(image1, image2, mask)` takes `image1`
where `mask` is white and `image2` where it is black. `Image.alpha_composite(im1, im2)` lays `im2`
over `im1` by its alpha, and the result is clear where both are; `paste` would mix the two alphas.
Both pictures are `"RGBA"`, or both `"LA"`. [`with_layer`](image-filters.md) does the same in every
depth, and mixes light, which gives softer edges between strong colours.

```python
from images import Image, Resampling


def main() -> Raises[None, OSError | ValueError]:
    sky: Array[f32, 3] = Array.zeros((300, 400, 3), f32)
    for row in range(300):
        sky[row, :, 2] = f32(row) / 300
    picture = Image.fromarray(sky).convert("RGB")

    star: Array[u8, 3] = Array.zeros((90, 90, 4), u8)
    for row in range(90):
        for column in range(90):
            if (row - 45) ** 2 + (column - 45) ** 2 < 1600:
                star[row, column, :3] = u8(255)
                star[row, column, 3] = u8(255)
    small = Image.fromarray(star).resize((30, 30), Resampling.LANCZOS)
    picture.paste(small, (185, 60), small)
    picture.save("star.png")

    middle = picture.crop((150, 25, 250, 125))
    print(middle.size, middle.mode, middle.to_array(u8)[50, 50, 0], middle.to_array(u8)[0, 0, 0])
```

It prints:

```text
(100, 100) RGB 255 0
```

## Palettes

A picture in mode `"P"` has a palette, a table of at most 256 colours, and each pixel is the number
of one of them. Diagrams, screenshots, maps and GIF files are often stored so, because they get much
smaller.

- `Image.open` gives this mode for a PNG or TIFF file with a palette, and `save` keeps it in PNG,
  TIFF and GIF files. Other formats get the colours, and so does TIFF when some are transparent.
- `image.indexes()` gives the numbers, `Array[u8, 2]`, and `image.palette()` the colours, a row each
  of red, green and blue, and alpha when some are transparent. `to_array` gives the colours of the
  pixels, as for every image.
- `Image.from_indexes(indexes, palette)` puts the two together, so a picture gets other colours by
  another palette.
- `image.quantize(colors=256)` chooses the colours that fit a picture best, by Wu's method and
  Lloyd's. A picture with no more colours than that keeps them exactly. `convert("P")` is the same.
- What only moves pixels keeps the palette: `crop`, `transpose`, `offset`, `copy`, and `resize` and
  `rotate` with `Resampling.NEAREST`. What makes new colours gives `"RGB"`, or `"RGBA"` when some
  are transparent: other ways to resize, every filter and layer, and drawing and pasting, which
  change the picture itself.

This makes a map of land classes, changes one colour, and saves it at a quarter of a byte a pixel:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    classes: Array[u8, 2] = Array.zeros((200, 300), u8)
    classes[50:150, 60:240] = 1
    classes[90:110, 60:240] = 2
    colors = Array([[20, 60, 160], [60, 140, 60], [230, 220, 170]]).astype(u8)
    land = Image.from_indexes(classes, colors)
    land.save("land.png")

    again = Image.open("land.png")
    print(again.mode, again.size, len(again.palette()))
    changed = again.palette()
    changed[2, :] = Array([200, 40, 40]).astype(u8)
    road = Image.from_indexes(again.indexes(), changed)
    print(road.convert("RGB").to_array(u8)[100, 100, :])
    print(road.resize((30, 20)).mode)
```

It prints:

```text
P (300, 200) 3
[200  40  40]
RGB
```

## Drawing

These draw on the picture itself, changing it, and [`text`](image-text.md#writing-on-a-picture)
writes on it:

- `image.line(points, fill="white", width=1)` joins the points, each a column and a row, with
  straight lines. Wide lines have square ends, and a sharp corner shows a gap.
- `image.rectangle(box, fill, outline, width)` takes the left, upper, right and lower edge. Unlike
  in `crop`, all four are part of the shape. `fill` colours the whole and `outline` a border
  `width` pixels wide. With neither, the border is white.
- `image.rounded_rectangle(box, radius, fill, outline, width, corners=...)` draws the same with round
  corners, each a quarter of a circle of `radius` pixels, or of half the shorter side when that is
  less. `corners=(True, True, False, False)` rounds only the upper two: they are named from the
  upper left one clockwise.
- `image.ellipse(box, fill, outline, width)` draws the ellipse that touches the four edges, a
  circle when the box is square. It is at most 46340 pixels wide and high.
- `image.arc(box, start, end, fill, width)` draws a part of the outline of that ellipse, from one
  angle to the other. Angles are in degrees and grow clockwise: 0 is the right, 90 the bottom.
- `image.pieslice(box, start, end, fill, outline, width)` draws a slice of a pie, from the centre
  to the outline between two angles, and `image.chord` what a straight line cuts off between them.
  Their outline is at most 46340 pixels wide.
- `image.polygon(points, fill, outline, width)` joins the last point to the first. A wide outline
  lies inside the shape. For smooth edges and curves draw a [`Path`](image-paths.md).
- `image.regular_polygon((x, y, radius), n_sides, rotation, fill, outline, width)` draws the polygon
  of `n_sides` equal sides whose corners lie on the circle around `(x, y)`: 3 for a triangle, 6 for
  a hexagon. Its lowest side is level, and `rotation` turns it, in degrees counterclockwise. A
  colour given as numbers is named: `fill=(255, 0, 0)`. A centre held in whole numbers is written
  `float(x)`.

A colour is best written as text: one of the 148 CSS names, `"#f80"`, `"#ff8800"`, `"rgb(255, 136,
0)"`, or with alpha `"#ff880080"` or `"rgba(255, 136, 0, 128)"`. It is changed to the mode of the
picture, so `"white"` is 65535 in 16 bits and 1 in float, and `"red"` a dark grey on a grey picture.
The colour replaces the pixel, its alpha too: it is not mixed with what was there. To mix, draw on a
clear picture and `paste` it. Edges are not smoothed; drawing at twice the size and using `resize`
smooths them.

A colour may also be the samples themselves: `fill=255` on a grey picture, `fill=(255, 136, 0)` on
one in colour, and four numbers with alpha. They must fit the picture. One number is for grey alone,
three on a picture with alpha are opaque, and in 16 bits they run to 65535. Another count of
numbers, or one out of range, raises `ValueError`, and so does any number on a float picture.
`fill` and `outline` are of one kind, both text or both numbers. `paste` and `Image.new` take the
same.

What falls outside the picture is left out. A colour that cannot be read, a box with its edges the
wrong way round, an angle that is not finite, a polygon of one point or a negative width raises `ValueError`, and the picture stays as it was.

`image.offset(xoffset, yoffset)` gives the picture moved to the right and down, or the other way
when negative. What leaves on one side comes back on the opposite one, which shows whether a
texture repeats without a seam.

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    dark: Array[u8, 2] = Array.zeros((60, 100), u8)
    image = Image.fromarray(dark).convert("RGB")
    image.rectangle((0, 0, 99, 59), outline="#404040")
    image.ellipse((30, 10, 70, 50), fill="navy", outline="orange", width=3)
    image.line([(10, 50), (50, 30), (90, 50)], fill="rgb(255, 255, 255)", width=2)
    image.save("marked.png")

    pixels = image.to_array(u8)
    print(pixels[0, 0, :], pixels[11, 50, :], pixels[20, 50, :], pixels[30, 50, :])
    print(image.offset(50, 30).to_array(u8)[0, 0, :])
```

It prints:

```text
[64 64 64] [255 165   0] [  0   0 128] [255 255 255]
[255 255 255]
```

A pie chart is a slice for each share, each starting where the last one ended:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    shares = [50.0, 30.0, 20.0]
    colors = ["#4c72b0", "#dd8452", "#55a868"]
    chart = Image.new("RGB", (240, 240), "white")
    start = -90.0  # the top
    for share, color in zip(shares, colors):
        end = start + 360.0 * share / 100.0
        chart.pieslice((20, 20, 220, 220), start, end, fill=color, outline="white", width=2)
        start = end
    chart.polygon([(120, 4), (128, 16), (112, 16)], fill="black")
    chart.save("pie.png")
    print(chart.getpixel((170, 120)), chart.getpixel((90, 180)), chart.getpixel((80, 80)))
```

It prints:

```text
[76, 114, 176] [221, 132, 82] [85, 168, 104]
```

## Saving

`image.save(fp)` writes a file, replacing one already at `fp`. The end of the name, in small letters
or capitals, says what kind:

| Name ends in | Holds | Read back |
| --- | --- | --- |
| `.png` | 8 and 16 bits, with or without alpha, and palettes | The same to the last bit |
| `.tif`, `.tiff` | Every mode, floats and palettes too | The same to the last bit |
| `.jpg`, `.jpeg` | `"L"` and `"RGB"` | Nearly the same, in a much smaller file |
| `.webp` | 8 bits, up to 16,383 pixels a side | Nearly the same colours and the same alpha, as `"RGB"` or `"RGBA"`, in half the size of a JPEG file |
| `.webp`, with `lossless=True` | The same | The same colours and alpha, in a file smaller than PNG |
| `.bmp`, `.dib` | 8 bits | The same, but `"LA"` as `"RGBA"` |
| `.pgm`, `.ppm`, `.pnm` | 8 and 16 bits without alpha | The same |
| `.pam` | 8 and 16 bits, with or without alpha | The same |
| `.pfm` | `"L;F"` and `"RGB;F"` | The same |
| `.hdr` | `"L;F"` and `"RGB;F"`, none below 0 | As `"RGB;F"`, within 1% of the brightest channel |
| `.exr` | Floats, which are taken for [light](image-exr.md#a-picture) | The same, but no colour where it is clear |
| `.tga` | 8 bits | The same |
| `.qoi` | `"RGB"` and `"RGBA"` | The same |
| `.ff` | 16 bits | The same colours, as `"RGBA;16"` |
| `.sgi`, `.rgb`, `.rgba`, `.bw` | 8 and 16 bits | The same |
| `.pcx`, `.ras` | `"L"` and `"RGB"` | The same |
| `.ico` | 8 bits, up to 256 by 256 pixels | The same colours, as `"RGBA"` |
| `.xpm` | 8 bits, each pixel clear or solid | The same colours, as `"RGB"` or `"RGBA"` |
| `.xbm` | `"L"`, 0 and 255 only | The same |
| `.gif` | 256 colours | [One picture of an animation](#animations) |

- `format` says the kind whatever the name is: `"PNG"`, `"JPEG"`, `"TIFF"`, `"GIF"`, `"BMP"` or an
  ending of the table without its dot, in small letters or capitals.
- `lossless=True` is for WebP. A photograph of 24 million pixels takes 5 seconds on 4 cores with it,
  and 1.5 without. What lies under pixels that are clear all through is kept with it alone.
- A program builds faster where the names it saves under stand in its text, `"sky.png"` or
  `f"sky{k}.png"`, or the `format` does: only the writers of those formats are compiled. A name from
  outside, one of a list or a `Path` can ask for any of them, so it keeps them all. The same
  goes for [`Editor.save`](image-editing.md#files).
- `compress_level` is for PNG, TIFF and OpenEXR: from 0, stored without compression, to 9, the smallest
  and slowest. The picture is the same at each.
- `quality` is for JPEG and WebP: from 1, small and rough, to 100, large and nearly exact. 75 is
  Pillow's default for JPEG, too, and 80 its default for WebP. Each save loses a little, so keep the
  work in PNG or TIFF and save JPEG or WebP last. At 75 a WebP file is on average half as large as a
  JPEG file and as near to the picture.
- JPEG and WebP keep one colour sample for every 2 by 2 pixels, as Pillow does by default. Few eyes
  notice it in a photograph; thin coloured lines, as in a plot, get soft edges.

This saves one gradient three ways and opens each again:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    sky: Array[f32, 2] = Array.zeros((200, 300), f32)
    for row in range(200):
        for column in range(300):
            sky[row, column] = f32(row * column) / 59501
    image = Image.fromarray(sky)
    image.save("sky.tif")
    image.convert("I;16").save("sky.png")
    image.convert("L").save("sky.jpg", quality=90)
    for name in ["sky.tif", "sky.png", "sky.jpg"]:
        again = Image.open(name)
        print(name, again.mode, abs(again.to_array(f32)[:, :, 0] - sky).max() < 0.01)
```

It prints:

```text
sky.tif L;F True
sky.png I;16 True
sky.jpg L True
```

| What went wrong | Error |
| --- | --- |
| Another extension, or none | `ValueError`: `unknown file extension: .abc` |
| A mode the format cannot hold, as in the table above | `OSError`: ``cannot write mode RGBA as JPEG: change it first, `image.convert("RGB")` `` |
| Samples the format has no room for: greys in XBM, half-clear pixels in XPM, an icon over 256 pixels, a WebP file over 16,383 | `ValueError` that says so |
| A picture with no pixels | `ValueError`: `cannot write empty image` |
| A `compress_level` outside 0 to 9, or a `quality` outside 1 to 100 | `ValueError` |
| A folder that does not exist, a full disk | `OSError` |

Nothing is dropped without a word. Say yourself what to give up: `image.convert("RGB")` drops the
alpha and the finer steps, and `image.convert("RGB;16")` turns floats into 16 bits.

## Animations

`Image.save_all(fp, frames, duration=100, loop=None)` writes a list of pictures as an animated GIF
file. Each shows for `duration` thousandths of a second, cut down to whole hundredths, the unit of
the format; browsers slow down anything under 20. `loop` is how many times it runs again, 0 for
without end. Without it, the animation runs once.

A GIF picture has at most 256 colours. A frame with no more, such as a plot or a map drawn with a
colormap, keeps them exactly. For a photograph the 256 colours that leave the least error are
chosen, for each frame by itself, and smooth areas may show bands. A pixel less than half opaque
becomes transparent. The frames must all have one size, at most 65535 pixels a side.

Of each frame but the first the file holds only the box around what changes, and most of what stays
the same inside it is left out. A ball that moves over a photograph of 600 by 400 pixels in 20
frames takes 0.2 MB, where whole frames would take 3.3. Where everything moves nothing is saved.
Where any frame has transparent pixels, all are stored whole, and each is wiped before the next.

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    frames: list[Image] = []
    for step in range(20):
        dark: Array[u8, 2] = Array.zeros((120, 120), u8)
        frame = Image.fromarray(dark).convert("RGB")
        left = 5 * step
        frame.ellipse((left, 50, left + 20, 70), fill="orange")
        frames.append(frame)
    Image.save_all("moving.gif", frames, duration=50, loop=0)
    print(len(frames), frames[19].to_array(u8)[60, 105, :])
```

It prints:

```text
20 [255 165   0]
```

`image.save("still.gif")` writes one picture.

`Image.open("moving.gif", page=3)` gives the picture that is seen fourth. Most files, those of
`save_all` too, store only what changes from one picture to the next. `page` gives the whole of what
is seen, as a web browser shows it: the earlier pictures under it, and nothing where there is none.
Such a picture comes in mode `"RGBA"`, and one that fills the frame by itself in mode `"P"`. How
long it is shown is not kept.

`Image.open_all("moving.gif")` gives them all in a list, so `for frame in Image.open_all(path):`
goes over them and `len` counts them. The pages of a TIFF file and the pictures of an animated WebP
file come the same way. All are in memory at once, so `max_pixels` counts the pixels of all
together.

## Cost

A picture takes its samples and nothing more: 72 MB for 24 million 8-bit RGB pixels, twice that in
16 bits and four times in float. `to_array`, `fromarray` and `convert` make a copy, in one pass.

Photographs of that size take 0.50 seconds to open as PNG on 4 cores and 0.53 on one, where Pillow
takes 0.65. A drawn picture opens in half that time or less. Saving takes about 1 second, where
Pillow takes 5 to 8 ([the benchmark](../../bench/images/README.md)). It uses every core: on one it
takes about 2.8 seconds. `compress_level=1` is faster and gives a larger file.

JPEG photographs of 24 million pixels and 4 MB open in 0.09 seconds on 4 cores and 0.21 on one, of
11 MB in 0.18 and 0.47, and progressive ones of 4 MB in 0.37 and 0.46. Pillow, which uses one core,
takes 0.09, 0.15 and 0.24. From 100 KB on, every core reads some of a file's rows; the scans
of a progressive one are read one after another.

Shrinking it to 1500 by 1000 takes 0.04 seconds with `BICUBIC` and 0.05 with `LANCZOS` on 4 cores,
and enlarging the result back 0.05 and 0.07. Rotating it takes 0.3 seconds with `BICUBIC`.
On one core, enlarging a colour picture to 24 million pixels with `BICUBIC` takes 0.16 seconds, a
grey one 0.04, and one with alpha 0.37.

Pasting a colour picture of that size through a mask, as `composite` does, takes 0.08 seconds on one
core and 0.03 on 4, `blend` 0.05 and 0.02, and `offset` 0.02 and 0.01. The rows of a mask that are
mostly empty cost about as much as what they let through.

## Differences from Pillow

- **An animation is saved by `Image.save_all(fp, frames, ...)`**, where Pillow has
  `frames[0].save(fp, save_all=True, append_images=frames[1:], ...)`. Each frame keeps its own table
  of colours.
- **JPEG, PNG and WebP photographs are turned upright**, as TIFF files are, where Pillow needs
  `ImageOps.exif_transpose`. The width and the height can then be swapped against
  Pillow's; `upright=False` leaves them.
- **The limit on the size is an argument**, `max_pixels`, where Pillow has the global
  `Image.MAX_IMAGE_PIXELS`. **A page of a TIFF file or a picture of an animation is one too**,
  `page=1`, where Pillow has `image.seek(1)`. `Image.open_all(fp)` lists them all, as
  `ImageSequence.Iterator` goes over them.
- **TIFF is compressed**, with deflate, where Pillow stores it plainly unless told otherwise.
- **JPEG pixels are near Pillow's, not equal:** within 4 of 255 steps, and half a step on average,
  as the standard allows. Files with a quarter of the colour samples (4:1:1, rare), and pictures up
  to 4 pixels wide with half of them, can differ by up to 60 steps at sharp colour edges, where
  Pillow repeats a sample and `images` draws a line between two.
- **WebP files with loss are of another size than Pillow's**, about as large on average at the same
  `quality`, and a little nearer to the picture.
- **An animation is read as web browsers show it.** Pillow fills the empty part of a frame with the
  file's background colour.
- **An icon file holds one picture**, the one saved, where Pillow adds smaller copies.
- **XBM draws its set bits in black**, X11's foreground, as web browsers do. Pillow shows them
  white, so the same file is the other way round there.
- **16-bit colour is kept.** Pillow opens such a file as 8-bit without saying so, and has no mode
  for it.
- **16 bits become 8 by scaling.** Pillow cuts 16-bit grey off at 255, so 1000 of 65535 becomes
  white; here it becomes 4.
- **Floats run from 0 to 1.** Pillow's float grey keeps the numbers it was given, commonly 0 to 255.
- **Grey has a channel dimension.** `to_array` gives height by width by 1, where NumPy's `asarray`
  of a Pillow image gives height by width. The compiler must know how many dimensions an array has,
  and only the file says whether it is grey.
- **`to_array` of a picture with a palette gives its colours.** `asarray` of a Pillow image gives
  the indexes, which are `image.indexes()` here. `getpalette` is `image.palette()`, an array.
- **`convert("P")` chooses the palette for the picture**, as `quantize` does, where Pillow takes 216
  fixed colours and scatters the error over the pixels.
- **A picture with a palette is resized and rotated as colours**, unless the filter is `NEAREST`.
  Pillow takes `NEAREST` for it whatever you ask for. Drawn on or pasted into, it becomes colours,
  where Pillow looks for the nearest in the palette.
- Pillow's mode `"1"` does not exist here.
- **There is no mode `"F"`**, since `"L;F"` runs from 0 to 1.
- **No picture is in `"HSV"`, `"LAB"`, `"CMYK"` or `"YCbCr"`.** `decompose(image, Model.HSV)` in
  [`images.filters`](image-colors.md#colours-taken-apart) gives the channels as grey pictures, and
  `compose` puts them together. They are rounded, where Pillow cuts off, so they can be 1 more.

- **Shapes are drawn on the image itself**, `image.line(...)`, where Pillow draws them through an
  `ImageDraw.Draw(image)` object, which would have to keep hold of the image. A colour's numbers
  must be as many as the picture's channels, and in range: Pillow draws `fill=255` on a colour
  picture in red, and cuts 300 to 255. `"hsl(...)"` and `"hsv(...)"` are not read yet. Points are
  whole numbers, and `line` has no `joint`. `offset` is a method, where Pillow has
  `ImageChops.offset`.
- **`getpixel` gives a list**, one number long for grey, where Pillow gives a tuple or a number.
  `putpixel` takes a list, a tuple or a number. `getextrema` and `getcolors` give lists likewise,
  for grey too, and `getcolors` puts the most frequent colour first, where Pillow promises no order.
- **A clear `fillcolor` of `rotate` is what was asked for.** Pillow changes its colours when it is
  neither opaque nor turned with `NEAREST`. The one of `transform` is the same.
- **`rounded_rectangle` draws every shape.** Pillow raises an error when some corners are straight and
  the round ones fill a side.
- **`regular_polygon` takes the circle as three numbers**, `(x, y, radius)`, not `((x, y), radius)`.
- **There is no `show`.** Save the picture and open the file in a viewer.

Smaller ones: `Resampling` is imported from `images`, where Pillow has `Image.Resampling`; `resize`
has no `reducing_gap`, and `thumbnail` weighs every pixel, as Pillow's does with
`reducing_gap=None`, which can differ by a few steps from what `thumbnail` gives there without it;
`reduce` has no `box`; `transform` has no `Transform.MESH`, so each part of a mesh is a call with
`QUAD` and a `paste`; `getchannel` takes a channel's name, not its number; `point` takes a function,
not a table; `format` stays with the picture that `open` gives, and the ones made from it have
`None`, as in Pillow; pixels come from `image.to_array(u8)` rather than `numpy.asarray(image)`; a
transparent colour becomes an alpha channel, where Pillow puts it in `image.info`; and `fromarray`
raises `ValueError`, not `TypeError`, for too many channels.

## How it is checked

`crates/driver/tests/build/images.rs` opens 155 PNG files of every colour type and depth, converts
each to all 12 modes, and compares the samples with Pillow's for the 8-bit modes and with NumPy's
for the others. It saves each in the 8 modes PNG holds and opens it again. All 65,536 16-bit values
are changed to the other types and back. Pictures of noise are resized with every filter, turned,
cropped and pasted in 619 cases: Pillow's 8-bit results are met exactly, and its 16-bit and float
ones to one step and to the rounding of `f32`. 617 lines, rectangles and ellipses
and 821 arcs, chords, slices of a pie and polygons, which reach past every side, cover exactly Pillow's pixels, as
400 polygons of equal sides do, and every colour name gives Pillow's
samples. JPEG and TIFF files with each of the eight notes are turned as Pillow turns them, and TIFF
gives all 12 modes back exactly. 424 files of the older formats, written byte by byte from their
specifications, open as the pictures they were made from. `getchannel` and `putalpha` are compared
with the samples in all 12 modes, and a change under a locked alpha with what GIMP 3.2.2 gives.
Animations are read back by a second
decoder, exactly when a frame has at most 256 colours. Every program on this page is run.

`crates/driver/tests/build/images_damaged.rs` saves a picture in 17 formats, cuts each file off at
every length and changes bytes in 400 copies of each: all open or raise `OSError`. Pictures without
pixels, floats that are not numbers and settings at the ends of their types give a picture or a
`ValueError`. Before the test was written, the same was done with 236,000 damaged pictures and
112,000 damaged fonts, brushes, palettes and layered files, and with a part of them under
Valgrind.
