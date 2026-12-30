"""Writes the files with notes of `crates/driver/tests/build/gimp_notes.rs`: the photographs
`notes.jpg`, with the notes that Exif 3.0 describes, but for three, and a caption as an XMP text, and
`notes-iptc.jpg`, with one in the older form of the IPTC. Then it has GIMP 3.2 open them and save
`notes-newer.xcf` and `notes-iptc.xcf`, and GIMP 2.8 `notes-older.xcf`. Run it as root, after
`../gimp/prepare_gimp.sh`:

    python3 record_notes.py /opt/gimp /opt/gimp28

With a folder that holds the files that `notes.byn` wrote, it has GIMP open those, and prints where
the notes that GIMP finds in them differ from those of the photograph:

    python3 record_notes.py /opt/gimp folder

The numbers, names and kinds of the notes are read from the library's own table, and the test
compares what GIMP made of them with the names there.
"""

import difflib
import os
import re
import shutil
import struct
import subprocess
import sys

from PIL import Image

import record

LIBRARY = os.path.join(record.HERE, "../../../library/images_notes_names.byn")
SCRIPT = "exec(open('/work/notes/inside_gimp_notes.py').read())"
SPACES = """xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
 xmlns:photoshop="http://ns.adobe.com/photoshop/1.0/" xmlns:mine="http://example.org/mine/"
 xmlns:rights="http://ns.adobe.com/xap/1.0/rights/"
 xmlns:core="http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/"
 xmlns:ext="http://iptc.org/std/Iptc4xmpExt/2008-02-29/" """
CAPTION = f"""<?xpacket begin="\ufeff" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" {SPACES} xmp:Rating="4" photoshop:City="Bern" mine:Own="lost"
 core:CountryCode="CH" ext:DigitalSourceType="http://example.org/camera">
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">True &lt;Fog&gt; é</rdf:li>
<rdf:li xml:lang="de">Nebel</rdf:li></rdf:Alt></dc:title>
<dc:creator><rdf:Seq><rdf:li>Ann Lee</rdf:li><rdf:li>Bo, Jr</rdf:li></rdf:Seq></dc:creator>
<dc:subject><rdf:Bag><rdf:li>fog</rdf:li><rdf:li>sea, blue</rdf:li></rdf:Bag></dc:subject>
<rights:UsageTerms><rdf:Alt><rdf:li xml:lang="x-default">lang="de" is
"no" mark &amp;amp;</rdf:li></rdf:Alt></rights:UsageTerms>
<core:AltTextAccessibility><rdf:Alt><rdf:li xml:lang="x-default">Grey</rdf:li></rdf:Alt>
</core:AltTextAccessibility>
</rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="r"?>"""
LOST = ["UserComment", "GPSProcessingMethod", "GPSAreaInformation"]  # by GIMP 3.2.2 itself
FIELDS = [5, 25, 40, 80, 85, 90, 92, 95, 100, 101, 103, 105, 110, 115, 116, 120, 122]


def notes_of(name):
    """The numbers, names and kinds that the library's table `name` lists."""
    with open(LIBRARY, encoding="utf-8") as file:
        table = re.search(f'{name}: Final = """\n(.*?)"""', file.read(), re.S).group(1)
    return [
        (int(tag, 16), note, int(kind))
        for tag, note, kind in (line.split(" ") for line in table.splitlines())
        if note not in LOST
    ]


def value_of(name, kind):
    """How many values a note has here, and their bytes."""
    special = {
        "Orientation": struct.pack("<H", 1), "ColorSpace": struct.pack("<H", 1),
        "PixelXDimension": struct.pack("<I", 16), "PixelYDimension": struct.pack("<I", 12),
        "XResolution": struct.pack("<2I", 300, 1), "YResolution": struct.pack("<2I", 300, 1),
        "GPSVersionID": b"\2\3\0\0", "ExifVersion": b"0300", "FlashpixVersion": b"0100",
        "SubjectArea": struct.pack("<4H", 5, 6, 7, 8),
        "LensSpecification": struct.pack("<8I", 24, 1, 70, 1, 28, 10, 28, 10),
        "ImageDescription": "Two\nlines <&\"'> é €\0".encode(),
    }
    plain = {
        1: b"\0", 2: f"{name} é\0".encode(), 3: struct.pack("<H", 2), 4: struct.pack("<I", 70000),
        5: struct.pack("<2I", 28, 10), 7: b"\0\1\xff\n", 10: struct.pack("<2i", -1, 3),
    }
    if name.startswith("XP"):
        held = f"{name} é\0".encode("utf-16le")
    elif "Date" in name and kind == 2:
        held = b"2026:12:20\0" if name.startswith("GPS") else b"2026:12:20 10:11:12\0"
    elif name in ("GPSLatitude", "GPSLongitude", "GPSTimeStamp"):
        held = struct.pack("<6I", 47, 1, 30, 1, 617, 50)
    else:
        held = special.get(name, plain[kind])
    return len(held) // {3: 2, 4: 4, 5: 8, 10: 8}.get(kind, 1), held


