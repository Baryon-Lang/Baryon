"""Writes `captions.npy`, the bytes of small pictures one after another, and `captions_sizes.npy`,
how many each has, for `captions.byn`: what a photographer writes about a picture, in every form and
in every kind of file. Run it here: `python3 record_captions.py`, with NumPy and Pillow.
"""

import io
import struct

import numpy as np
from PIL import Image, PngImagePlugin

PICTURE = Image.new("RGB", (6, 4), (120, 150, 170))

# Prefixes that no other program uses, values as attributes and as elements, two languages, letters
# by name and by number, an edit history and a serial number that must not stay.
XMP = """<?xpacket begin="\ufeff" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/"><!-- a > in a comment -->
<r:RDF xmlns:r="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<r:Description r:about="" xmlns:p="http://ns.adobe.com/photoshop/1.0/"
  xmlns:m="http://ns.adobe.com/xap/1.0/mm/" xmlns:q="http://ns.adobe.com/xap/1.0/"
  xmlns:i="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/"
  p:City="Bergen" p:Headline='Fog &amp; "ships" > all' m:DocumentID="secret-1" q:Rating="4"
  i:CountryCode="NO"/>
<r:Description r:about="" xmlns:d="http://purl.org/dc/elements/1.1/"
  xmlns:e="http://ns.adobe.com/xap/1.0/sType/ResourceEvent#"
  xmlns:m="http://ns.adobe.com/xap/1.0/mm/" xmlns:t="http://ns.adobe.com/xap/1.0/rights/">
<d:title><r:Alt><r:li xml:lang="de">Nebel</r:li><r:li xml:lang="x-default">Morning fog</r:li>
</r:Alt></d:title>
<d:description><r:Alt><r:li xml:lang="x-default">Line one&#xA;line &lt;two&gt; \u65e5\u672c \U0001f30a
</r:li></r:Alt></d:description>
<d:creator><r:Seq><r:li>Ada Example</r:li><r:li>Bo \u00d8degaard</r:li></r:Seq></d:creator>
<d:subject><r:Bag><r:li>fog</r:li><r:li><![CDATA[a<b]]></r:li><r:li></r:li></r:Bag></d:subject>
<d:rights><r:Alt><r:li xml:lang="x-default">\u00a9 2026 Ada &unknown; &#233;</r:li></r:Alt></d:rights>
<t:WebStatement r:resource="https://example.org/r?a=1&amp;b=2"/>
<m:History><r:Seq><r:li r:parseType="Resource"><e:action>saved</e:action></r:li></r:Seq></m:History>
</r:Description></r:RDF></x:xmpmeta><?xpacket end="w"?>""".encode()


def saved(kind, **notes):
    """The bytes of the picture as a file of this `kind`."""
    file = io.BytesIO()
    PICTURE.save(file, kind, **notes)
    return file.getvalue()


def png(is_packed):
    """A PNG file whose text is packed or not."""
    held = PngImagePlugin.PngInfo()
    held.add_itxt("XML:com.adobe.xmp", XMP.decode(), zip=is_packed)
    return saved("PNG", pnginfo=held)


def older():
    """The fields in the older form of the IPTC, one of them in Latin-1."""
    def field(number, text):
        return bytes([0x1C, 2, number]) + struct.pack(">H", len(text)) + text

    mark = bytes([0x1C, 1, 90, 0, 3]) + b"\x1b%G"
    long = bytes([0x1C, 2, 120, 0x80, 4]) + struct.pack(">I", 300) + b"caption " * 37 + b"end."
    return mark + field(5, "Old t\u00edtle".encode()) + field(25, b"one") + field(25, b"two") + field(
        80, b"Eve") + field(90, b"Oslo") + field(116, b"\xa9 Eve") + field(105, b"Head") + long


def resources(data):
    """The same among Photoshop's resources, after another one."""
    other = b"8BIM" + struct.pack(">HHI", 1005, 0, 3) + b"abc\0"
    return other + b"8BIM" + struct.pack(">H", 1028) + b"\x03abc" + struct.pack(
        ">I", len(data)) + data + bytes(len(data) % 2)


def parted(data):
    """A JPEG file with `data` in two segments."""
    plain = saved("JPEG")
    made = plain[:2]
    for part in (data[:40], data[40:]):
        part = b"Photoshop 3.0\0" + part
        made += b"\xff\xed" + struct.pack(">H", len(part) + 2) + part
    return made + plain[2:]


def camera():
    """What a camera and Windows write."""
    notes = Image.Exif()
    notes[0x010E], notes[0x013B], notes[0x8298] = "In the camera", "Cy; Dee", " \0Editor"
    notes[0x0110] = "B1"
    notes[0x9C9B] = "Fenster \U0001f30a".encode("utf-16-le") + b"\0\0"
    notes[0x9C9E] = "red; blue".encode("utf-16-le") + b"\0\0"
    notes[0x9C9D] = "Someone".encode("utf-16-le") + b"\0\0"
    notes.get_ifd(0x8769)[0x829A] = (1, 250)
    notes.get_ifd(0x8769)[0xA431], notes.get_ifd(0x8769)[0xA435] = "body-77", "lens-88"
    place = notes.get_ifd(0x8825)
    place[1], place[2] = "N", (60.0, 23.0, 1.0)
    return notes


def record():
    """Writes both files."""
    files = [
        saved("JPEG", xmp=XMP), saved("WEBP", xmp=XMP, lossless=True), png(False), png(True),
        saved("TIFF", tiffinfo={700: XMP}),
        parted(resources(older())), saved("TIFF", tiffinfo={33723: older()}),
        saved("TIFF", tiffinfo={34377: resources(older())}),
        saved("JPEG", exif=camera()), saved("PNG", exif=camera()), saved("WEBP", exif=camera()),
        saved("JPEG"),
    ]
    np.save("captions.npy", np.frombuffer(b"".join(files), "uint8"))
    np.save("captions_sizes.npy", np.array([len(file) for file in files]))


record()
