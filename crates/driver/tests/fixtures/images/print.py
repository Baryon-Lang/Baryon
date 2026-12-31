"""Writes the files `print-*` that `images_printing.rs` reads: Pillow 13 writes one of each format it
knows with its size in print, and GIMP 3.2 opens one of them, gives it 240 by 118.25 pixels an inch
and saves it as XCF and PSD. Run it as root, with Pillow, after `../gimp/prepare_gimp.sh`:

    python3 print.py /opt/gimp

With the folder where the test's program ran it prints what Pillow and GIMP find in its files:

    python3 print.py /opt/gimp folder
"""

import glob
import os
import shutil
import sys

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "../gimp_xcf"))
import record  # noqa: E402

START = """
import gi, glob
gi.require_version("Gimp", "3.0")
from gi.repository import Gimp, Gio
QUIET = Gimp.RunMode.NONINTERACTIVE
"""
SAVE = START + """
image = Gimp.file_load(QUIET, Gio.File.new_for_path("/work/print/print-plain.png"))
image.set_resolution(240.0, 118.25)
for ending in ["xcf", "psd"]:
    Gimp.file_save(QUIET, image, Gio.File.new_for_path("/work/print/print-gimp." + ending), None)
"""
LOOK = START + """
for name in sorted(glob.glob("/work/print/made.*")):
    print("GIMP", name[12:], Gimp.file_load(QUIET, Gio.File.new_for_path(name)).get_resolution()[1:])
"""


def main():
    """Writes the files, or prints what is in others."""
    work = sys.argv[1] + "/root/work/print"
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    if len(sys.argv) > 2:
        for name in sorted(glob.glob(sys.argv[2] + "/made.*")):
            shutil.copy(name, work)
            if name[-3:] not in ["xcf", "psd", "psb"]:
                image = Image.open(name)
                notes = [image.getexif().get(tag) for tag in (282, 283, 296)]
                print("Pillow", os.path.basename(name), image.info.get("dpi"), notes)
        record.run(sys.argv[1] + "/root", LOOK)
        return
    picture = Image.new("RGB", (6, 4), "navy")
    notes = Image.Exif()
    notes[282], notes[283], notes[296] = 100.5, 50.0, 3
    picture.save(HERE + "/print-inch.jpg", dpi=(300, 72))
    picture.save(HERE + "/print-notes.jpg", exif=notes)
    picture.save(HERE + "/print-notes.webp", exif=notes)
    picture.save(HERE + "/print-metre.png", dpi=(300, 72))
    picture.save(HERE + "/print-metre.bmp", dpi=(300, 72))
    picture.save(HERE + "/print-centimetre.tif", resolution_unit=3, x_resolution=118.11,
                 y_resolution=50.0)
    picture.save(work + "/print-plain.png")
    record.run(sys.argv[1] + "/root", SAVE)
    for ending in ["xcf", "psd"]:
        shutil.copy(f"{work}/print-gimp.{ending}", HERE)


main()
