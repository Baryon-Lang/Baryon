# Image colours

`images.filters` changes the colours of a picture from [`images`](images.md) with the adjustments of
GIMP's Colors menu. [Image filters and layers](image-filters.md) has the blurs, sharpening and
layers of the same module. It is a **preview**: [1.0.0 does not
promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`levels(image, low_input=0.0, high_input=1.0, gamma=1.0, low_output=0.0, high_output=1.0, channel=None)`](#light-and-dark) | Stretches a range of brightness over another |
| [`curves(image, points, channel=None)`](#light-and-dark) | Changes brightness along a smooth curve |
| [`brightness_contrast(image, brightness=0.0, contrast=0.0)`](#light-and-dark) | Makes it brighter and its contrast stronger |
| [`exposure(image, stops=0.0, black=0.0)`](#light-and-dark) | Exposes it longer or shorter |
| [`posterize(image, count=3)`](#light-and-dark) | Leaves a few steps of brightness |
| [`threshold(image, low=0.5, high=1.0, grey=Grey.VALUE)`](#light-and-dark) | Black and white only |
| [`invert(image, as_light=False)`, `value_invert(image)`](#light-and-dark) | The negative, and one that keeps the hues |
| [`desaturate(image, grey=Grey.LUMINANCE)`](#into-greys) | Takes the colour away |
| [`mono_mixer(image, red=0.333, green=0.333, blue=0.333, preserve_luminosity=False)`](#into-greys) | Takes it away as through a coloured glass |
| [`hue_saturation(image, hue=0.0, saturation=0.0, lightness=0.0, around=None, overlap=0.0)`](#stronger-paler-and-turned) | Turns the hues and makes colours stronger or paler |
| [`saturation(image, scale=1.0)`](#stronger-paler-and-turned) | Makes them stronger or paler, and no lighter or darker |
| [`hue_chroma(image, hue=0.0, chroma=0.0, lightness=0.0)`](#stronger-paler-and-turned) | Turns and strengthens them by how they look to the eye |
| [`rotate_colors(image, source, destination, greys=None)`](#stronger-paler-and-turned) | Moves one range of hues onto another |
| [`color_balance(image, shadows, midtones, highlights, preserve_luminosity=True)`](#tints) | Tints dark, middling and bright parts, each on its own |
| [`color_temperature(image, original=6500.0, intended=6500.0)`](#tints) | Corrects for the light of a lamp |
| [`colorize(image, hue=180.0, saturation=0.5, lightness=0.0)`](#tints) | One hue for the whole picture |
| [`sepia(image, strength=1.0)`](#tints) | The browns of an old photograph |
| [`channel_mixer(image, red, green, blue, preserve_luminosity=False)`](#tints) | Makes each channel from all three |
| [`gradient_map(image, colors)`, `palette_map(image, colors)`](#other-colours-by-brightness) | Replaces brightness by colours |
| [`color_to_alpha(image, color="white", clear=0.0, opaque=1.0)`](#from-a-colour-to-transparency) | Makes a colour transparent |
| [`threshold_alpha(image, threshold=0.5)`, `semi_flatten(image, color="white")`](#half-clear-pixels) | Makes half clear pixels clear or solid |
| [`stretch_contrast(image, keep_colors=True, perceptual=False)`, `stretch_contrast_hsv(image)`](#by-themselves) | Spreads brightness over the full range |
| [`white_balance(image)`, `color_enhance(image)`, `equalize(image)`](#by-themselves) | Takes a tint away, strengthens colours, shows faint detail |
| [`shadows_highlights(image, shadows=0.5, highlights=0.0, radius=40.0)`](#photographs) | Opens dark parts and holds bright ones back |
| [`remove_red_eye(image, threshold=0.4)`](#photographs) | Takes the red of a flash out of eyes |
| [`alien_map(image, frequency=(1.0, 1.0, 1.0), phase=(0.0, 0.0, 0.0), keep=(False, False, False), in_hsl=False)`](#bands-of-strange-colours) | Turns slow changes into bands of colour |
| [`broadcast_safe(image, system=Broadcast.NTSC, change=TooHot.DARKEN)`](#colours-too-strong-for-television) | Changes colours that old television cannot carry |
| [`match_colors(image, sample)`](#other-colours-and-black-and-white) | Gives it the mood of another picture |
| [`local_threshold(image, radius=20.0, low=0.5, high=1.0)`](#other-colours-and-black-and-white) | Black and white, judged against what is around |
| [`decompose(image, model)`, `compose(parts, model)`](#colours-taken-apart) | Takes colours apart, and puts them together |

Each takes the picture first and gives a new one of the same mode, as
[the filters page explains](image-filters.md#modes-and-rounding). A **grey picture stays grey**, so
convert it to `"RGB"` first to colour it. An alpha stays as it is; only `color_to_alpha`,
`threshold_alpha` and `semi_flatten` change it.

## Working with it

This program makes a small chart of four colours in place of a photograph, and gives it a warm tint,
a blue tone and a heat map:

```python
from images import Image
from images.filters import color_balance, colorize, gradient_map


def chart() -> Raises[Image, ValueError]:
    """Four patches, 20 pixels wide: dark blue, green, skin and pale grey."""
    picture = Image.fromarray(Array.zeros((20, 80), u8)).convert("RGB")
    for i, color in enumerate(["#203060", "#408040", "#e0b090", "#d0d0d0"]):
        picture.rectangle((20 * i, 0, 20 * i + 19, 19), fill=color)
    return picture


def patches(image: Image) -> Raises[list[str], ValueError]:
    """The colour of each patch, written as in `chart`."""
    pixels = image.convert("RGB").to_array(u8)
    shown: list[str] = []
    for column in range(10, 80, 20):
        color = [int(pixels[10, column, channel]) for channel in range(3)]
        shown.append(f"#{color[0]:02x}{color[1]:02x}{color[2]:02x}")
    return shown


def main() -> Raises[None, ValueError]:
    photo = chart()
    print("before", patches(photo))
    print("warm  ", patches(color_balance(photo, highlights=(0.2, 0.0, -0.2))))
    print("blue  ", patches(colorize(photo, hue=210.0, saturation=0.4)))
    print("heat  ", patches(gradient_map(photo, ["black", "darkred", "orange", "white"])))
```

It prints:

```text
before ['#203060', '#408040', '#e0b090', '#d0d0d0']
warm   ['#23305d', '#4a853b', '#fbb075', '#f2d0ae']
blue   ['#25323b', '#5a7286', '#94bbd9', '#b9d0e4']
heat   ['#510000', '#b33900', '#ffb632', '#ffcd72']
```

## Light and dark

Brightness runs from 0, black, to 1, white, whatever the mode.

- `levels` makes `low_input` as dark as `low_output` and `high_input` as bright as `high_output`.
  What is outside goes further, and an 8-bit or 16-bit picture clips it. `gamma` above 1 brightens
  the middle. With the two inputs the wrong way round it makes a negative.
- `curves` takes a list of points, each a brightness and what it becomes, from dark to light, and
  draws a smooth curve through them. `[(0.0, 0.0), (0.4, 0.6), (1.0, 1.0)]` brightens the middle.
  The curve is level before its first point and after its last.
- Both take one channel alone with `channel="R"`, `"G"`, `"B"` or `"A"`, or `"L"` on a grey picture.
  `curves(photo, [(0.0, 0.0), (1.0, 0.9)], channel="B")` makes a photo warmer.
- `brightness_contrast` takes two settings from -1 to 1. A brightness of 0.5 goes half the
  way to white and -0.5 half the way to black. A contrast of 0.5 makes the light three times as far
  from middle grey, -0.5 a third as far; -1 leaves one grey, and 1 only black and white. The factor
  is `(1 + contrast) / (1 - contrast)`.
- `exposure` counts in stops of a camera. Each doubles the light, so 1.0 shows twice as much, and
  -1.0 half. `black` is the light that becomes black.
- `posterize` leaves `count` steps in each channel.
- `threshold` makes white what lies from `low` to `high` and black the rest. `grey` says how light
  a colour is, as in [the next section](#into-greys).
- `invert` turns each number round, so that red becomes cyan. `value_invert` makes dark colours
  bright and bright ones dark and keeps their hues. `invert(photo, as_light=True)` turns the light
  round in place of the numbers, GIMP's Linear Invert.

`levels`, `curves`, `posterize`, `threshold` and the two negatives work on the sRGB numbers that a
file holds. `brightness_contrast` and `exposure` work on light. All but
`brightness_contrast` [give what GIMP gives](#what-differs-from-gimp).

## Into greys

`Grey` has the five ways to say how light a colour is:

| Way | What it takes | Pure red, green and blue give |
| --- | --- | --- |
| `LUMINANCE` | The light it sends to the eye | 130, 220, 70 |
| `LUMA` | The same weights on the sRGB numbers | 57, 183, 15 |
| `LIGHTNESS` | The mean of the largest and the smallest number | 128, 128, 128 |
| `AVERAGE` | The mean of the three | 85, 85, 85 |
| `VALUE` | The largest | 255, 255, 255 |

`desaturate` uses `LUMINANCE` unless told otherwise, so a grey looks as light as the colour did.
`image.convert("L")` is Pillow's conversion, near `LUMA` with other weights. The picture keeps its
mode, so a colour picture then has three equal channels.

`mono_mixer` weighs the light of the three channels as you say. For a black and white photograph
with a dark sky, take much red and little blue.

## Stronger, paler and turned

Three functions make colours stronger. They differ in what stays:

- `hue_saturation` works on the sRGB numbers. A `saturation` of -1 leaves greys, and 1 doubles it as
  far as it goes. `hue` turns every colour, so that 120 makes red green. `lightness` goes to white
  at 1 and to black at -1. A colour can look lighter or darker afterwards. With `around`, only
  hues within 30 degrees of that one change: 0 for reds, 60 yellows, 120 greens, 180 cyans, 240
  blues, 300 magentas. `overlap` softens the ends of that range.
- `saturation` keeps the light of each pixel. `scale` 0 gives `desaturate`, and 2 doubles it.
- `hue_chroma` works in LCh, which follows the eye: as `hue` turns a colour it looks as light as
  before. `chroma` and `lightness` are added to scales of about 0 to 100.

`rotate_colors` moves the hues of one `HueRange`, which starts at a hue and sweeps some degrees on,
to the like places in another. `greys` gives greys a hue and a saturation, which they lack. It
follows GIMP's manual, but its results have not been compared with GIMP's.

## Tints

- `color_balance` moves red, green and blue by up to 1 either way, in the dark, middling and bright
  parts. It is what turns a photograph's shadows blue and its light warm. Each part fades smoothly
  into the next: with the lightness `L` from 0 to 1, the shadows count by `(1 - L) ** 2`, the
  midtones by `2 * L * (1 - L)` and the highlights by `L ** 2`. These are Bernstein's polynomials,
  which add up to 1, so the same amount in all three moves every colour alike.
- `color_temperature` takes the kelvins of the light the picture was taken in, `original`, and those
  to show it as, `intended`. For a room lit by lamps, `original=3000.0` takes the orange away.
- `colorize` gives everything one hue. `sepia` uses the weights in common use for an old photograph.
- `channel_mixer` takes, for each new channel, how much of the old red, green and blue goes into it.
  `preserve_luminosity` divides each three by their sum, so that white stays white.

## By themselves

These look at the whole picture and choose their own settings. They are quick to try, and a single
odd pixel can mislead them.

- `stretch_contrast` makes the darkest number 0 and the brightest 1. All channels stretch together
  unless `keep_colors=False`, which also takes away an even tint.
- `stretch_contrast_hsv` stretches brightness and strength of colour apart, and keeps the hues.
- `white_balance` stretches each channel after giving up the 0.05% of its pixels at either end, so
  that the brightest part becomes white and the darkest black. It is wrong for a picture that has
  neither.
- `color_enhance` spreads the strength of the colours, and keeps hue and lightness.
- `equalize` makes every brightness as common as any other. Faint detail shows, in no natural way.

## Photographs

`shadows_highlights` is for a face against a window or a wall in the sun. It judges by the
surroundings, a blur of `radius` pixels, whether a place is dark, and opens it there by a power of
its numbers. Fine detail keeps its contrast, which `levels` or `curves` would flatten. `shadows` and
`highlights` go from 0 to 1, and below 0 to -1 they do the opposite. A small `radius` flattens the
picture and leaves halos along edges; a quarter of the picture's side is not too large.

`remove_red_eye` makes the red of a pixel the mean of its green and blue, where it stands out by
more than `threshold`: `1 - max(green, blue) / red`, about 0.2 for skin and 0.6 or more for an eye
that the flash lit. Lips and red clothes are as red, so use it on a selection around the eyes:

```python
from images import Image
from images.filters import remove_red_eye, shadows_highlights
from images.selections import Selection


def main() -> Raises[None, OSError | ValueError]:
    # A dark face before a bright window, with an eye that the flash turned red.
    photo = Image.new("RGB", (200, 120), "#f0f0f0")
    photo.rectangle((0, 0, 119, 119), fill="#503828")
    photo.ellipse((50, 50, 60, 60), fill="#a02020")
    eye = Selection.ellipse(photo.size, (45, 45, 66, 66))
    photo = eye.apply(photo, remove_red_eye(photo))
    lit = shadows_highlights(photo, shadows=0.8, highlights=0.3, radius=20.0)
    for name, picture in [("before", photo), ("after", lit)]:
        pixels = picture.to_array(u8)
        print(name, "eye", pixels[55, 55, :], "face", pixels[20, 20, :])
        print(name, "window", pixels[60, 180, :])
```

It prints:

```text
before eye [32 32 32] face [80 56 40]
before window [240 240 240]
after eye [55 55 55] face [108  83  65]
after window [237 237 237]
```

## Other colours, and black and white

`match_colors` gives a picture the average colours of another and the spread around them. Two
photographs of like scenes in different light can so be made to belong together.

`local_threshold` compares each pixel with the brightness around it. This page is lit from one side:

```python
from images import Image
from images.filters import local_threshold, threshold


def main() -> Raises[None, ValueError]:
    page: Array[u8, 2] = Array.zeros((9, 200), u8)
    for column in range(200):
        page[:, column] = u8(240 - column)
        if column % 20 == 10:
            page[:, column] = u8((240 - column) // 2)
    scan = Image.fromarray(page)
    for name, result in [("threshold", threshold(scan)), ("local", local_threshold(scan, 8.0, 0.4))]:
        row = result.to_array(u8)[4, :, 0].copy()
        print(name, int((row == u8(0)).sum()), "of 200 are black, where 10 are strokes")
```

It prints:

```text
threshold 93 of 200 are black, where 10 are strokes
local 10 of 200 are black, where 10 are strokes
```

## Other colours by brightness

`gradient_map` and `palette_map` take a list of colours, each written
[as for drawing](images.md#drawing). Black gets the first and white the last. The first function
passes smoothly from one to the next, and the second takes the nearest without passages. Both go by
the light of a pixel. Colour maps for data are in [plotting](plotting.md).

## Bands of strange colours

`alien_map` sends each of red, green and blue through a sine wave, so that a slow change in the
picture becomes bands of colour. `frequency` says how many whole waves lie between 0 and full, up to
any number, and `phase` where on its wave the middle is, in degrees: 0 is on the way up, 90 at the
top, 180 on the way down. `keep` leaves some of the three as they are, and with `in_hsl` the three
are hue, saturation and lightness:

> new = 0.5 + 0.5 sin(2π · frequency · (old − 0.5) + phase)

## Colours too strong for television

Analogue television sends a colour as a wave on top of the brightness. A strong and light colour,
such as pure yellow, makes a signal that is too large, and it flickers or buzzes. GIMP calls such
colours hot. `broadcast_safe` finds them and changes nothing else. The limits are those of
SMPTE 170M and ITU-R BT.470: the wave may be 50 units high, and brightness and wave together 110,
where black to white is 92.5 units for `Broadcast.NTSC` and 100 for `Broadcast.PAL`.

| `change` | What a hot colour becomes |
| --- | --- |
| `TooHot.DARKEN` | The same colour with less light |
| `TooHot.FADE` | As light as before, but nearer to grey |
| `TooHot.BLACKEN` | Black, which shows where such colours are |

This makes the yellow of a title safe and leaves the sand beside it alone:

```python
from images import Image
from images.filters import Broadcast, TooHot, broadcast_safe


def main() -> Raises[None, ValueError]:
    title = Image.new("RGB", (2, 1), "yellow")
    title.putpixel((1, 0), (200, 180, 90))
    for change in [TooHot.DARKEN, TooHot.FADE, TooHot.BLACKEN]:
        safe = broadcast_safe(title, Broadcast.PAL, change)
        print(change.name, safe.getpixel((0, 0)), safe.getpixel((1, 0)))
```

It prints:

```text
DARKEN [201, 201, 0] [200, 180, 90]
FADE [236, 236, 95] [200, 180, 90]
BLACKEN [0, 0, 0] [200, 180, 90]
```

## From a colour to transparency

`color_to_alpha` finds, for each pixel, the clearest colour that looks the same when laid on
`color`. Half-covered pixels at the edge of a line become half clear, so the line can be laid on
another colour with no white seam. `clear` and `opaque` widen what becomes fully clear and what
stays.

## Half clear pixels

The pixels at the soft edge of a drawing are half clear. A GIF file knows only clear and solid ones,
and so do some games. `threshold_alpha` cuts the edge: what has more alpha than `threshold` becomes
solid, the rest clear. `semi_flatten` keeps it soft on one background: a half clear pixel gets the
colour that it has when it lies on `color`, mixed as light as
[`with_layer`](image-filters.md#laying-one-picture-on-another) does, and is then solid. Clear pixels
stay clear in both.

```python
from images import Image
from images.filters import semi_flatten, threshold_alpha


def main() -> Raises[None, ValueError]:
    edge = Image.new("RGBA", (3, 1))
    for column, alpha in enumerate([0, 100, 255]):
        edge.putpixel((column, 0), (200, 0, 0, alpha))
    print("cut", threshold_alpha(edge, 0.3).to_array(u8)[0, 1, :])
    print("on white", semi_flatten(edge).to_array(u8)[0, 1, :])
    print("on navy", semi_flatten(edge, "navy").to_array(u8)[0, 1, :])
    print("clear", semi_flatten(edge).to_array(u8)[0, 0, :])
```

It prints:

```text
cut [200   0   0 255]
on white [235 205 205 255]
on navy [131   0 101 255]
clear [200   0   0   0]
```

## Colours taken apart

`decompose` gives a grey picture for each part of the colours in a `Model`, and `compose` puts such
parts together:

| Model | Parts | How each fills 0 to 1 |
| --- | --- | --- |
| `HSV` | Hue, saturation, value | A hue is a part of 360 degrees |
| `HSL` | Hue, saturation, lightness | The same |
| `LAB` | L*, a*, b* | L* by 100; a* and b* from -127.5 to 127.5 |
| `LCH` | L*, chroma, hue | By 100, 200 and 360 |
| `LAB_D65`, `LCH_D65` | The same two, against another white | The same |
| `CMYK` | Cyan, magenta, yellow, black ink | From light, without a printer's profile |
| `YCBCR_601`, `YCBCR_709` | Lightness, blueness, redness, by ITU-R BT.601 or BT.709 | The last two from -0.5 to 0.5 |

**Lab numbers depend on what counts as white.** `LAB` and `LCH` take D50, the white of print, as
Pillow and colour profiles do. scikit-image and most tables of screen colours take D65, the white of
sRGB itself, which is `LAB_D65` here. The red of sRGB is L* 54.29, a* 80.80, b* 69.89 against D50,
and 53.24, 80.09, 67.20 against D65. Greys are the same in both.

Use it to change one thing and leave the rest. Noise in a dim photograph is mostly in the colours,
and detail mostly in the lightness, so this blurs only the colours:

```python
from images import Image
from images.filters import Model, compose, decompose, gaussian_blur


def main() -> Raises[None, ValueError]:
    pixels: Array[u8, 3] = Array.zeros((1, 8, 3), u8)
    for column in range(8):
        # Green and red specks in turn on a grey that ends at an edge.
        level = 100 if column < 4 else 200
        pixels[0, column, 0] = u8(level + 20 * (column % 2))
        pixels[0, column, 1] = u8(level + 20 * ((column + 1) % 2))
        pixels[0, column, 2] = u8(level)
    parts = decompose(Image.fromarray(pixels).convert("RGB;16"), Model.LAB)
    for i in [1, 2]:
        parts[i] = gaussian_blur(parts[i], 3.0)
    clean = compose(parts, Model.LAB).to_array(u8)
    print("red before  ", pixels[0, :, 0])
    print("green before", pixels[0, :, 1])
    print("red after   ", clean[0, :, 0])
    print("green after ", clean[0, :, 1])
```

It prints:

```text
red before   [100 120 100 120 200 220 200 220]
green before [120 100 120 100 220 200 220 200]
red after    [109 102 114 105 217 209 221 213]
green after  [117 107 116 105 215 204 213 203]
```

An 8-bit part has only 256 steps, which shows as bands in the colours put together. Convert to 16
bits first, as here. Colours made from changed parts can lie outside what a screen shows, and are
clipped.

## Errors

| What went wrong | Error |
| --- | --- |
| A setting outside the range its section names, or infinite or not a number | `ValueError`, which names the setting or its range |
| Points of a curve that do not go from dark to light, or none | `ValueError` |
| A colour that is not one, or an empty list of them | `ValueError` |
| Parts that are too few or too many for the model, or of different sizes | `ValueError` |

## What differs from GIMP

The maths is compared with what GIMP 3.2.2 makes of a chart of colours. It agrees within 0.00001 on
a scale of 1; `hue_chroma` and the parts of Lab and LCh within 0.01 of a CIEDE2000 difference, where
1 is about the least an eye can see; and `color_temperature` within half of one. Three functions
do what GIMP's do by other rules, so the same settings give another picture:

- `brightness_contrast` moves light the whole share given towards white or black, and contrast has
  the simple slope [above](#light-and-dark). Both are stronger than GIMP's for the same setting.
- `color_balance` weighs the three parts with Bernstein's polynomials.
- `white_balance` gives up the 0.05% that GIMP's manual states. A channel of fewer than 2000 pixels
  gives up none.

These differ too:

- Settings are the ones GIMP shows, but shares run from 0 to 1 or -1 to 1 and not from 0 to 100, 127
  or 255.
- `levels` and `curves` change red, green and blue alike, or the one that `channel` names. GIMP's
  Value and Luminance are not there.
- A curve keeps its points where they are put. GIMP moves each by up to 0.002.
- `match_colors` follows a published paper and not GIMP, so its results differ from those of Sample
  Colorize. It is checked against NumPy.
- `shadows_highlights` is the method that N. Moroney of Hewlett-Packard published as "Local Color
  Correction Using Non-Linear Masking" (IS&T/SID Eighth Color Imaging Conference, 2000), and
  `remove_red_eye` a rule of our own. Their settings mean something else than those of GIMP's
  Shadows-Highlights and Red Eye Removal.
- `local_threshold` does not smooth the line between black and white.
- `gradient_map` and `palette_map` take a list of colours and no gradient or palette by name.
- `broadcast_safe` works out the signal from the light of a colour, as the standards do. GIMP's Hot
  puts the numbers of the file in the place of the light, so it finds other colours hot near the
  limit. The rule itself agrees with GIMP's to the 8 bits that Hot works in.
- Color Exchange is left out. GIMP's manual does not say what it works out. To put one colour in the
  place of another, select it with [`Selection.by_color`](image-selections.md#by-colour) and lay a
  picture of the new one there.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source or the measurement behind each.

## Cost

Seconds for a drawn picture of 24 million 8-bit pixels on 4 cores:

| | Seconds |
| --- | --- |
| `levels`, `curves`, `brightness_contrast`, `exposure`, `posterize`, `invert`, `threshold` | 0.2 to 0.3 |
| `desaturate`, `sepia`, `saturation`, the mixers, `color_temperature`, `colorize` | 0.3 to 0.4 |
| `hue_saturation`, `rotate_colors`, `color_balance`, `gradient_map`, `palette_map`, `hue_chroma` | 0.1 |
| `remove_red_eye`, `shadows_highlights` | 0.1, 0.4 |
| `broadcast_safe` | 0.5 |
| `alien_map` | 1.6 to 1.8 |
| `color_to_alpha` | 0.2 |
| `threshold_alpha`, `semi_flatten` | 0.2 and 1.2 |
| `decompose` and `compose` with `Model.HSV`, with `Model.LAB` | 0.1 and 0.2, 0.5 and 0.4 |
| `white_balance`, `stretch_contrast`, `equalize` | 0.1 |
| `match_colors` | 0.2 |
| `stretch_contrast_hsv`, `color_enhance` | 0.1, 0.5 |
| `local_threshold` | 0.6 |

`local_threshold` works in 64-bit floats and takes 1.9 GB of memory for such a picture.
`stretch_contrast_hsv` and `color_enhance` take 80 MB, or 0.6 GB where they cannot look the colours
up. The rest take one more copy of the picture, with room for an alpha in `color_to_alpha`, but for
`semi_flatten`, which holds it in 32-bit floats, and `match_colors` of a picture of floats, which it
holds twice in 64-bit floats.

The six filters of the third line, `stretch_contrast_hsv`, `color_enhance` and `match_colors` give a
colour the same answer wherever it stands. In an 8-bit colour picture of 3 million pixels or more (1
million for `hue_chroma`, `color_enhance` and `match_colors`) they work out each colour once and
look the pixels up, which takes up to 80 MB more memory. A picture that hardly repeats a colour,
such as one of pure noise, and pictures of 16 bits, floats or greys are worked out pixel by pixel.
For 24 million pixels that takes 0.2 to 0.3 seconds in `hue_saturation`, `rotate_colors` and
`color_balance`, 0.8 in `gradient_map` and `palette_map`, 1.1 in `hue_chroma`, 0.3 in
`stretch_contrast_hsv`, 1.2 to 1.7 in `color_enhance` and 0.6 to 1.8 in `match_colors`, but 0.1 for
8-bit greys. The least gain is in noise that was made larger with `NEAREST`, so that each colour
stands a few times: there looking the colours up can take a little longer than working out every
pixel. The samples are the same either way.

`white_balance` and `stretch_contrast` change each channel by itself, so they count its samples,
work out what each of the 256 becomes and look the pixels up. In 16 bits they do that from 500,000
pixels on. Smaller ones of 16 bits, and floats, are worked out pixel by pixel in 64-bit floats, at
some 60 to 90 nanoseconds a pixel on one core.
