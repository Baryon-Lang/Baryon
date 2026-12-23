"""The part of `record.py` that runs inside GIMP's own Python: builds each stack of `cases.py` and
leaves the picture it makes in /work. It uses only what GIMP's public API reference describes.
"""

import sys

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
sys.path.insert(0, "/work")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402
from cases import CASES  # noqa: E402

SIDE = 20  # the width and height of the picture
AT = (4, -3)  # where the small picture lies


def opened(name):
    """The first layer of the picture `name`, in linear light."""
    file = Gio.File.new_for_path("/work/" + name + ".png")
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file)
    image.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    return image.get_layers()[0]


def add(image, parent, item, pictures, mask):
    """Puts the layer or group `item` on top in `parent`."""
    what = item["what"]
    is_group = not isinstance(what, str)
    if is_group:
        layer = Gimp.GroupLayer.new(image, None)
    else:
        layer = Gimp.Layer.new_from_drawable(pictures[what], image)
    image.insert_layer(layer, parent, 0)
    if is_group:
        for child in what:
            add(image, layer, child, pictures, mask)
    elif what == "small":
        layer.set_offsets(*AT)
    layer.set_mode(getattr(Gimp.LayerMode, item["mode"]))
    layer.set_opacity(item["opacity"] * 100.0)
    layer.set_composite_mode(getattr(Gimp.LayerCompositeMode, item["kind"]))
    if item["masked"]:
        made = layer.create_mask(Gimp.AddMaskType.WHITE)
        layer.add_mask(made)
        whole = Gegl.Rectangle.new(0, 0, SIDE, SIDE)
        made.get_buffer().set(whole, "Y float", mask)
        made.update(0, 0, SIDE, SIDE)
    layer.set_visible(item["shown"])


def stacked(case, pictures, mask):
    """What is seen of the stack `case`: red, green, blue and alpha in linear light."""
    precision = Gimp.Precision.FLOAT_LINEAR
    image = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, precision)
    for item in case:
        add(image, None, item, pictures, mask)
    seen = Gimp.Layer.new_from_visible(image, image, "seen")
    whole = Gegl.Rectangle.new(0, 0, SIDE, SIDE)
    data = bytes(seen.get_buffer().get(whole, 1.0, "RGBA float", Gegl.AbyssPolicy.NONE))
    image.delete()
    return data


def recorded():
    """Every case."""
    pictures = {name: opened(name) for name in ["below", "above", "third", "small"]}
    with open("/work/mask.raw", "rb") as file:
        mask = file.read()
    with open("/work/layers.raw", "wb") as out:
        for case in CASES.values():
            out.write(stacked(case, pictures, mask))


recorded()
