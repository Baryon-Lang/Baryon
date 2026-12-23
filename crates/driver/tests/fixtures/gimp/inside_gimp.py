"""The part of `record.py` that runs inside GIMP's own Python: calls GIMP for each case and leaves
what it gives in /work. It uses only what GIMP's public API reference describes.
"""

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402

COLORS = {
    "light": "RGB float",
    "lab": "CIE Lab float",
    "lch": "CIE LCH(ab) float",
    "hsv": "HSV float",
    "hsl": "HSL float",
    "cmyk": "CMYK float",
}
QUIET = Gimp.RunMode.NONINTERACTIVE


def opened(name):
    """The image in the file `name`."""
    return Gimp.file_load(QUIET, Gio.File.new_for_path("/work/" + name))


def samples(image, kind):
    """The numbers of an image's first layer in the pixel format `kind`."""
    area = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    buffer = image.get_layers()[0].get_buffer()
    return bytes(buffer.get(area, 1.0, kind, Gegl.AbyssPolicy.NONE))


def kept(name, data):
    """Writes the bytes `data` for `record.py`."""
    with open("/work/" + name, "wb") as out:
        out.write(data)


def recorded():
    """Every case."""
    chart = opened("chart.png")
    for name, kind in COLORS.items():
        kept(name + ".raw", samples(chart, kind))

    for name, source, precision, base in [
        ("rgb8", "color.png", Gimp.Precision.U8_NON_LINEAR, None),
        ("rgb16", "color.png", Gimp.Precision.U16_NON_LINEAR, None),
        ("rgba8", "clear.png", Gimp.Precision.U8_NON_LINEAR, None),
        ("rgba16", "clear.png", Gimp.Precision.U16_NON_LINEAR, None),
        ("grey8", "color.png", Gimp.Precision.U8_NON_LINEAR, "grey"),
        ("grey16", "clear.png", Gimp.Precision.U16_NON_LINEAR, "grey"),
        ("indexed", "color.png", Gimp.Precision.U8_NON_LINEAR, "indexed"),
    ]:
        image = opened(source)
        if image.get_precision() != precision:
            image.convert_precision(precision)
        if base == "grey":
            image.convert_grayscale()
        elif base == "indexed":
            image.convert_indexed(
                Gimp.ConvertDitherType.NONE, Gimp.ConvertPaletteType.GENERATE, 16, False, False, ""
            )
        Gimp.file_save(QUIET, image, Gio.File.new_for_path(f"/work/{name}.png"), None)
        deep = "u16" if precision == Gimp.Precision.U16_NON_LINEAR else "u8"
        kept(name + ".raw", samples(opened(name + ".png"), "R'G'B'A " + deep))
    kept("version", Gimp.version().encode())


recorded()
