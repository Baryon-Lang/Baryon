# Pillow's filters and tools

Five modules hold what Pillow keeps beside `Image`, under its names: `images.ImageFilter` the
filters, `images.ImageOps` ready-made changes, `images.ImageEnhance` four sliders,
`images.ImageChops` sums of two pictures, and `images.ImageStat` measures of one. A program from
Pillow's tutorial needs `from images import` where it had `from PIL import`, and 8-bit results are
Pillow's to the last step. They are a **preview**: a later release may change their names and forms.

```python
from images import Image, ImageEnhance, ImageFilter, ImageOps


def main() -> Raises[None, OSError | ValueError]:
    ramp: Array[u8, 3] = Array.zeros((60, 90, 3), u8)
    for column in range(90):
        ramp[:, column, 0] = u8(column * 2)
        ramp[:, column, 1] = u8(100)
    photo = Image.fromarray(ramp)

    print(photo.filter(ImageFilter.GaussianBlur(4)).getpixel((0, 0)))
    print(ImageEnhance.Contrast(photo).enhance(1.5).getpixel((89, 0)))
    print(ImageOps.fit(photo, (40, 40)).size, ImageOps.contain(photo, (40, 40)).size)
    print(ImageOps.expand(photo, border=5, fill="white").getpixel((0, 0)))
```

It prints:

```text
[4, 100, 0]
[224, 107, 0]
(40, 40) (40, 27)
[255, 255, 255]
```

**They work on the numbers in the file**, sRGB as they are, as Pillow does. `images.filters` has
[finer tools for the same jobs](image-filters.md) that work on light, in every depth, and leave the
alpha alone. Take these to get a Pillow program's results, and those for new work.

## Filters

`image.filter(...)` takes one of these and gives a new picture. The ready-made ones are constants:

| Constant | Does |
| --- | --- |
| `BLUR`, `SMOOTH`, `SMOOTH_MORE` | Blur, the last two lightly |
| `SHARPEN`, `DETAIL`, `EDGE_ENHANCE`, `EDGE_ENHANCE_MORE` | Sharpen, more or less |
| `CONTOUR`, `FIND_EDGES` | Draw the edges, dark on white or bright on black |
| `EMBOSS` | A relief lit from one corner |

Those with settings are called:

| Filter | Does |
| --- | --- |
| `GaussianBlur(radius=2)` | A blur whose standard deviation is `radius` pixels, made of three box blurs |
| `BoxBlur(radius)` | The mean of the square that reaches `radius` pixels to each side |
| `UnsharpMask(radius=2, percent=150, threshold=3)` | Sharpens: adds `percent` of what a blur takes away, where that is more than `threshold` |
| `MedianFilter(size=3)` | The middle value of a square of `size` by `size` pixels, which removes specks |
| `MinFilter(size=3)`, `MaxFilter(size=3)` | The smallest or largest value in it, which grows dark or bright parts |
| `RankFilter(size, rank)` | The value at `rank` in order, 0 for the smallest |
| `ModeFilter(size=3)` | The value found most often in it |
| `Kernel(size, kernel, scale=None, offset=0)` | The sum with weights of your own, for a size of `(3, 3)` or `(5, 5)` |

A radius may have a fraction, and both blurs take two, `GaussianBlur((8, 0))`, for across and down.
The time of a blur, and of `MinFilter` and `MaxFilter`, does not grow with its size. All take
pictures of 8 and 16 bits. Those by rank and `Kernel` take floats too, and `ModeFilter` 8 bits only.
A setting that makes no sense, such as an even `size`, raises `ValueError`.

**A program can write its own filter**: a class with the trait `Filter` and a method `filter`.

```python
from images import Filter, Image, ImageFilter


class Threshold(Struct, Filter):
    """Black below `level`, white from it on."""

    level: int

    def filter(self, image: Image) -> Raises[Image, ValueError]:
        """The picture in two colours."""
        pixels = image.convert("L").to_array(u8)
        out = pixels.copy()
        for row in range(pixels.shape[0]):
            for column in range(pixels.shape[1]):
                out[row, column, 0] = u8(255) if int(pixels[row, column, 0]) >= self.level else u8(0)
        return Image.fromarray(out)


def main() -> Raises[None, ValueError]:
    pixels: Array[u8, 2] = Array.zeros((9, 9), u8)
    pixels[4, 4] = u8(200)
    pixels[:, 7:] = u8(120)
    image = Image.fromarray(pixels)
    clean = image.filter(ImageFilter.MedianFilter(3))
    print(clean.getpixel((4, 4)), clean.getpixel((8, 4)))
    print(image.filter(Threshold(100)).getpixel((8, 4)))
    weights = [0.0, 1.0, 0.0, 1.0, 4.0, 1.0, 0.0, 1.0, 0.0]
    print(image.filter(ImageFilter.Kernel((3, 3), weights)).getpixel((4, 4)))
```

```text
[0] [120]
[255]
[100]
```

## Whole-picture changes

`images.ImageOps` has functions that take a picture first and give a new one.

