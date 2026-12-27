"""The part of `record.py` that runs inside GIMP's own Python: calls GIMP for each case and leaves
what it gives in /work. It uses only what GIMP's public API reference describes.
"""

import sys

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
sys.path.insert(0, "/work")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402
from blend import BLENDS  # noqa: E402
from blur import BLURS, LENSES, RECURSIVE, SMOOTHS  # noqa: E402
from edges import EDGE, EDGES, SHARPENS  # noqa: E402
from hues import CLEAR, HUES  # noqa: E402
from local import SOFTS, SPOTS  # noqa: E402
from maps import MAPS  # noqa: E402
from parts import ENDS, MODELS, PALETTE  # noqa: E402
from signals import ALIENS, HOTS  # noqa: E402
from spread import SPREADS  # noqa: E402
from tones import CURVES, TONES  # noqa: E402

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
    """The numbers of an image's first layer in the pixel format `kind`, of the part inside the
    image if a blur has made the layer larger."""
    layer = image.get_layers()[0]
    _, left, top = layer.get_offsets()
    area = Gegl.Rectangle.new(-left, -top, image.get_width(), image.get_height())
    buffer = layer.get_buffer()
    return bytes(buffer.get(area, 1.0, kind, Gegl.AbyssPolicy.NONE))


def kept(name, data):
    """Writes the bytes `data` for `record.py`."""
    with open("/work/" + name, "wb") as out:
        out.write(data)


def adjusted(image, operation, settings, kind):
    """The numbers of `image` in the pixel format `kind` after GIMP's `operation`, worked out in
    float so that nothing is rounded or clipped on the way. The image itself does not change."""
    copy = image.duplicate()
    copy.convert_precision(Gimp.Precision.FLOAT_NON_LINEAR)
    layer = copy.get_layers()[0]
    if "A" in kind:
        layer.add_alpha()
    change = Gimp.DrawableFilter.new(layer, operation, operation)
    config = change.get_config()
    for name, value in settings.items():
        if name == "trc":
            value = getattr(Gimp.TRCType, value)
        elif name == "channel":
            value = getattr(Gimp.HistogramChannel, value)
        elif name == "mode":
            value = getattr(Gimp.DesaturateMode, value)
        elif name == "range":
            kinds = Gimp.HueRange if operation == "gimp:hue-saturation" else Gimp.TransferMode
            value = getattr(kinds, value)
        elif name == "color":
            made = Gegl.Color.new("black")
            made.set_rgba(*value, 1.0)
            value = made
        config.set_property(name, value)
    change.update()
    layer.merge_filter(change)
    data = samples(copy, kind)
    copy.delete()
    return data


def spread(image, name, settings, eight, kind):
    """The numbers of `image` in the pixel format `kind` after a case of `spread.py`."""
    if isinstance(settings, dict):
        return adjusted(image, name, settings, kind)
    copy = image.duplicate()
    depth = Gimp.Precision.U8_NON_LINEAR if eight else Gimp.Precision.FLOAT_NON_LINEAR
    copy.convert_precision(depth)
    getattr(copy.get_layers()[0], name)(*settings)
    data = samples(copy, kind)
    copy.delete()
    return data


def blended(below, above, mode, opacity, kind):
    """The red, green, blue and alpha, in linear light, of the layer of the image `above` on that of
    `below`."""
    copy = below.duplicate()
    layer = Gimp.Layer.new_from_drawable(above.get_layers()[0], copy)
    copy.insert_layer(layer, None, 0)
    layer.set_mode(getattr(Gimp.LayerMode, mode))
    layer.set_opacity(opacity)
    layer.set_composite_mode(getattr(Gimp.LayerCompositeMode, kind))
    copy.merge_visible_layers(Gimp.MergeType.CLIP_TO_IMAGE)
    data = samples(copy, "RGBA float")
    copy.delete()
    return data


def blurred(image, operation, settings):
    """The red, green, blue and alpha, in linear light, of `image` after GIMP's `operation`."""
    copy = image.duplicate()
    copy.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    layer = copy.get_layers()[0]
    change = Gimp.DrawableFilter.new(layer, operation, operation)
    for name, value in settings.items():
        change.get_config().set_property(name, value)
    change.update()
    layer.merge_filter(change)
    data = samples(copy, "RGBA float")
    copy.delete()
    return data


def edged(image, operation, settings):
    """What `blurred` gives, but for Edge in sRGB numbers. Those are what it works out, up to 30,
    and GIMP turns numbers so far past 1 into light only roughly."""
    if operation == EDGE:
        return adjusted(image, operation, settings, "R'G'B'A float")
    return blurred(image, operation, settings)