def listed(notes, links, base):
    """A list of `notes` and `links` to others, for byte `base` on, as TIFF 6.0 lays one out."""
    rows = [(tag, kind, *value_of(name, kind)) for tag, name, kind in notes]
    rows = sorted(rows + [(tag, 4, 1, struct.pack("<I", place)) for tag, place in links])
    after = base + 6 + 12 * len(rows)
    head, values = struct.pack("<H", len(rows)), b""
    for tag, kind, count, held in rows:
        where = held.ljust(4, b"\0")
        if len(held) > 4:
            where = struct.pack("<I", after + len(values))
            values += held + b"\0" * (len(held) % 2)
        head += struct.pack("<HHI", tag, kind, count) + where
    return head + b"\0" * 4 + values


def photographs(work):
    """Writes the two photographs into the folder `work`."""
    picture = Image.new("RGB", (16, 12), (90, 120, 60))
    image, photo, place = [notes_of(name) for name in ("_IMAGE", "_PHOTO", "_PLACE")]
    second = 8 + len(listed(image, [(0x8769, 0), (0x8825, 0)], 8))
    third = second + len(listed(photo, [], second))
    exif = b"II*\0\x08\0\0\0" + listed(image, [(0x8769, second), (0x8825, third)], 8)
    exif += listed(photo, [], second) + listed(place, [], third)
    picture.save(f"{work}/notes.jpg", exif=b"Exif\0\0" + exif, xmp=CAPTION.encode())
    fields = b"\x1c\1\x5a\0\3\x1b%G"  # the letters are UTF-8
    for number in FIELDS:
        text = f"field {number} é".encode()
        fields += struct.pack(">BBBH", 28, 2, number, len(text)) + text
    fields += b"\0" * (len(fields) % 2)
    held = b"Photoshop 3.0\08BIM" + struct.pack(">HHI", 1028, 0, len(fields)) + fields
    picture.save(f"{work}/notes-iptc.jpg")
    with open(f"{work}/notes-iptc.jpg", "rb") as file:
        data = file.read()
    with open(f"{work}/notes-iptc.jpg", "wb") as file:
        file.write(data[:2] + b"\xff\xed" + struct.pack(">H", len(held) + 2) + held + data[2:])


def older_gimp(root, photograph):
    """Has GIMP 2.8 open `photograph`, and gives the file it saves."""
    work = os.path.join(root, "work", "notes")
    os.makedirs(work, exist_ok=True)
    shutil.copy(photograph, work)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_2_8_notes.scm"), work)
    environment = {"HOME": "/root", "LANG": "C.UTF-8", "PATH": "/usr/bin:/usr/sbin:/bin"}
    command = ["chroot", root, "/usr/bin/gimp-console-2.8", "-i"]
    command += ["-b", '(load "/work/notes/inside_gimp_2_8_notes.scm")']
    subprocess.run(command, env=environment, check=True, timeout=300)
    return f"{work}/older.xcf"


def found_in(path):
    """The lines of the notes that GIMP attached to the file at `path`."""
    with open(path, "rb") as file:
        data = file.read()
    at = data.index(b"gimp-image-metadata\0") + 24
    size = struct.unpack(">I", data[at : at + 4])[0]
    return data[at + 4 : at + 4 + size].decode().splitlines()


def main():
    """Records GIMP's files, or checks ours."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "notes")
    os.makedirs(work, exist_ok=True)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_notes.py"), work)
    ours = [f"{sys.argv[2]}/written-notes.{ending}" for ending in ("xcf", "psd")]
    if os.path.exists(ours[0]):
        shutil.copy(f"{record.HERE}/notes-newer.xcf", work)
        names = [("notes-newer.xcf", "seen.xcf")]
        for path in ours:
            shutil.copy(path, work)
            names.append((os.path.basename(path), f"seen-{path[-3:]}.xcf"))
        record.run(root, f"NAMES={names}; {SCRIPT}")
        for _, seen in names[1:]:
            print(seen)
            lines = found_in(f"{work}/seen.xcf"), found_in(f"{work}/{seen}")
            print("\n".join(difflib.unified_diff(*lines, lineterm="", n=0)))
        return
    photographs(work)
    names = [("notes.jpg", "newer.xcf"), ("notes-iptc.jpg", "iptc.xcf")]
    record.run(root, f"NAMES={names}; {SCRIPT}")
    older = older_gimp(os.path.join(sys.argv[2], "root"), f"{work}/notes.jpg")
    shutil.copy(older, f"{record.HERE}/notes-older.xcf")
    shutil.copy(f"{work}/notes.jpg", record.HERE)
    for name in ("newer", "iptc"):
        shutil.copy(f"{work}/{name}.xcf", f"{record.HERE}/notes-{name}.xcf")


if __name__ == "__main__":
    main()
