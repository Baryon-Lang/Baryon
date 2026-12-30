# Image tone mapping and dithering

A camera or a render can hold a far wider range of brightness than a screen shows. These functions
of [`images.filters`](image-filters.md) bring it in, as GIMP's Colors > Tone Mapping does, turn
colours into greys that keep them apart, and make do with few colours. They are a **preview**: a
later release may change their names and forms. [Roadmap](../../ROADMAP.md) 4.8.6 lists what follows.

| Function | What it does |
| --- | --- |
| [`tone_map(image, brightness=0.0, contrast=None, chromatic=0.0, local=1.0)`](#a-wide-range) | Brings all brightness between black and white, as an eye does that gets used to it |
| [`stress(image, radius=0.0, samples=5, rounds=10, seed=0)`](#contrast-everywhere) | Each pixel by where it lies between the darkest and the brightest around it |
| [`retinex(image, scales=[15.0, 80.0, 250.0], cut=0.01)`](#contrast-everywhere) | Each pixel by how bright it is next to its surroundings, its colour kept |
| [`color_to_grey(image, radius=0.0, samples=5, rounds=10, seed=0)`](#greys-that-tell-colours-apart) | Greys that differ where the colours do |
| [`dither(image, levels=(4, 4, 4), dots=Dots.FLOYD_STEINBERG, seed=0)`](#few-colours) | Few colours that look like many |

Each gives a new picture of the same mode, with its alpha, and a grey picture stays grey.

## A wide range

A picture of a mode with "F" can hold light far above white, which is 1. Saved or shown, all of that
is white. `tone_map` brings it back:

```python
from images import Image
from images.filters import tone_map


def main() -> Raises[None, ValueError]:
    # A dark room, a wall, and a window 30 times as bright as white.
    room: Array[f32, 3] = Array.zeros((10, 30, 3), f32)
    for column, number in enumerate([0.1, 0.4, 4.4]):
        room[:, 10 * column : 10 * column + 10, :] = f32(number)
    photo = Image.fromarray(room)
    print("shown as it is", photo.convert("RGB").to_array(u8)[5, 5::10, 0])
    print("tone_map      ", tone_map(photo).convert("RGB").to_array(u8)[5, 5::10, 0])
    lighter = tone_map(photo, brightness=3.0)
    print("lighter       ", lighter.convert("RGB").to_array(u8)[5, 5::10, 0])
```

```text
shown as it is [ 26 102 255]
tone_map       [  0 140 255]
lighter        [  0 189 255]
```

| Setting | Does |
| --- | --- |
| `brightness=0.0` | From -8, dark, to 8, light |
| `contrast=None` | Above 0 to 1. `None` takes it from the picture: more for one that is mostly dark |
| `chromatic=0.0` | At 1 the eye gets used to each colour by itself, which takes a tint away |
| `local=1.0` | At 1 it gets used to each pixel, at 0 to the whole picture, which gives more contrast |

The darkest colour becomes 0 and the brightest 1, so an ordinary picture is stretched too.

## Contrast everywhere

`stress` and `retinex` open dark and bright parts at once, and suit fog, old photographs and faces
against the light. `stress` looks at a few pixels drawn at random around each one, more often near
than far, and also takes a tint away. Too few `samples` or `rounds` leave grains. `retinex` divides
each pixel by blurs of the picture, as wide as each of `scales`, and keeps the hue.

```python
from images import Image
from images.filters import retinex, stress


def main() -> Raises[None, ValueError]:
    # Tiles, with the light falling to a fifth from left to right.
    tiles: Array[f32, 3] = Array.zeros((60, 90, 3), f32)
    for row in range(60):
        for column in range(90):
            bright = 0.8 if (row // 5 + column // 5) % 2 == 0 else 0.5
            light = bright * (1.0 - 0.8 * float(column) / 89.0)
            tiles[row, column, 0], tiles[row, column, 1] = f32(light), f32(0.8 * light)
            tiles[row, column, 2] = f32(0.6 * light)
    photo = Image.fromarray(tiles).convert("RGB")
    print("before ", photo.to_array(u8)[32, 12:82:5, 0])
    print("retinex", retinex(photo, [8.0]).to_array(u8)[32, 12:82:5, 0])
    print("stress ", stress(photo, radius=30.0, rounds=50).to_array(u8)[32, 12:82:5, 0])
```

```text
before  [182 108 164  97 145  85 127  74 109  62  90  51  72  39]
retinex [255  52 255  53 255  52 255  54 255  52 255  54 255  47]
stress  [231  38 218  38 208  42 198  44 185  56 190  41 174  30]
```

## Greys that tell colours apart

Two colours of the same brightness are one grey for [`desaturate`](image-colors.md). `color_to_grey`
gives each pixel the grey of how far it is on the way from the darkest colour around it to the
brightest. The settings are those of `stress`.

```python
from images import Image
from images.filters import Grey, color_to_grey, desaturate


def main() -> Raises[None, ValueError]:
    # A red berry in leaves of almost the same luminance.
    plant: Array[u8, 3] = Array.zeros((40, 40, 3), u8)
    plant[:, :, 1] = 124
    for row in range(16, 24):
        for column in range(16, 24):
            plant[row, column, 0] = 220
            plant[row, column, 1] = 30
    photo = Image.fromarray(plant)
    for grey in [desaturate(photo, Grey.LUMINANCE), color_to_grey(photo)]:
        numbers = grey.to_array(u8)
        print("berry", numbers[20, 20, 0], "leaf", numbers[2, 2, 0])
```

```text
berry 114 leaf 106
berry 248 leaf 172
```

## Few colours

`dither` leaves each of red, green and blue only a few `levels`, evenly spaced, and mixes pixels of
the two nearest. The mean light stays. `dots` says how they are mixed:

| `Dots` | Looks like |
| --- | --- |
| `FLOYD_STEINBERG` | The finest detail. In flat parts dots line up into worms |
| `BAYER` | A regular pattern of 8 by 8 pixels, as on old screens. The same in every frame of an animation |
| `BLUE_NOISE` | Even and without a pattern, also the same in every frame |
| `RANDOM` | Grain |

```python
from images import Image
from images.filters import Dots, dither


def main() -> Raises[None, ValueError]:
    greys: Array[u8, 2] = Array.zeros((4, 16), u8)
    for column in range(16):
        greys[:, column] = u8(17 * column)
    for dots in [Dots.FLOYD_STEINBERG, Dots.BAYER, Dots.BLUE_NOISE]:
        dithered = dither(Image.fromarray(greys), (2, 2, 2), dots).to_array(u8)
        for row in range(4):
            print("".join(["#" if dithered[row, column, 0] == 0 else "." for column in range(16)]))
        print()
```

```text
##########.#....
########.#.#.#..
##########.#....
#######.#.##.#..

####.###.#.#....
#########.#.#.#.
######.#.#.#.#..
###########.#...

#########.#.#.#.
#####.##.##.#...
########.#.#....
##########.#....

```

## Errors

| What went wrong | Error |
| --- | --- |
| A setting outside the range that its table or function names, or not a number | `ValueError`, which names the setting |
| No scale of `retinex` | `ValueError` |
| A `radius` of `stress` or `color_to_grey` between 0 and 1, which reaches no other pixel | `ValueError` |

## Cost

Seconds for a drawn picture of 24 million 8-bit pixels on 4 cores:

| Call | Seconds |
| --- | --- |
| `tone_map(photo)` | 0.5 |
| `retinex(photo)` | 1.2 |
| `dither(photo)` | 0.5, and 0.15 to 0.2 with the other `Dots` |
| `stress(photo)` | 4.5, most of it for the 10 `rounds` |
| `color_to_grey(photo)` | 4.4, likewise |

`stress` and `color_to_grey` read `samples` times `rounds` pixels for each pixel. Try them on a
picture made smaller first, or with fewer `rounds`. `retinex` takes 1.2 GB beside the picture at
this size, for 64-bit floats, and `tone_map` 0.6 GB. A float picture takes 1.2 GB in both, and in
`dither` with other `Dots` than the first.

## What differs from GIMP

Each follows its paper, listed in
[where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md), and gives other
numbers than GIMP:

- `retinex` is the form that Petro, Sbert and Morel (2014) call MSRCP, which keeps colours. GIMP's
  manual names MSRCR, which makes the picture grey first and brings the colours back by a formula.
- `dither` keeps the mean of the light, not that of the sRGB numbers.
- `stress` and `color_to_grey` draw other pixels.

## Coming

Fattal 2002 and Mantiuk 2006, two more ways to bring in a wide range, and Destripe (roadmap 4.8.6).
