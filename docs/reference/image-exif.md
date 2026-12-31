# Camera notes (Exif)

`images.exif` reads what a camera or a phone notes in a photograph: when it was taken, with what,
how, and sometimes where. It is a **preview**: [1.0.0 does not promise](README.md#what-100-promises)
to keep it as it is, and a later release may change its names and forms.

These notes are called **Exif**, after the standard that cameras follow. `Image.save` leaves them
out unless you hand them over, so a picture tells nobody more than it shows. Pillow does the same.

| Name | What it does |
| --- | --- |
| [`exif_in(path)`](#read-tidy-and-write) | The `Exif` of a JPEG, PNG, WebP, TIFF, XCF, PSD or PSB file, or `None` |
| [`exif.tags()`](#names) | Every note that has a name, as a `dict` of text |
| [`exif.get(name)`](#names) | One of them, or `None` |
| [`exif.has_place`](#what-they-give-away) | Whether they say where the photograph was taken |
| [`exif.without_place()`](#what-they-give-away) | The notes without that |
| [`exif.for_picture(size)`](#read-tidy-and-write) | The notes for a picture that was opened, and maybe changed |
| [`image.save(path, exif=exif.data)`](#read-tidy-and-write) | A JPEG, PNG, WebP or TIFF file that carries them |
| [`save_layers(path, ..., exif=exif.data)`](image-layers.md#notes-and-caption) | A file of GIMP or Photoshop that carries them |
| `Exif.from_bytes(data)` | The notes whose bytes you have, with or without the letters `Exif` in front |

`data` holds the bytes, laid out as a small TIFF file.

## Read, tidy and write

```python
from images import Image
from images.exif import Exif, exif_in


def main() -> Raises[None, OSError | ValueError]:
    # The notes of a camera called B1, which was north of the equator, byte by byte.
    notes = [
        73, 73, 42, 0, 8, 0, 0, 0,  # a file whose first list of notes starts at byte 8
        2, 0,  # two notes: the model, and at which byte the place starts
        16, 1, 2, 0, 3, 0, 0, 0, 66, 49, 0, 0,
        37, 136, 4, 0, 1, 0, 0, 0, 38, 0, 0, 0,
        0, 0, 0, 0,  # no further list
        1, 0,  # one note of the place: the letter N
        1, 0, 2, 0, 2, 0, 0, 0, 78, 0, 0, 0,
        0, 0, 0, 0,
    ]
    data: Array[u8, 1] = Array([u8(note) for note in notes])
    Image.new("RGB", (60, 40), "#ff8000").save("photo.jpg", exif=data)

    exif = exif_in("photo.jpg")
    if exif is not None:
        for name, value in exif.tags().items():
            print(name, value)
        image = Image.open("photo.jpg").resize((30, 20))
        shared = exif.for_picture(image.size).without_place()
        image.save("shared.jpg", exif=shared.data)
        print(exif.has_place, shared.has_place, shared.tags())
```

```text
Model B1
GPSLatitudeRef N
True False {'Model': 'B1'}
```

`for_picture` puts right what no longer holds. A camera held upright writes the picture lying down
with a note to turn it; `Image.open` has turned the file already, so the note must go back
to 1, or the next program turns it again. The width and height in the notes become those of the
picture.

- `exif_in` raises `ValueError` for notes that are damaged from the start. A single damaged one is
  left out of `tags()`.
- `Image.save` raises `ValueError` for a format other than JPEG, PNG, WebP and TIFF, for more notes
  than a JPEG file has room for, about 65,000 bytes, and for damaged ones or a file of more than 4
  GB in TIFF.
- A TIFF file has these notes among those that say how it stores the picture. `exif_in` leaves the
  latter out, and what the camera's maker writes.
- Notes that Baryon has no name for are kept as they are, but for the maker's own, below.

## Names

The names are those of the standard and of Pillow's `ExifTags`: `Make`, `Model`, `LensModel`,
`DateTimeOriginal`, `ExposureTime`, `FNumber`, `ISOSpeedRatings`, `FocalLength`, `GPSLatitude` and
others. Every value is text. A fraction such as an exposure of `1/250` second stays a fraction, and
a place is three numbers: degrees, minutes and seconds.

| Pillow | Baryon |
| --- | --- |
| `image.getexif()` | `exif_in(path)`, which reads the notes and not the picture |
| `exif[0x0110]`, or by `ExifTags.TAGS` | `exif.get("Model")` |
| `image.save(path, exif=exif)` | `image.save(path, exif=exif.data)` |
| `ImageOps.exif_transpose(image)` | `Image.open` does it, for PNG files too |

## What they give away

A photograph from a phone often says where it was taken, to a few metres. `without_place` takes that
out and writes zeros over its numbers. The notes also hold a small copy of the photograph from
before anyone cut it or painted something over; `for_picture` takes that out.

What a camera's maker writes in a form of its own can hold either once more: a larger copy, or the
place. Both methods take that out, and `without_place` also the notes in the form called XMP. Where
all of it matters, write `exif.data` as it was read. To be sure that nothing goes along, save
without `exif`.

An [`Editor`](image-editing.md#files) reads the notes of what it opens, and `editor.save` writes
them tidied in this way, without the place and without the serial numbers of the camera and the
lens, which 1.0.0 kept. `Image.save` writes the notes as they are handed to it. `editor.save(path,
place=True)` keeps the place too, and `editor.save(path, notes=False)` leaves out everything.

The title, the author, the copyright and the like that a person writes about a photograph are read
by [`caption_in`](image-captions.md).
