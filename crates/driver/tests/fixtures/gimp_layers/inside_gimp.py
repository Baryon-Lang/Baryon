"""The part of `record.py` that runs inside GIMP's own Python: builds each stack of `cases.py` and
leaves the picture it makes in /work. It uses only what GIMP's public API reference describes.
"""

import sys

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
sys.path.insert(0, "/work")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402
from cases import CASES, item  # noqa: E402

SIDE = 20  # the width and height of the picture
AT = (4, -3)  # where the small picture lies
FILL = (0.2, 0.5, 0.8)  # a colour in linear light


def opened(name):
    """The first layer of the picture `name`, in linear light."""
    file = Gio.File.new_for_path("/work/" + name + ".png")
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file)
    image.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    return image.get_layers()[0]


def empty():
    """An image without layers, worked out in linear light and `f32`."""
    precision = Gimp.Precision.FLOAT_LINEAR
    return Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, precision)


def add(image, parent, given, pictures, mask):
    """Puts the layer or group `given` on top in `parent`."""
    what = given["what"]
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
    layer.set_mode(getattr(Gimp.LayerMode, given["mode"]))
    layer.set_opacity(given["opacity"] * 100.0)
    layer.set_composite_mode(getattr(Gimp.LayerCompositeMode, given["kind"]))
    if given["masked"]:
        made = layer.create_mask(Gimp.AddMaskType.WHITE)
        layer.add_mask(made)
        whole = Gegl.Rectangle.new(0, 0, SIDE, SIDE)
        made.get_buffer().set(whole, "Y float", mask)
        made.update(0, 0, SIDE, SIDE)
    layer.set_visible(given["shown"])


def stacked(case, pictures, mask):
    """What is seen of the stack `case`: red, green, blue and alpha in linear light."""
    image = empty()
    for each in case:
        add(image, None, each, pictures, mask)
    data = bare(Gimp.Layer.new_from_visible(image, image, "seen"))
    image.delete()
    return data


def bare(layer):
    """The numbers of `layer`: red, green, blue and alpha in linear light."""
    whole = Gegl.Rectangle.new(0, 0, SIDE, SIDE)
    return bytes(layer.get_buffer().get(whole, 1.0, "RGBA float", Gegl.AbyssPolicy.NONE))


def filled(pictures, mode):
    """The lowest layer filled with FILL at 60% through `mode`, its alpha locked."""
    image = empty()
    add(image, None, item("below"), pictures, None)
    layer = image.get_layers()[0]
    layer.set_lock_alpha(True)
    color = Gegl.Color.new("black")
    color.set_rgba(*FILL, 1.0)
    Gimp.context_set_foreground(color)
    Gimp.context_set_opacity(60.0)
    Gimp.context_set_paint_mode(getattr(Gimp.LayerMode, mode))
    layer.edit_fill(Gimp.FillType.FOREGROUND)
    return bare(layer)


def merged_down(pictures):
    """A layer merged with the one below it, both with a mode and an opacity of their own."""
    image = empty()
    for each in [item("above", "MULTIPLY", 0.7), item("third", "SCREEN", 0.6)]:
        add(image, None, each, pictures, None)
    upper = image.get_layers()[0]
    return bare(image.merge_down(upper, Gimp.MergeType.EXPAND_AS_NECESSARY))


def flattened(pictures):
    """Two layers flattened on white."""
    image = empty()
    for each in [item("below"), item("above", "MULTIPLY", 0.7)]:
        add(image, None, each, pictures, None)
    Gimp.context_set_background(Gegl.Color.new("white"))
    return bare(image.flatten())


def recorded():
    """Every case."""
    pictures = {name: opened(name) for name in ["below", "above", "third", "small"]}
    with open("/work/mask.raw", "rb") as file:
        mask = file.read()
    with open("/work/layers.raw", "wb") as out:
        for case in CASES.values():
            out.write(stacked(case, pictures, mask))
    with open("/work/changes.raw", "wb") as out:
        for mode in ["NORMAL", "MULTIPLY"]:
            out.write(filled(pictures, mode))
        out.write(merged_down(pictures))
        out.write(flattened(pictures))


recorded()
