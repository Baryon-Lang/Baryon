"""The part of `record.py` that runs inside GIMP's own Python: saves XCF files and what GIMP shows
for each. It uses only what GIMP's public API reference describes.
"""

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402

WORK = "/work/xcf/"
MODES = Gimp.LayerMode
TYPES = {"RGB": Gimp.ImageBaseType.RGB, "GRAY": Gimp.ImageBaseType.GRAY}


def raw(name):
    """The bytes of a picture or a mask that `record.py` drew."""
    with open(WORK + name + ".raw", "rb") as file:
        return file.read()


def file_of(name):
    """The file `name` in the work folder."""
    return Gio.File.new_for_path(WORK + name)


def save(image, name):
    """Saves `image` as `name`.xcf."""
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of(name + ".xcf"), None)


def view(name):
    """Opens `name`.xcf, or the .png of what GIMP 2.8 has "-seen", and keeps what is seen of it:
    red, green, blue and alpha in linear light. GIMP rounds that to the image's own samples, so it
    is asked for floats first, but not for "extras", where that loses the pixels of a text layer,
    nor for a palette, which has no floats."""
    file = file_of(name + (".png" if name.endswith("-seen") else ".xcf"))
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file)
    if name != "extras" and "indexed" not in name:
        image.convert_precision(Gimp.Precision.FLOAT_LINEAR)
    seen = Gimp.Layer.new_from_visible(image, image, "seen")
    whole = Gegl.Rectangle.new(0, 0, image.get_width(), image.get_height())
    data = seen.get_buffer().get(whole, 1.0, "RGBA float", Gegl.AbyssPolicy.NONE)
    with open(WORK + name + ".view", "wb") as out:
        out.write(bytes(data))
    image.delete()


def add(image, parent, name, wide, high, at, alpha=True, mode=MODES.NORMAL, opacity=100.0):
    """A layer of `wide` by `high` pixels of the picture `name`, on top in `parent`."""
    kinds = Gimp.ImageType
    kind = kinds.RGBA_IMAGE if alpha else kinds.RGB_IMAGE
    if image.get_base_type() == TYPES["GRAY"]:
        kind = kinds.GRAYA_IMAGE if alpha else kinds.GRAY_IMAGE
    layer = Gimp.Layer.new(image, name, wide, high, kind, opacity, mode)
    image.insert_layer(layer, parent, 0)
    layer.set_offsets(*at)
    whole = Gegl.Rectangle.new(0, 0, wide, high)
    layer.get_buffer().set(whole, "R'G'B'A float", raw(f"picture-{wide}x{high}"))
    layer.update(0, 0, wide, high)
    return layer


def masked(layer):
    """Puts a mask on `layer`, whose size `record.py` must have drawn."""
    made = layer.create_mask(Gimp.AddMaskType.WHITE)
    layer.add_mask(made)
    wide, high = made.get_width(), made.get_height()
    whole = Gegl.Rectangle.new(0, 0, wide, high)
    made.get_buffer().set(whole, "Y float", raw(f"mask-{wide}x{high}"))
    made.update(0, 0, wide, high)
    return layer


def grouped(image, parent, name, mode=MODES.NORMAL, opacity=100.0):
    """An empty group on top in `parent`."""
    made = Gimp.GroupLayer.new(image, name)
    image.insert_layer(made, parent, 0)
    made.set_mode(mode)
    made.set_opacity(opacity)
    return made


def layers():
    """A picture of more than one tile with every kind of layer."""
    image = Gimp.Image.new(70, 66, TYPES["RGB"])
    add(image, None, "Ground", 70, 66, (0, 0), alpha=False)
    group = grouped(image, None, "Group", MODES.MULTIPLY, 80.0)
    add(image, group, "Left of the edge", 30, 20, (-5, 3))
    add(image, group, "Überlay ✓", 30, 20, (20, 40), mode=MODES.OVERLAY)
    masked(group)
    outer = grouped(image, None, "Outer")
    inner = grouped(image, outer, "Passes", MODES.PASS_THROUGH, 60.0)
    add(image, inner, "Deep", 30, 20, (38, 10), mode=MODES.SCREEN)
    masked(add(image, outer, "Masked", 30, 20, (30, 30), opacity=70.0))
    grouped(image, None, "Empty")
    add(image, None, "Hidden", 30, 20, (0, 0)).set_visible(False)
    off = masked(add(image, None, "Mask turned off", 30, 20, (45, 50), mode=MODES.HSV_HUE))
    off.set_apply_mask(False)
    last = add(image, None, "Clipped", 30, 20, (10, 25), mode=MODES.LCH_COLOR, opacity=50.0)
    last.set_composite_mode(Gimp.LayerCompositeMode.UNION)
    save(image, "layers")


