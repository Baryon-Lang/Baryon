"""The part of `record_notes.py` that runs inside GIMP's own Python: opens each picture that `NAMES`
lists and saves it as an XCF file. It uses only what GIMP's public API reference describes.
"""

import gi

gi.require_version("Gimp", "3.0")
from gi.repository import Gimp, Gio  # noqa: E402

for name, saved in NAMES:  # noqa: F821, which record_notes.py sets
    image = Gimp.file_load(
        Gimp.RunMode.NONINTERACTIVE, Gio.File.new_for_path("/work/notes/" + name)
    )
    Gimp.file_save(
        Gimp.RunMode.NONINTERACTIVE, image, Gio.File.new_for_path("/work/notes/" + saved), None
    )