| Function | Gives |
| --- | --- |
| `contain(image, size, method=Resampling.BICUBIC)` | The picture as large as fits in `size`, proportion kept |
| `cover(image, size, method=...)` | Just large enough to cover `size`, proportion kept |
| `fit(image, size, method=..., bleed=0.0, centering=(0.5, 0.5))` | Exactly `size`, with what does not fit cut off |
| `pad(image, size, method=..., color=None, centering=(0.5, 0.5))` | Exactly `size`, with bars where there is no picture |
| `scale(image, factor, resample=...)` | `factor` times as wide and high |
| `expand(image, border=0, fill=None)` | A border around it |
| `crop(image, border=0)` | A border taken off |
| `flip(image)`, `mirror(image)` | Upside down; left and right swapped |
| `grayscale(image)`, `invert(image)` | In grey; the negative |
| `autocontrast(image, cutoff=0, ignore=None, mask=None, preserve_tone=False)` | Each channel stretched from black to white, `cutoff` percent of it left out |
| `equalize(image, mask=None)` | Each channel's values spread evenly |
| `posterize(image, bits)` | Only the first `bits` of 8 bits |
| `solarize(image, threshold=128)` | Values from `threshold` on turned to their negative |
| `colorize(image, black, white, mid=None, blackpoint=0, whitepoint=255, midpoint=127)` | A grey picture in colours from `black` to `white` |

`border` is one number, `(across, down)` or `(left, top, right, bottom)`. The last five take 8-bit
pictures and raise `ValueError` for deeper ones; `levels`, `curves` and `equalize` of
[`images.filters`](image-colors.md) take those. Pillow refuses alpha in these and in `invert`. Here
the colours change and the alpha stays.

## Sliders

`ImageEnhance.Color(image)`, `Contrast`, `Brightness` and `Sharpness` each give an `Enhancer`, whose
one method is `enhance(factor)`: 1 gives the picture as it is, 0 one without the property, and more
than 1 more of it. 0 is a grey picture, one flat grey, black, or a light blur. All depths work, and
the alpha stays.

## Sums of two pictures

`images.ImageChops` works on two pictures of one mode, sample by sample, alpha too: `add` and
`subtract` with `scale` and `offset`, `multiply`, `screen`, `difference`, `lighter` and `darker`.
`invert(image)` gives the negative and `offset(image, xoffset, yoffset=None)` moves a picture round.
Two sizes give the smaller width and height. Finding what changed between two pictures:

```python
from images import Image, ImageChops


def main() -> Raises[None, ValueError]:
    before = Image.new("RGB", (100, 80), "white")
    after = before.copy()
    after.rectangle((20, 30, 39, 49), fill="red")
    print(ImageChops.difference(before, after).getbbox())
```

```text
(20, 30, 40, 50)
```

[`with_layer`](image-filters.md) of `images.layers` has 33 ways to mix two pictures, which count by
alpha and take every depth.

## Measures of a picture

`ImageStat.Stat(image, mask=None)` measures each channel. Every field is a list with an entry for
each: `count`, `sum`, `sum2` (the sum of the squares), `mean`, `median`, `rms`, `var`, `stddev` and
`extrema`, the smallest and the largest sample. With `mask`, a grey picture of the same size, only
the pixels count where it is not black. This tells how far two pictures are apart:

```python
from images import Image, ImageChops, ImageStat


def main() -> Raises[None, ValueError]:
    before = Image.new("RGB", (100, 80), "white")
    after = before.copy()
    after.rectangle((20, 30, 39, 49), fill=(255, 0, 0))
    stat = ImageStat.Stat(ImageChops.difference(before, after))
    print(stat.mean, stat.extrema)
    print(f"{stat.rms[1]:.2f} {stat.median[1]}")
```

```text
[0.0, 12.75, 12.75] [(0, 0), (0, 255), (0, 255)]
57.02 0
```

The samples are counted as they are, 0 to 255, or to 65535 in 16 bits. A float picture raises
`ValueError`, and its array has the same: `image.to_array(f32).mean()`. So does a picture of which
no pixel counts, where Pillow gives a median of 255.

## Differences from Pillow

- `ImageFilter.Color3DLUT` and `MultibandFilter` are missing, and so are `ImageOps.deform` and
  `exif_transpose`. `Image.open` turns a photo upright by itself, and
  [`exif_in`](image-exif.md) reads the notes that `getexif` does.
- Colours are text in these modules, `"red"` or `"#ff0000"`, never numbers.
- A size below 1 raises `ValueError`, where some of Pillow's functions give an empty picture. So
  does a `cutoff` outside 0 to 100.
- `ImageChops` has not the functions for mode `"1"`, the modulo sums, or `blend`, `composite`,
  `constant`, `duplicate`, `hard_light`, `soft_light` and `overlay`: `Image.blend`, `Image.new`,
  `image.copy()`, `Image.composite` and `with_layer` do those.

## How it is checked

`crates/driver/tests/build/images_pillow.rs` runs 443 calls on pictures of noise in grey, in colour
and with alpha, and each result has the checksum of Pillow 13.0.0's. So have those of `reduce`,
`rotate`, `composite`, `alpha_composite`, a matrix and shapes in colours of numbers, and
`getcolors`, `getextrema` and `ImageStat` print Pillow's numbers. Pictures of 16 bits and floats
give the 8-bit results to within one or two of 255 steps, and every error is tried. Every program on
this page is run.