def precisions():
    """A small picture in every kind of sample, in colour, in grey and with a palette."""
    kinds = [name for name in dir(Gimp.Precision) if name.isupper()]
    linear = [k for k in kinds if k.endswith(("_LINEAR", "_NON_LINEAR"))]
    for base in ["RGB", "GRAY"]:
        for kind in linear:
            image = Gimp.Image.new_with_precision(
                9, 7, TYPES[base], getattr(Gimp.Precision, kind)
            )
            add(image, None, "Below", 9, 7, (0, 0), alpha=False)
            masked(add(image, None, "Above", 9, 7, (0, 0), mode=MODES.MULTIPLY))
            save(image, f"{base}-{kind}".lower().replace("_", "-"))
    image = Gimp.Image.new(9, 7, TYPES["RGB"])
    add(image, None, "Below", 9, 7, (0, 0), alpha=False)
    add(image, None, "Above", 9, 7, (0, 0))
    dither, palette = Gimp.ConvertDitherType.NONE, Gimp.ConvertPaletteType.GENERATE
    image.convert_indexed(dither, palette, 16, False, False, "")
    save(image, "indexed")


def extras():
    """What a file can hold beside its layers."""
    image = Gimp.Image.new(9, 7, TYPES["RGB"])
    layer = add(image, None, "Below", 9, 7, (0, 0))
    layer.set_lock_alpha(True)
    layer.set_lock_position(True)
    layer.set_color_tag(Gimp.ColorTag.RED)
    text = Gimp.TextLayer.new(image, "a", Gimp.context_get_font(), 6.0, Gimp.Unit.pixel())
    image.insert_layer(text, None, 0)
    text.set_name("Text")
    image.add_hguide(3)
    image.add_sample_point(2, 2)
    channel = Gimp.Channel.new(image, "Saved", 9, 7, 50.0, Gegl.Color.new("red"))
    image.insert_channel(channel, None, 0)
    channel.set_visible(False)  # a channel that shows tints the picture while it is edited
    path = Gimp.Path.new(image, "Line")
    image.insert_path(path, None, 0)
    path.bezier_stroke_new_moveto(1.0, 1.0)
    image.attach_parasite(Gimp.Parasite.new("gimp-comment", 1, list(b"made for a test\0")))
    image.set_color_profile(Gimp.ColorProfile.new_rgb_srgb())
    save(image, "extras")


def refused():
    """Files whose pictures a stack of layers cannot make, and one in the mode Dissolve."""
    for name, mode in [
        ("dissolve", MODES.DISSOLVE), ("erase", MODES.ERASE)
    ]:
        image = Gimp.Image.new(9, 7, TYPES["RGB"])
        add(image, None, "Above", 9, 7, (0, 0), mode=mode)
        save(image, name)
    for name in ["blend-space", "composite-space", "effect", "floating"]:
        image = Gimp.Image.new(9, 7, TYPES["RGB"])
        layer = add(image, None, "Above", 9, 7, (0, 0), mode=MODES.MULTIPLY)
        if name == "blend-space":
            layer.set_blend_space(Gimp.LayerColorSpace.RGB_PERCEPTUAL)
        elif name == "composite-space":
            layer.set_composite_space(Gimp.LayerColorSpace.RGB_PERCEPTUAL)
        elif name == "effect":
            layer.append_filter(Gimp.DrawableFilter.new(layer, "gegl:gaussian-blur", "Blur"))
        else:
            image.select_rectangle(Gimp.ChannelOps.REPLACE, 1, 1, 4, 4)
            Gimp.Selection.float(image, [layer], 1, 1)
        save(image, name)


def pasted():
    """A picture with something pasted that still floats above a layer, below another."""
    image = Gimp.Image.new(12, 10, TYPES["RGB"])
    for name, kind, box, color in [
        ("Below", "RGB_IMAGE", (0, 0, 12, 10), "#4080c0"),
        ("Above", "RGBA_IMAGE", (2, 2, 7, 6), "#e0a040"),
        ("Over", "RGBA_IMAGE", (5, 0, 4, 10), "#20c040"),
    ]:
        kind = getattr(Gimp.ImageType, kind)
        layer = Gimp.Layer.new(image, name, box[2], box[3], kind, 100.0, MODES.NORMAL)
        image.insert_layer(layer, None, 0)
        layer.set_offsets(box[0], box[1])
        Gimp.context_set_foreground(Gegl.Color.new(color))
        layer.edit_fill(Gimp.FillType.FOREGROUND)
    image.select_rectangle(Gimp.ChannelOps.REPLACE, 2, 3, 5, 2)
    Gimp.Selection.float(image, [image.get_layer_by_name("Above")], 1, 1)
    save(image, "floating-plain")


def recorded():
    """Every file."""
    for make in [layers, precisions, extras, refused, pasted]:
        make()


exec("recorded()" if ACTION == "save" else "[view(name) for name in NAMES]")  # noqa: F821
