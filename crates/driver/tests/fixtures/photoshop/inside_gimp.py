"""The part of `record.py` that GIMP runs: saves XCF files as Photoshop files, and writes what it
shows for each of these, as red, green, blue and alpha in linear light."""

import gi

gi.require_version("Gimp", "3.0")
gi.require_version("Gegl", "0.4")
from gi.repository import Gegl, Gimp, Gio

WORK = "/work/photoshop/"
QUIET = Gimp.RunMode.NONINTERACTIVE


def file(name):
    """The file called `name` in the folder of work."""
    return Gio.File.new_for_path(WORK + name)


def view(name):
    """Writes what GIMP shows for the file `name`."""
    image = Gimp.file_load(QUIET, file(name))
    # GIMP rounds what is visible to the samples of the picture.
    image.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    shown = Gimp.Layer.new_from_visible(image, image, "shown")
    whole = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    samples = shown.get_buffer().get(whole, 1.0, "RGBA float", Gegl.AbyssPolicy.NONE)
    with open(WORK + name + ".view", "wb") as out:
        out.write(bytes(samples))
    image.delete()


for source, saved in NAMES:  # which `record.py` puts before this program
    if source:
        picture = Gimp.file_load(QUIET, file(source))
        Gimp.file_save(QUIET, picture, file(saved), None)
        picture.delete()
    view(saved)
