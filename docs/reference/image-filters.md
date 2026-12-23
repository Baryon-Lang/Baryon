# Image filters and layers

`images.filters` changes how a picture from [`images`](images.md) looks, with the adjustments of
GIMP's Colors menu and the effects of its Filters menu. `images.layers` lays one picture on another
through a blend mode. Both are a first draft of six filters and one function for layers; the rest
follow in [roadmap](../../ROADMAP.md) 4.8.

| Name | What it does |
| --- | --- |
| [`levels(image, low_input=0.0, high_input=1.0, gamma=1.0, low_output=0.0, high_output=1.0)`](#adjusting-colours) | Stretches a range of brightness over another |
| [`brightness_contrast(image, brightness=0.0, contrast=0.0)`](#adjusting-colours) | Makes it brighter and its contrast stronger |
| [`hue_saturation(image, hue=0.0, saturation=0.0, lightness=0.0)`](#adjusting-colours) | Turns the hues and makes colours stronger or paler |
| [`gaussian_blur(image, radius=2.0, exact=False)`](#blurring-and-sharpening) | Puts it out of focus |
| [`median_blur(image, radius=3)`](#blurring-and-sharpening) | Removes specks and keeps edges |
| [`unsharp_mask(image, radius=3.0, amount=0.5, threshold=0.0)`](#blurring-and-sharpening) | Sharpens it |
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
([light is not linear in these numbers](images.md#pixels-as-numbers)). The blurs, sharpening,
brightness and layers turn them into light, work on that and turn it back, as GIMP does. Levels and
hue-saturation work on the numbers themselves, as GIMP does too.

## Adjusting colours

Brightness runs from 0, black, to 1, white, whatever the mode.

- `levels` makes `low_input` as dark as `low_output` and `high_input` as bright as `high_output`.
  What is outside goes further, and an 8-bit or 16-bit picture clips it. `gamma` above 1 brightens
  the middle. With the two inputs the wrong way round it makes a negative.
- `brightness_contrast` takes two settings from -1 to 1. A brightness of 1 goes half the way to
  white. A contrast of -1 leaves one grey, and 1 leaves only black and white.
- `hue_saturation` turns every hue by `hue` degrees, so that 120 makes red green. A `saturation` of
  -1 leaves greys and 1 doubles it, as far as it goes. `lightness` goes to white at 1 and to black
  at -1.

## Blurring and sharpening

`radius` is in pixels. For `gaussian_blur` and `unsharp_mask` it is the standard deviation, as in
Pillow's `GaussianBlur`, and the blur reaches about three times as far. For `median_blur` it is the
radius of the circle looked at. The edge pixels repeat outwards.

- `gaussian_blur` takes about the same time at any radius. From a radius of 1 it uses a fast filter
  in place of the Gaussian, as GIMP does. In a test photograph the two differed by 0.04 of 255 steps
  on average at a radius of 1, 0.16 at 5 and 0.4 at 50, and by 1.5, 5 and 11 at most, at sharp
  edges.
- With `exact=True` it uses the Gaussian itself, cut at 5 deviations, where what is left out is less
  than one step of a 16-bit picture. Measurements should use it. The time grows with the radius.
- `median_blur` replaces each sample by the middle one of its circle. Its time grows with the
  radius for 8-bit and 16-bit pictures, and with its square for float ones, which take many times as
  long.
- `unsharp_mask` adds `amount` times the difference from a blurred copy. `threshold` leaves alone
  what differs less than it, such as noise in a sky.

Blurring light and not numbers shows at bright points: a lamp spreads into a glow as in a camera.
Pillow blurs the numbers, and its glow is darker.

## Laying one picture on another

`with_layer(image, layer, mode, opacity)` puts `layer`, of the same size, on `image`. `opacity`
from 0 to 1 is how much of it shows, and each pixel of it also counts by its alpha. `mode` is one of
the 33 modes of `Blend`, with GIMP's names:

| Modes | What they do |
| --- | --- |
| `NORMAL` | Covers |
| `LIGHTEN`, `LUMA_LIGHTEN`, `SCREEN`, `DODGE`, `ADDITION` | Lighten |
| `DARKEN`, `LUMA_DARKEN`, `MULTIPLY`, `BURN`, `LINEAR_BURN` | Darken |
| `OVERLAY`, `SOFT_LIGHT`, `HARD_LIGHT`, `VIVID_LIGHT`, `PIN_LIGHT`, `LINEAR_LIGHT`, `HARD_MIX` | Darken the dark and lighten the light |
| `DIFFERENCE`, `EXCLUSION`, `SUBTRACT`, `GRAIN_EXTRACT`, `GRAIN_MERGE`, `DIVIDE` | Compare or combine the two |
| `HSV_HUE`, `HSV_SATURATION`, `HSV_VALUE`, `HSL_COLOR` | Take one part of the layer's colour |
| `LCH_HUE`, `LCH_CHROMA`, `LCH_COLOR`, `LCH_LIGHTNESS`, `LUMINANCE` | The same, by how colours look to the eye |

With a `selection` the layer shows only there. [Image selections](image-selections.md) has those,
and limits any filter to a part of the picture as well.

`NORMAL` also fills in where `image` is clear. Every other mode changes only what is there. Half a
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
| A share outside its range, a `radius` or `threshold` below 0, a `gamma` of 0 or less, two equal inputs, or a setting that is infinite or not a number | `ValueError`, which names the setting |
| A layer of another size | `ValueError`: `images do not match` |

## Cost

On 4 cores, a photograph of 24 million 8-bit pixels takes 0.4 seconds for `levels` and
`brightness_contrast`, 1.0 for `gaussian_blur` at any radius with 0.6 GB of memory, 1.9 for
`unsharp_mask` with 1.2 GB, 2.1 for `hue_saturation`, and 0.7 for `with_layer` with 0.6 GB. A 16-bit
picture takes somewhat longer. A float one takes several times as long for the first two, since it
has too many samples for a table.

Seconds of a Gaussian blur on one core, for standard deviations of 1, 5 and 50 pixels:

| | 1 | 5 | 50 |
| --- | --- | --- | --- |
| `gaussian_blur` | 2.9 | 2.9 | 2.8 |
| `gaussian_blur`, `exact=True` | 2.5 | 4.7 | 29 |
| Pillow 13's `GaussianBlur`, which blurs the numbers by repeated box blurs | 0.9 | 1.2 | 1.5 |
| SciPy 1.18's `gaussian_filter`, on the numbers | 1.6 | 3.2 | 26 |

On one core Pillow's blur is two to three times as fast. `gaussian_blur` shares its work among all
cores, and on 4 it takes 1.0 second.

`median_blur` takes 1.7 seconds at its usual radius of 3 on 4 cores, and 4.3 on one, where SciPy's
`median_filter` takes 26 with the same circle and Pillow's `MedianFilter(7)`, a square, 22. A 16-bit
picture takes about twice as long.
