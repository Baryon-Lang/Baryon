"""The part of `record_channels.py` that runs inside GIMP's own Python: saves files with channels
and writes down what GIMP selects by each. It uses only what GIMP's public API reference describes.
"""

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402

WORK = "/work/channels/"
KINDS = {
    "rgb-u8": (Gimp.ImageBaseType.RGB, Gimp.ImageType.RGB_IMAGE, Gimp.Precision.U8_NON_LINEAR),
    "rgb-float": (Gimp.ImageBaseType.RGB, Gimp.ImageType.RGB_IMAGE, Gimp.Precision.FLOAT_LINEAR),
    "gray-u16": (Gimp.ImageBaseType.GRAY, Gimp.ImageType.GRAY_IMAGE, Gimp.Precision.U16_LINEAR),
}


def file_of(name):
    """The file `name` in the work folder."""
    return Gio.File.new_for_path(WORK + name)


def put(channel):
    """Gives `channel` the slope that `record_channels.py` drew."""
    whole = Gegl.Rectangle.new(0, 0, 70, 66)
    with open(WORK + "slope.raw", "rb") as file:
        channel.get_buffer().set(whole, "Y float", file.read())
    channel.update(0, 0, 70, 66)


def save(name):
    """Saves a picture with one layer and two channels: a slope, which shows, and an ellipse that
    was a selection."""
    base, kind, precision = KINDS[name]
    image = Gimp.Image.new_with_precision(70, 66, base, precision)
    layer = Gimp.Layer.new(image, "Below", 70, 66, kind, 100.0, Gimp.LayerMode.NORMAL)
    image.insert_layer(layer, None, 0)
    slope = Gimp.Channel.new(image, "Slope", 70, 66, 50.0, Gegl.Color.new("red"))
    image.insert_channel(slope, None, 0)
    put(slope)
    image.select_ellipse(Gimp.ChannelOps.REPLACE, 5.0, 8.0, 50.0, 40.0)
    Gimp.Selection.save(image).set_name("Ellipse")
    Gimp.Selection.none(image)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of(name + ".xcf"), None)
    image.delete()


def look(name):
    """Opens `name`.xcf, and writes how much of each pixel GIMP selects by each of its channels, the
    topmost first."""
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file_of(name + ".xcf"))
    whole = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    with open(WORK + name + ".seen", "wb") as out:
        for channel in image.get_channels():
            image.select_item(Gimp.ChannelOps.REPLACE, channel)
            buffer = image.get_selection().get_buffer()
            out.write(bytes(buffer.get(whole, 1.0, "Y float", Gegl.AbyssPolicy.NONE)))
    image.delete()


for one in NAMES:  # noqa: F821
    if ACTION == "save":  # noqa: F821
        save(one)
    look(one)
