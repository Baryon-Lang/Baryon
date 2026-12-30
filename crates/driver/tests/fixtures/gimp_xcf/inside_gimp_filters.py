"""The part of `record_filters.py` that runs inside GIMP's own Python: saves files whose layers have
filters, and what GIMP shows of them. It uses only what GIMP's public API reference describes.
"""

import sys

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
sys.path.insert(0, "/work/filters")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402
from filters import CASES, MORE  # noqa: E402

QUIET = Gimp.RunMode.NONINTERACTIVE
SIDE = 60  # pixels of each picture
PLACES = {"soft": (9, 8), "spot": (6, 6)}
WHOLE = Gimp.Precision.U16_NON_LINEAR


def file_of(name):
    """The file `name` in the work folder."""
    return Gio.File.new_for_path("/work/filters/" + name)


def value_of(operation, name, value):
    """The setting `name` of `operation` as GIMP takes it."""
    if name == "trc":
        return getattr(Gimp.TRCType, value)
    if name == "channel":
        return getattr(Gimp.HistogramChannel, value)
    if name == "mode":
        return getattr(Gimp.DesaturateMode, value)
    if name == "range":
        return getattr(Gimp.HueRange, value)
    if name in ("color", "background"):
        color = Gegl.Color.new("black")
        color.set_rgba(*value, 1.0)
        return color
    if name == "curve":
        curve = Gimp.Curve.new()
        curve.set_curve_type(Gimp.CurveType.SMOOTH)
        for x, y in value:
            curve.add_point(x, y)
        return curve
    return value


def drawing(name):
    """The first layer of the picture `name`."""
    return Gimp.file_load(QUIET, file_of(name + ".png")).get_layers()[0]


def put(image, drawn, name, at, group=None):
    """A copy of the layer `drawn` on top of `image`, or of its `group`."""
    layer = Gimp.Layer.new_from_drawable(drawn, image)
    layer.set_name(name)
    image.insert_layer(layer, group, 0)
    layer.set_offsets(*at)
    return layer


def use(layer, operation, settings=None, **more):
    """Puts a filter on `layer`. `more` can say its `opacity`, `mode` and if it is `visible`."""
    change = Gimp.DrawableFilter.new(layer, operation, operation)
    for group in settings if isinstance(settings, list) else [settings or {}]:
        for name, value in group.items():
            change.get_config().set_property(name, value_of(operation, name, value))
    if "opacity" in more:
        change.set_opacity(more["opacity"])
    if "mode" in more:
        change.set_blend_mode(more["mode"])
    change.update()
    layer.append_filter(change)
    change.set_visible(more.get("visible", True))


def save(image, name):
    """Saves `image` as the file `name`.xcf."""
    Gimp.file_save(QUIET, image, file_of(name + ".xcf"), None)


def shown(image):
    """What GIMP shows of `image`, as a layer."""
    return Gimp.Layer.new_from_visible(image, image, "shown")


def every_filter(cases, file):
    """Each filter of `cases` on a layer of its own, and in a second file what GIMP shows of each
    alone."""
    drawn = {name: drawing(name) for name in PLACES}
    image = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, WHOLE)
    seen = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, WHOLE)
    layers = []
    for operation, picture, settings in cases:
        layers.append(put(image, drawn[picture], operation, PLACES[picture]))
        use(layers[-1], operation, settings)
    save(image, file)
    for layer in layers:
        layer.set_visible(False)
    for layer in layers:
        layer.set_visible(True)
        put(seen, shown(image), layer.get_name(), (0, 0))
        layer.set_visible(False)
    save(seen, file + "-seen")


def stack():
    """Filters that follow each other, one that is off, and one on a masked layer in a group."""
    image = Gimp.Image.new(SIDE, SIDE, Gimp.ImageBaseType.RGB)
    soft, spot = drawing("soft"), drawing("spot")
    ground = put(image, spot, "Ground", (6, 6))
    use(ground, "gegl:invert-gamma")
    use(ground, "gegl:pixelize", {"size-x": 7, "size-y": 7})
    group = Gimp.GroupLayer.new(image, "Group")
    image.insert_layer(group, None, 0)
    masked = put(image, soft, "Masked", (20, 5), group)
    image.select_ellipse(Gimp.ChannelOps.REPLACE, 22, 6, 9, 10)
    masked.add_mask(masked.create_mask(Gimp.AddMaskType.SELECTION))
    Gimp.Selection.none(image)
    use(masked, "gegl:motion-blur-linear", {"length": 9.0, "angle": 0.0})
    over = put(image, soft, "Over the edge", (-4, 40))
    over.set_mode(Gimp.LayerMode.MULTIPLY)
    use(over, "gegl:box-blur", {"radius": 3})
    use(over, "gimp:desaturate", {"mode": "LUMA"}, visible=False)
    use(over, "gimp:posterize", {"levels": 4})
    save(image, "filters-stack")
    seen = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, WHOLE)
    put(seen, shown(image), "stack", (0, 0))
    save(seen, "filters-stack-seen")


def parts(file, precision):
    """Filters that change a part of a layer: with a soft edge, beside the edge of the layer, moved
    away with it, and one that misses it. The blur is narrow because GIMP's wide one is lopsided at
    the right and lower edges of a layer. What GIMP shows is that of the file opened again, since it
    reads soft edges of 8 bits in another way than it made them."""
    image = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, precision)
    Gimp.context_set_feather_radius(6, 6)
    for operation, at, box, softly in [
        ("gegl:invert-gamma", (6, 6), (12, 12, 20, 20), True),
        ("gegl:gaussian-blur", (30, 4), (36, 0, 40, 20), False),
        ("gegl:invert-gamma", (4, 34), (0, 30, 20, 20), True),
        ("gegl:invert-gamma", (36, 34), (0, 0, 9, 9), False),
    ]:
        layer = put(image, drawing("soft"), operation, at)
        Gimp.context_set_feather(softly)
        image.select_ellipse(Gimp.ChannelOps.REPLACE, *box)
        settings = {"std-dev-x": 0.9, "std-dev-y": 0.9} if "blur" in operation else {}
        use(layer, operation, settings)
        if at == (4, 34):
            layer.set_offsets(9, 36)
    Gimp.Selection.none(image)
    save(image, file)
    again = Gimp.file_load(QUIET, file_of(file + ".xcf"))
    seen = Gimp.Image.new_with_precision(SIDE, SIDE, Gimp.ImageBaseType.RGB, WHOLE)
    put(seen, shown(again), "parts", (0, 0))
    save(seen, file + "-seen")


def refused():
    """Layers whose filters are not read, each in a file of its own."""
    for name in ["part", "mode", "unknown", "group"]:
        image = Gimp.Image.new(SIDE, SIDE, Gimp.ImageBaseType.RGB)
        layer = put(image, drawing("soft"), "Paint", (9, 8))
        if name == "group":
            layer = Gimp.GroupLayer.new(image, "Group")
            image.insert_layer(layer, None, 0)
            put(image, drawing("soft"), "Inside", (9, 8), layer)
        more = {"part": {"opacity": 0.5}, "mode": {"mode": Gimp.LayerMode.MULTIPLY}}
        operation = "gegl:waves" if name == "unknown" else "gegl:invert-gamma"
        use(layer, operation, **more.get(name, {}))
        save(image, "filters-" + name)


every_filter(CASES, "filters")
every_filter(MORE, "filters-more")
stack()
parts("filters-parts", Gimp.Precision.U8_NON_LINEAR)
parts("filters-parts-deep", WHOLE)
refused()
