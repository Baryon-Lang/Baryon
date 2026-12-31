# Coming from Pillow

Baryon's `images` library has Pillow's names, so most of what you know carries over. This page goes
through the jobs of Pillow's tutorial, each as a program you can run, and lists what is written
another way. The library is a **preview**, which [1.0.0 does not
promise](../reference/README.md#what-100-promises) to keep as it is: a later release may change its
names and forms.

Two things change in every program. The import is `from images import Image`, not `from PIL import
Image`. And the statements go in a function `main`, whose first line says which errors may end the
program: `OSError` for a file that cannot be read, `ValueError` for a setting that makes no sense.

## Open, look, shrink, save

The programs here draw their own picture first, so that they run as they are. Yours start at
`Image.open`.

File `open/main.byn`:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    drawing = Image.new("RGB", (640, 480), "skyblue")
    drawing.ellipse((400, 60, 500, 160), fill="gold")
    drawing.save("beach.png")

    with Image.open("beach.png") as photo:
        print(photo.format, photo.size, photo.mode)
        photo.thumbnail((128, 128))
        photo.save("beach-small.jpg", quality=90)
        print(photo.size, photo.getpixel((90, 22)))
```

```text
$ baryon run open
PNG (640, 480) RGB
(128, 96) [255, 215, 0]
```

The end of the name says the kind of file, or `photo.save(path, "JPEG")` does.

For a whole folder, go over `os.listdir`. An `except` passes over what is no picture:

File `folder/main.byn`:

```python
import os

from images import Image


def main() -> Raises[None, OSError | ValueError]:
    os.makedirs("photos", exist_ok=True)
    Image.new("RGBA", (300, 200), "teal").save("photos/a.png")
    Image.new("L", (90, 90), 128).save("photos/b.tif")
    Array([u8(1), u8(2)]).tofile("photos/notes.dat")

    for name in sorted(os.listdir("photos")):
        try:
            photo = Image.open("photos/" + name)
        except OSError:
            print("no picture:", name)
            continue
        small = photo.convert("RGB")
        small.thumbnail((64, 64))
        small.save("photos/" + name[:-4] + ".jpg", quality=80)
        print(name, photo.mode, photo.size, "to", small.size)
```

```text
$ baryon run folder
a.png RGBA (300, 200) to (64, 43)
b.tif L (90, 90) to (64, 64)
no picture: notes.dat
```

## Cut, turn, join

File `joined/main.byn`:

```python
from images import Image, ImageOps, Transpose


def side_by_side(left: Image, right: Image) -> Raises[Image, ValueError]:
    """The two pictures on one sheet, which is clear where neither reaches."""
    sheet = Image.new("RGBA", (left.width + right.width, max(left.height, right.height)))
    sheet.paste(left)
    sheet.paste(right, (left.width, 0))
    return sheet


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (400, 300), "navy")
    photo.rectangle((0, 0, 199, 299), fill="orange")

    # A box is the left, upper, right and lower edge.
    box = (150, 100, 250, 200)
    region = photo.crop(box).transpose(Transpose.ROTATE_180)
    photo.paste(region, box)
    print(photo.getpixel((160, 150)), photo.getpixel((10, 10)))

    r, g, b = photo.split()
    swapped = Image.merge("RGB", (b, g, r))
    sheet = side_by_side(photo, swapped.rotate(90, expand=True))
    print(sheet.size, sheet.getpixel((-1, -1)), sheet.getpixel((410, 390)))

    size = (100, 150)
    print(ImageOps.contain(photo, size).size, ImageOps.cover(photo, size).size)
    print(ImageOps.fit(photo, size).size, ImageOps.pad(photo, size, color="white").size)
```

```text
$ baryon run joined
[0, 0, 128] [255, 165, 0]
(700, 400) [0, 165, 255, 255] [0, 165, 255, 255]
(100, 75) (200, 150)
(100, 150) (100, 150)
```

## Change the colours

`point` takes a function, a `lambda` or the name of one defined with `def`, not a table of 256
numbers. For arithmetic on every pixel the array is the shortest way, and the compiler turns it into
one fast loop. It is also where `numpy.asarray(photo)` goes: `photo.to_array(u8)`.

File `colors/main.byn`:

```python
from images import Image, ImageEnhance, ImageFilter


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (200, 100), (90, 120, 60))
    photo.rectangle((50, 20, 99, 79), fill="#c82828")

    print(photo.filter(ImageFilter.DETAIL).size)
    print(ImageEnhance.Contrast(photo).enhance(1.3).getpixel((0, 0)))

    # Darken what is not red: a mask from one channel, and a paste through it.
    r, g, b = photo.split()
    mask = r.point(lambda v: 255 if v > 100 else 0)
    result = photo.point(lambda v: v * 0.7)
    result.paste(photo, None, mask)
    print(result.getpixel((0, 0)), result.getpixel((60, 40)))

    pixels = photo.to_array(f32)
    grey = pixels.mean(axis=2)
    Image.fromarray(grey).convert("L").save("grey.png")
    print(Image.open("grey.png").getpixel((0, 0)))
