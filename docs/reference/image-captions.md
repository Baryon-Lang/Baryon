# Captions and copyright

`images.captions` reads and writes what a photographer says about a picture: its title and caption,
who made it, whose it is, and the words to find it by. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is, and a later release may
change its names and forms.

The fields are those of the IPTC Photo Metadata Standard, which photo programs and news agencies
use. Files carry them as a text in XML called **XMP**. What a camera writes by itself, such as the
time and the exposure, are [other notes](image-exif.md).

| Name | What it does |
| --- | --- |
| [`caption_in(path)`](#read-and-write) | The `Caption` of a JPEG, PNG, WebP, TIFF, XCF, PSD or PSB file, or `None` when it has none |
| [`Caption(title=..., ...)`](#fields) | A new one: every field may be left out |
| [`caption.to_xmp()`](#read-and-write) | The bytes of the text for a file; none when every field is empty |
| [`image.save(path, xmp=...)`](#read-and-write) | A JPEG, PNG, WebP or TIFF file that carries them |
| [`save_layers(path, ..., xmp=...)`](image-layers.md#notes-and-caption) | A file of GIMP or Photoshop that carries them |
| [`caption.has_place`, `caption.without_place()`](#the-place) | Whether it names the place, and the same without |
| [`xmp_in(path)`](#all-that-a-file-says) | The text of a file as it stands, with all its fields |
| `Caption.from_xmp(data)` | What such a text says in the fields below |

## Read and write

```python
from images import Image
from images.captions import Caption, caption_in


def main() -> Raises[None, OSError | ValueError]:
    caption = Caption(
        title="Morning fog", creators=["Ada Example"], copyright="© 2026 Ada Example",
        keywords=["fog", "harbour"], city="Bergen",
    )
    image = Image.new("RGB", (60, 40), "#8899aa")
    image.save("fog.jpg", xmp=caption.to_xmp())

    found = caption_in("fog.jpg")
    if found is not None:
        found.keywords.append("morning")
        found.rating = 5
        image.save("shared.png", xmp=found.without_place().to_xmp())
    shared = caption_in("shared.png")
    if shared is not None:
        print(shared.title, shared.creators, shared.keywords, shared.rating)
        print(shared.copyright, shared.has_place)
```

```text
Morning fog ['Ada Example'] ['fog', 'harbour', 'morning'] 5
© 2026 Ada Example False
```

- `Image.save` writes the text that it is given as it stands, the place included. Without `xmp` it
  writes none, even for a picture that was opened from a file with one.
- `Image.save` raises `ValueError` for another format, and for a text of more than 65,502 bytes in
  a JPEG file.
- A caption with nothing in it gives no bytes, and `xmp` with no bytes writes nothing.

## Fields

All are text, but for the lists `creators`, `keywords` and `translations` and the whole number
`rating`. One that says nothing is empty.

| Field | What it says | Name in XMP |
| --- | --- | --- |
| `title` | A short name for the picture | `dc:title` |
| `headline` | What it shows, in one line | `photoshop:Headline` |
| `description` | The caption: what it shows, in sentences | `dc:description` |
| `alt_text` | What to read to someone who cannot see it | `Iptc4xmpCore:AltTextAccessibility` |
| `creators`, `creator_title` | Who made it, and their work | `dc:creator`, `photoshop:AuthorsPosition` |
| `credit`, `source` | Whom to name beside it, and whom it was got from | `photoshop:Credit`, `photoshop:Source` |
| `copyright`, `usage_terms`, `rights_url` | Whose it is, what others may do with it, and where that is written | `dc:rights`, `xmpRights:UsageTerms`, `xmpRights:WebStatement` |
| `instructions`, `job_id`, `writer` | For those who print it, the number of the order, and who wrote the caption | `photoshop:Instructions`, `photoshop:TransmissionReference`, `photoshop:CaptionWriter` |
| `keywords` | Words to find it by | `dc:subject` |
| `rating` | 1 to 5 stars, 0 for none, -1 for one sorted out | `xmp:Rating` |
| `digital_source_type` | An address that says how it came to be, by a camera or a computer | `Iptc4xmpExt:DigitalSourceType` |
| `sublocation`, `city`, `state`, `country`, `country_code` | [The place](#the-place) | `Iptc4xmpCore:Location`, `photoshop:City`, `photoshop:State`, `photoshop:Country`, `Iptc4xmpCore:CountryCode` |
| `translations` | A title, a description, an `alt_text`, a copyright or terms in other languages: the name in XMP, the language and the text of each | `xml:lang` |

`caption_in` takes a field from the XMP text. One that says nothing there comes from the older form
of the IPTC, which older JPEG and TIFF files have, or from the description, the artist
and the copyright among the camera's notes, or those that Windows adds there. Text in the older form
is read as UTF-8, or as Latin-1 when it is none. Baryon writes no file in that form.

## The place

A caption can say where a person lives. `without_place` empties the five fields of the place. It
cannot know whether a title, a description or a keyword names it too: read those before you share a
picture.

## All that a file says

An XMP text can hold far more than these fields: what was done to the picture and when, the numbers
of the camera and of the file, a small copy of the picture, or the place in fields of other
programs. A `Caption` leaves all of that behind. To keep a text whole, hand its bytes on:

```python
from images import Image
from images.captions import Caption, xmp_in


def main() -> Raises[None, OSError | ValueError]:
    image = Image.new("RGB", (60, 40), "#8899aa")
    image.save("first.png", xmp=Caption(title="Fog").to_xmp())
    whole = xmp_in("first.png")
    image.save("second.webp", xmp=whole)
    print(len(whole) == len(xmp_in("second.webp")), Caption.from_xmp(whole).title)
```

```text
True Fog
```

`xmp_in` gives no bytes for a file without a text. A JPEG file can have a second part for what does
not fit into the first, which is not read; the fields above stand in the first.

## In an editor

An [`Editor`](image-editing.md#files) reads the caption of what it opens as `editor.caption`, whose
fields a program can change, and `editor.save` writes it into JPEG, PNG, WebP, TIFF, XCF, PSD and
PSB files. Of the text that the file had it keeps the fields above and drops everything else, and it
drops the place too unless you save with `place=True`. `notes=False` leaves out everything. The
description, the artist and the copyright among the camera's notes are made to say the same as the
caption.

## Not there yet

- XMP in GIF files, and in files of its own beside a picture.
- Fields of other names in a file of GIMP: `xmp_in` gives those that a `Caption` has.
- The address of the creator, the people and things that a picture shows, and the places of the
  newer fields of the IPTC, which have parts of their own.