def run(name, image, **settings):
    """The first thing that GIMP's procedure `name` gives for `image`, if any."""
    procedure = Gimp.get_pdb().lookup_procedure(name)
    config = procedure.create_config()
    config.set_property("image", image)
    config.set_core_object_array("drawables", image.get_layers()[:1])
    for setting, value in settings.items():
        config.set_property(setting.replace("_", "-"), value)
    result = procedure.run(config)
    assert result.index(0) == Gimp.PDBStatusType.SUCCESS, name
    return result.index(1) if result.length() > 1 else None


def parted(image, model):
    """The parts that Decompose splits `image` into, one after the other, with empty ones after
    them to make four."""
    copy = image.duplicate()
    copy.convert_precision(Gimp.Precision.FLOAT_NON_LINEAR)
    parts = run("plug-in-decompose", copy, decompose_type=model, layers_mode=True)
    area = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    data = b"".join(
        bytes(layer.get_buffer().get(area, 1.0, "Y' float", Gegl.AbyssPolicy.NONE))
        for layer in parts.get_layers()
    )
    return data.ljust(4 * 4 * area.width * area.height, b"\0")


def color(light):
    """The colour whose linear light is `light`."""
    made = Gegl.Color.new("black")
    made.set_rgba(*light, 1.0)
    return made


def recolored(image, name):
    """The sRGB numbers of `image` after GIMP's Gradient Map or Palette Map."""
    copy = image.duplicate()
    copy.convert_precision(Gimp.Precision.FLOAT_NON_LINEAR)
    run(name, copy)
    return samples(copy, "R'G'B' float")


def cooled(image, system, action):
    """The sRGB numbers of `image` after GIMP's Hot, which rounds to 8 bits."""
    copy = image.duplicate()
    copy.convert_precision(Gimp.Precision.U8_NON_LINEAR)
    run("plug-in-hot", copy, mode=system, action=action, new_layer=False)
    return samples(copy, "R'G'B' float")


def curve(points):
    """GIMP's smooth curve through `points`."""
    made = Gimp.Curve.new()
    made.set_curve_type(Gimp.CurveType.SMOOTH)
    for x, y in points:
        made.add_point(x, y)
    return made


def recorded():
    """Every case."""
    chart = opened("chart.png")
    for name, kind in COLORS.items():
        kept(name + ".raw", samples(chart, kind))

    for name, cases in [("tones", TONES), ("hues", HUES), ("clear", CLEAR)]:
        kept(name + ".raw", b"".join(adjusted(chart, *case) for case in cases))
    kept("parts.raw", b"".join(parted(chart, model) for model in MODELS))
    gradient = Gimp.Gradient.new("ends")
    gradient.segment_set_left_color(0, color(ENDS[0]))
    gradient.segment_set_right_color(0, color(ENDS[1]))
    Gimp.context_set_gradient(gradient)
    palette = Gimp.Palette.new("seven")
    for entry, light in enumerate(PALETTE):
        palette.add_entry(str(entry), color(light))
    Gimp.context_set_palette(palette)
    maps = ["plug-in-gradmap", "plug-in-palettemap"]
    kept("recolored.raw", b"".join(recolored(chart, name) for name in maps))
    signals = [adjusted(chart, *case) for case in ALIENS] + [cooled(chart, *case) for case in HOTS]
    kept("signals.raw", b"".join(signals))
    ramp = opened("ramp.png")
    bends = [adjusted(ramp, "gimp:curves", {"curve": curve(c)}, "R'G'B' float") for c in CURVES]
    kept("curves.raw", b"".join(bends))
    dull = opened("dull.png")
    kept("spread.raw", b"".join(spread(dull, *case) for case in SPREADS))
    below, above = opened("below.png"), opened("above.png")
    for layer in [below, above]:
        layer.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    soft, spot = opened("soft.png"), opened("spot.png")
    kept("blur.raw", b"".join(blurred(soft, *case) for case in BLURS))
    kept("lens.raw", b"".join(blurred(soft, *case) for case in LENSES))
    kept("edges.raw", b"".join(edged(soft, *case) for case in EDGES))
    kept("sharpen.raw", b"".join(blurred(spot, *case) for case in SHARPENS))
    kept("local.raw", b"".join(blurred(soft, *case) for case in SOFTS))
    kept("wider.raw", b"".join(blurred(spot, *case) for case in SPOTS))
    kept("maps.raw", b"".join(blurred(soft, *case) for case in MAPS))
    kept("smooth.raw", b"".join(blurred(soft, *case) for case in SMOOTHS))
    kept("recursive.raw", b"".join(blurred(spot, *case) for case in RECURSIVE))
    kept("blend.raw", b"".join(blended(below, above, *case) for case in BLENDS))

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