```

```text
$ baryon run colors
(200, 100)
[86, 125, 47]
[63, 84, 42] [200, 40, 40]
[90]
```

## Animations

File `animation/main.byn`:

```python
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    frames: list[Image] = []
    for i in range(5):
        frame = Image.new("RGB", (60, 40), "black")
        frame.ellipse((10 * i, 10, 10 * i + 15, 25), fill="yellow")
        frames.append(frame)
    Image.save_all("ball.gif", frames, duration=100, loop=0)

    found = Image.open_all("ball.gif")
    print(len(found), found[4].convert("RGB").getpixel((47, 17)))
```

```text
$ baryon run animation
5 [255, 255, 0]
```

## What is written another way

The compiler knows Pillow's names. Where one is missing here, its error says what to write.

| Pillow | Baryon |
| --- | --- |
| `Image.Transpose.ROTATE_90`, `Image.Resampling.LANCZOS` | `from images import Transpose, Resampling`, then the same without `Image.` |
| `numpy.asarray(image)` | `image.to_array(u8)`, always height by width by channels |
| `image.point(lambda v: v > 100 and 255)` | `image.point(lambda v: 255 if v > 100 else 0)`: the function gives a number |
| `image.load()[x, y]`, `image.getpixel((x, y))` | `image.getpixel((x, y))`, a list of numbers, one of grey too |
| `ImageDraw.Draw(image).line(...)` | `image.line(...)`, and `rectangle`, `rounded_rectangle`, `ellipse`, `arc`, `chord`, `pieslice`, `polygon`, `regular_polygon` and [`text`](../reference/image-text.md#writing-on-a-picture) |
| Smooth edges, curves | [`images.paths`](../reference/image-paths.md) |
| `ImageFont.truetype(...)`, `ImageFont.load_default(20)` | `Font.truetype(...)` and `Font.default(20.0)`, from [`images.fonts`](../reference/image-text.md) |
| `draw.textlength(text, font)`, `draw.textbbox((0, 0), text, font)` | `font.getlength(text)`, `font.getbbox(text)` |
| `fill=255` on a picture in colour | `fill="red"`, or `fill=(255, 0, 0)`: a number alone is for grey |
| `colors.sort(reverse=True)` after `getcolors()` | Nothing: the most frequent colour comes first |
| `image.seek(1)`, `ImageSequence.Iterator(image)` | `Image.open(path, page=1)`, `Image.open_all(path)` |
| `frames[0].save(path, save_all=True, append_images=...)` | `Image.save_all(path, frames)`, with `duration=[80, 600]` for times of their own |
| `image.info["duration"]`, `image.info["loop"]` | `timing(path)` from [`images.animation`](../reference/image-animation.md#the-times-of-a-file) |
| `image.convert("HSV").split()`, `Image.merge("HSV", bands)` | `decompose(image, Model.HSV)`, `compose(parts, Model.HSV)`, from [`images.filters`](../reference/image-colors.md#colours-taken-apart) |
| `image.save(buffer)` after `buffer = io.BytesIO()` | `image.save(buffer, format="PNG")`, always with its `format` |
| `ImageOps.exif_transpose(image)` | Nothing: `Image.open` turns a photo upright |
| `image.transform(size, Image.Transform.AFFINE, data)` | `from images import Transform`, then the same without `Image.`; a list of numbers as `Array(data)` |
| `image.show()` | `image.save("look.png")`, and open the file |

16-bit and float pictures keep their depth through every step, where Pillow turns 16-bit colour into
8 bits as it opens the file. [Differences from Pillow](../reference/images.md#differences-from-pillow)
has the rest.

## Where to go on

[Images](../reference/images.md) is the reference of `Image`, and [Pillow's filters and
tools](../reference/image-pillow.md) of `ImageFilter`, `ImageOps`, `ImageEnhance`, `ImageChops` and
`ImageStat`.
[Image filters and layers](../reference/image-filters.md) has what Pillow lacks: filters that work
on light, layers and selections.
