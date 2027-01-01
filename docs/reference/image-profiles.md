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
| [`profile_in(path)`](#from-a-file) | The `Profile` of a PNG, JPEG, TIFF, WebP, XCF, PSD or PSB file, or `None` |
| [`profile.to_srgb(image)`, `profile.from_srgb(image)`](#to-a-screen-and-back) | A picture turned into sRGB, or from it |
| [`profile.converted(image, target)`](#to-a-screen-and-back) | The same between any two |
| [`image.save(path, icc_profile=profile.data)`](#into-a-file) | A PNG, JPEG, TIFF or WebP file that carries it |
| [`Profile.srgb()`, `Profile.display_p3()`, `Profile.adobe_rgb()`](#profiles-by-name) | The ones that photographs have most often |
| [`Profile.from_bytes(data)`](#profiles-by-name) | The one whose bytes you have |
| [`profile.converter(target)`](#many-pictures) | What converts arrays, worked out once |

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

## What is read

Profiles of versions 2 and 4 (ICC.1:2022) that say three primaries and a curve for each, or a grey
curve: those of cameras, phones, screens and colour spaces. When a profile has tables of colours
too, the primaries are taken. The results differ from those of Little CMS 2.19, the library that
Pillow and GIMP use, by at most 1 of 255 on the 36 profiles of the tests.

Not here yet (roadmap 4.8.4): profiles with tables alone, as printers and scanners have, those for
ink, the other rendering intents, black point compensation, and the profile of the screen itself.
The older PNG chunks `gAMA` and `cHRM` and the newer `cICP` are passed over too.

## Errors

`ValueError` for a profile that is damaged or of a kind that is not read, for a grey profile with a
picture in colours or the other way round, and for a picture of floats; `OSError` for a file that
cannot be read.
