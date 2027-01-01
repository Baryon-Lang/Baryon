# Colour profiles

`images.profiles` says what the numbers of a photograph mean as colours. It is a **preview**: [1.0.0
does not promise](README.md#what-100-promises) to keep it as it is, and a later release may change
its names and forms.

The number 255 for red means the reddest a device can do, and that differs. Phones and many cameras
write Display P3 or Adobe RGB, which reach more vivid colours than sRGB, the colours of most screens
and of the web. The file then carries a **colour profile**, which says what light its red, green and
blue are. A program that passes it over shows such a photograph paler than it is.

| Name | What it does |
| --- | --- |
| [`profile_in(path)`](#from-a-file) | The `Profile` of a PNG, JPEG, TIFF, WebP or XCF file, or `None` |
| [`profile.to_srgb(image)`, `profile.from_srgb(image)`](#to-a-screen-and-back) | A picture turned into sRGB, or from it |
| [`profile.converted(image, target)`](#to-a-screen-and-back) | The same between any two |
| [`image.save(path, icc_profile=profile.data)`](#into-a-file) | A PNG, JPEG, TIFF or WebP file that carries it |
| [`Profile.srgb()`, `Profile.display_p3()`, `Profile.adobe_rgb()`](#profiles-by-name) | The ones that photographs have most often |
| [`Profile.from_bytes(data)`](#profiles-by-name) | The one whose bytes you have |
| [`profile.converter(target)`](#many-pictures) | What converts arrays, worked out once |
| [`Proof.from_bytes(data)`, `proof.shown(image)`](#as-it-looks-in-print) | A picture as it looks in print, by the profile of a printer |

| Field | What it holds |
| --- | --- |
| `name` | What the profile calls itself, its ASCII letters |
| `data` | Its bytes, as a file carries them |
| `is_grey` | Whether it is for grey pictures |
| `is_srgb` | Whether it means the same as sRGB, so that there is nothing to convert |

## From a file

`Image.open` gives the samples as they are in the file. `profile_in` says what they mean.

```python
from images import Image
from images.profiles import Profile, profile_in


def main() -> Raises[None, OSError | ValueError]:
    # A photograph as a phone writes it.
    Image.new("RGB", (4, 4), "#ff8000").save("phone.png", icc_profile=Profile.display_p3().data)

    image = Image.open("phone.png")
    profile = profile_in("phone.png")
    if profile is None:
        print("The colours are sRGB.")
    else:
        print(profile.name, profile.is_srgb)
        print(image.to_array(u8)[0, 0, :])
        print(profile.to_srgb(image).to_array(u8)[0, 0, :])
```

```text
$ baryon run main.byn
Display P3 False
[255 128   0]
[255 119   0]
```

`None` stands for a file without a profile, whose colours are sRGB, and for a format that has none.

## To a screen and back

`to_srgb` gives the picture as a screen shows it, for a window, a page of the web or a program that
does not know profiles. `from_srgb` goes the other way: before you lay a picture from the web on one
with a profile. `converted` goes from this profile to any other. Alpha stays, and so do 8 or 16
bits. A picture of floats is refused.

White stays white. A colour that the target lacks becomes the nearest one by cutting off red, green
and blue at their ends, which is the relative colorimetric intent without black point compensation.

## Into a file

`icc_profile` puts the bytes of a profile into a PNG, JPEG, TIFF or WebP file, as Pillow's argument
of that name does. The samples stay as they are, so convert first, or give the profile they have.
Any other format raises `ValueError`, since colours without their profile would be wrong: save
`profile.to_srgb(image)` there. [`save_layers`](image-layers.md) takes it for an `.xcf` file.

A picture forgets its profile: `Image` holds samples alone, and what a filter gives has the profile
of what went in. An [`Editor`](image-editing.md#colours) keeps it for you.

## Profiles by name

```python
from images.profiles import Profile


def main() -> Raises[None, ValueError]:
    for profile in [Profile.srgb(), Profile.display_p3(), Profile.adobe_rgb()]:
        again = Profile.from_bytes(profile.data)
        print(again.name, len(again.data), again.is_srgb)
```

```text
$ baryon run main.byn
sRGB 508 True
Display P3 520 False
Compatible with Adobe RGB (1998) 564 False
```

## Many pictures

A `Converter` holds what the two profiles make together. Its `pixels(samples)` converts an array of
rows by columns by red, green and blue, and alpha or not, in `u8` or `u16`, and
`turn(samples, made, box)` converts only the part `box` of one of `u8` into another. For 24 million
pixels it takes about 0.08 seconds on four cores.

```python
from images.profiles import Profile


def main() -> Raises[None, ValueError]:
    turning = Profile.adobe_rgb().converter(Profile.srgb())
    greens: Array[u8, 3] = Array.zeros((1, 5, 3), u8)
    for k in range(5):
        greens[0, k, 0] = 100
        greens[0, k, 1] = u8(150 + 25 * k)
    print(turning.pixels(greens)[0, :, 1])
```

```text
$ baryon run main.byn
[151 177 201 226 250]
```

## As it looks in print

A printer cannot make every colour that a screen shows: vivid blues and greens come out duller, and
black on paper is a dark grey. The colour profile of a printer and its paper says how. A `Proof`
reads it, and `shown` gives the picture as it will look, in sRGB for a screen. The picture itself
stays as it is.

Baryon brings no such profile, as each belongs to its maker. Ask your print shop for theirs, or use
one that is installed with Photoshop or a printer. The [European Color Initiative](https://eci.org)
and the [registry of the ICC](https://registry.color.org) have those of common ways to print.

```python
from images import Image
from images.profiles import Intent, Proof


def main() -> Raises[None, OSError | ValueError]:
    data = Array.fromfile("printer.icc", u8)
    colors = {"white": "#ffffff", "black": "#000000", "blue": "#0000ff", "sand": "#a09080"}
    looks = {
        "in print": Proof.from_bytes(data),
        "on its paper": Proof.from_bytes(data, paper=True),
        "marked": Proof.from_bytes(data, intent=Intent.PERCEPTUAL, mark="#ff00ff"),
    }
    for look, proof in looks.items():
        print(look)
        for name, color in colors.items():
            made = proof.shown(Image.new("RGB", (1, 1), color))
            print("   ", name, made.to_array(u8)[0, 0, :])
```

```text
$ baryon run main.byn
in print
    white [254 254 254]
    black [19  0  0]
    blue [111  22  99]
    sand [161 146 132]
on its paper
    white [241 241 229]
    black [37 29 27]
    blue [109  39  93]
    sand [154 141 120]
marked
    white [254 254 254]
    black [12  0  0]
    blue [255   0 255]
    sand [168 155 141]
```

| Argument of `from_bytes` | What it does |
| --- | --- |
| `intent=Intent.RELATIVE` | What becomes of colours that the ink cannot reach, in the next table |
| `black_point=True` | The picture's black becomes the darkest that the ink has, so that dark greys stay apart: black point compensation, ISO 18619. `Intent.ABSOLUTE` never does it |
| `paper=False` | `True` shows the paper as it is, greyish or yellowish, and the ink's own black. Otherwise they are as white and as black as the screen |
| `mark=None` | A colour, such as `"#ff00ff"`, for all that the ink cannot come near: more than 5 steps of Lab off (CIE 1976) |

| Intent | What it is for |
| --- | --- |
| `Intent.RELATIVE` | Colours within reach stay, beside the white of the paper; the rest take the nearest one. The usual choice |
| `Intent.PERCEPTUAL` | All colours move closer together, so that vivid ones stay apart: photographs with many colours out of reach |
| `Intent.SATURATION` | Vivid stays vivid, whatever the colour: charts |
| `Intent.ABSOLUTE` | As `RELATIVE`, but the paper's own tint is made up for: one printer's look shown on another's paper |

`shown(image, profile)` takes the picture's own profile when its samples are not sRGB. Alpha stays,
and so do 8 or 16 bits. It works each pixel out by itself, which takes 1 to 2 seconds for 12 million
on four cores, by the size of the profile's tables.

An [`Editor`](image-editing.md) shows its picture in print while you work on it, with every stroke,
after `assign_proof(proof)`, and as a screen shows it after `assign_proof(None)`. `editor.proof` is
the one in use. The layers, `flat`, the steps of undo and what is saved are the same with it and
without.

```python
from images import Image
from images.editing import Editor
from images.profiles import Proof


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (60, 40), "#a09080"))
    editor.assign_proof(Proof.from_bytes(Array.fromfile("printer.icc", u8), paper=True))
    print("shown:", editor.shown[20, 10, :])
    editor.fill("#0000ff")
    print("shown:", editor.shown[20, 10, :], "kept:", editor.flat[20, 10, :])
    editor.assign_proof(None)
    print("shown:", editor.shown[20, 10, :])
```

```text
$ baryon run main.byn
shown: [154 141 120]
shown: [109  39  93] kept: [  0   0 255]
shown: [  0   0 255]
```

So that a brush stays quick, `shown` of an editor takes the colours from a grid of 52 steps along
red, green and blue, and mixes those between. It takes about a tenth of a second for 12 million
pixels on four cores, and the grid itself 12 to 31 ms. **A single colour can be off by a few steps
there**: of a million random ones 99 of 100 are within 2 of 255 of what `Proof.shown` gives, and the
worst, at the edge of what ink can do, 16 off. To judge one colour, take `Proof.shown`, which works
each pixel out exactly.

## What is read

Profiles of versions 2 and 4 (ICC.1:2022) that say three primaries and a curve for each, or a grey
curve: those of cameras, phones, screens and colour spaces. When a profile has tables of colours
too, the primaries are taken. The results differ from those of Little CMS 2.19, the library that
Pillow and GIMP use, by at most 1 of 255 on the 36 profiles of the tests.

A `Proof` reads printers' profiles of both versions, for 3 to 8 inks or for a printer that takes
red, green and blue: the tables `mft1`, `mft2`, `mAB` and `mBA` of ICC.1:2022. Held against Little
CMS 2.19 on 59 that Linux distributions carry, 99 of 100 random colours differ by 2 of 255 at most, and
single ones by up to 11, much of which is that it was asked for whole numbers of ink. For profiles of
version 4 this goes for the relative and the absolute intent. For the other two Little CMS takes one
fixed black for every such profile, and with or without being asked to, while a `Proof` finds the
profile's own as ISO 18619 says for all of them: dark colours then differ, by up to 98 for one
profile.

Not here yet (roadmap 4.8.4): the profiles of scanners, tables of floats (`mpet`), pictures saved in
ink, and the profile of the screen itself.
The older PNG chunks `gAMA` and `cHRM` and the newer `cICP` are passed over too.

## Errors

`ValueError` for a profile that is damaged or of a kind that is not read, such as one that is not a
printer's for a `Proof`, for a `mark` that is no colour, for a grey profile with a
picture in colours or the other way round, and for a picture of floats; `OSError` for a file that
cannot be read.
