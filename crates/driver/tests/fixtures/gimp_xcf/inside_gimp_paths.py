"""The part of `record_paths.py` that runs inside GIMP's own Python: saves a file with paths, and
writes down the points of each path and what GIMP selects by it. It uses only what GIMP's public API
reference describes.
"""

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402

WORK = "/work/paths/"
KIND = Gimp.PathStrokeType.BEZIER


def file_of(name):
    """The file `name` in the work folder."""
    return Gio.File.new_for_path(WORK + name)


def put(image, name, strokes, visible=True):
    """Adds the path `name` of `strokes`, each its points and whether it is closed."""
    path = Gimp.Path.new(image, name)
    image.insert_path(path, None, 0)
    for points, closed in strokes:
        path.stroke_new_from_points(KIND, points, closed)
    path.set_visible(visible)
    return path


def save():
    """Saves a picture of 60 by 40 pixels with four paths, the last of them the topmost."""
    image = Gimp.Image.new(60, 40, Gimp.ImageBaseType.RGB)
    layer = Gimp.Layer.new(
        image, "Below", 60, 40, Gimp.ImageType.RGB_IMAGE, 100.0, Gimp.LayerMode.NORMAL
    )
    image.insert_layer(layer, None, 0)
    leaf = [10, 30, 10, 30, 12, 8, 40, 4, 50, 5.5, 45, 20, 30, 38, 20, 35.25, 15, 34]
    put(image, "Leaf ✓", [(leaf, True)])
    line = [3, 3, 3, 3, 3, 3, 30, 2, 30, 2, 30, 2]
    put(image, "Line", [(line, False)], visible=False)
    box = []
    for x, y in [(20, 10), (20, 30), (40, 30), (40, 10)]:
        box += [x, y] * 3
    ring = []
    for x, y in [(5, 5), (55, 5), (55, 35), (5, 35)]:
        ring += [x, y] * 3
    many = put(image, "Two boxes and a line", [(ring, True), (box, True), (line, False)])
    many.set_color_tag(Gimp.ColorTag.RED)
    many.set_lock_content(True)
    put(image, "Empty", [])
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("newer.xcf"), None)
    image.delete()


def look(name):
    """Opens `name`.xcf, and writes the strokes of its paths, the topmost first, and how much of
    each pixel GIMP selects by each path."""
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file_of(name + ".xcf"))
    whole = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    with open(WORK + name + ".seen", "wb") as out, open(WORK + name + ".txt", "w") as lines:
        for path in image.get_paths():
            lines.write(path.get_name() + "\n")
            for stroke in path.get_strokes():
                _, points, closed = path.stroke_get_points(stroke)
                kind = "closed" if closed else "open"
                lines.write("  " + " ".join([kind] + [str(p) for p in points]) + "\n")
            image.select_item(Gimp.ChannelOps.REPLACE, path)
            buffer = image.get_selection().get_buffer()
            out.write(bytes(buffer.get(whole, 1.0, "Y float", Gegl.AbyssPolicy.NONE)))
    image.delete()


if ACTION == "save":  # noqa: F821
    save()
for one in NAMES:  # noqa: F821
    look(one)
