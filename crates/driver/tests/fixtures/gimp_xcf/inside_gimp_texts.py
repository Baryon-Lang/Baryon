"""The part of `record_texts.py` that runs inside GIMP's own Python: saves files with text layers,
or changes the texts of one that Baryon wrote. It uses only what GIMP's public API reference
describes.
"""

import gi

gi.require_version("Gegl", "0.4")
gi.require_version("Gimp", "3.0")
from gi.repository import Gegl, Gimp, Gio  # noqa: E402

WORK = "/work/texts/"
SIDE = Gimp.TextJustification


def file_of(name):
    """The file `name` in the work folder."""
    return Gio.File.new_for_path(WORK + name)


def save():
    """Saves a picture of 160 by 120 pixels whose layers are texts, named for what is in them."""
    image = Gimp.Image.new(160, 120, Gimp.ImageBaseType.RGB)
    image.set_resolution(144.0, 144.0)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")

    def put(name, words, size, at, unit=None):
        layer = Gimp.TextLayer.new(image, words, font, size, unit or Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        return layer

    plain = put("Signs", 'é "q"\nback\\slash (x)', 14.0, (10, 5))
    color = Gegl.Color.new("black")
    color.set_rgba(0.2, 0.4, 0.9, 1.0)  # light, not sRGB numbers
    plain.set_color(color)
    put("Left", "Hxp\njfg\nHx", 24.0, (4, 6))
    put("Center", "jf\nHxpq", 18.0, (12, -3)).set_justification(SIDE.CENTER)
    right = put("Right", "jf\nHxpq", 30.5, (40, 20))
    right.set_justification(SIDE.RIGHT)
    right.set_line_spacing(7.0)
    put("Points", "Hp", 12.0, (90, 60), Gimp.Unit.point())
    put("Apart", "Hp", 12.0, (90, 60)).set_letter_spacing(3.0)
    put("Indent", "Hp", 12.0, (90, 60)).set_indent(5.0)
    put("Box", "words that go on", 12.0, (90, 60)).resize(40.0, 50.0)
    put("Marks", "x", 12.0, (90, 60)).set_markup("<b>bold</b> not")
    put("Outline", "Hp", 12.0, (90, 60)).set_outline(Gimp.TextOutline.STROKE_ONLY)
    painted = put("Painted", "Hp", 12.0, (90, 60))
    Gimp.context_set_foreground(color)
    painted.edit_fill(Gimp.FillType.FOREGROUND)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("newer.xcf"), None)


def save_boxes():
    """Saves a picture of 300 by 200 pixels with texts in boxes, whose lines break by themselves."""
    image = Gimp.Image.new(300, 200, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    words = "The moon rises over the sea, and\nnobody  sees it from the harbour."
    for name, side, at, wide, high in [
        ("Left", SIDE.LEFT, (0, 0), 140, 150), ("Right", SIDE.RIGHT, (150, 0), 140, 150),
        ("Center", SIDE.CENTER, (0, 20), 111, 160), ("Fill", SIDE.FILL, (150, 20), 140, 150),
        ("Low", SIDE.LEFT, (20, 150), 180, 27),
    ]:
        layer = Gimp.TextLayer.new(image, words, font, 16.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        layer.set_justification(side)
        layer.resize(wide, high)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("boxes.xcf"), None)


def save_filtered():
    """Saves a picture of 160 by 120 pixels with texts that have filters."""
    image = Gimp.Image.new(160, 120, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    for name, at, filters in [
        ("Shadow", (10, 12), [("gegl:dropshadow", {"x": 3.0, "y": 4.0, "radius": 2.0}, True)]),
        ("Two", (60, 60), [
            ("gegl:invert-gamma", {}, True),
            ("gegl:gaussian-blur", {"std-dev-x": 2.0, "std-dev-y": 2.0}, False),
            ("gegl:dropshadow", {"x": 0.0, "y": 0.0, "radius": 0.0, "grow-radius": 3.0}, True),
        ]),
    ]:
        layer = Gimp.TextLayer.new(image, name, font, 28.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        for operation, settings, is_visible in filters:
            each = Gimp.DrawableFilter.new(layer, operation, operation)
            for setting, value in settings.items():
                each.get_config().set_property(setting, value)
            each.update()
            layer.append_filter(each)
            each.set_visible(is_visible)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("filtered.xcf"), None)


def save_marked():
    """Saves a picture of 400 by 300 pixels at 144 pixels an inch, with texts whose letters look
    different from each other."""
    image = Gimp.Image.new(400, 300, Gimp.ImageBaseType.RGB)
    image.set_resolution(144.0, 144.0)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    # The name that GIMP's own text tool gives a font, which it writes with what finds it.
    serif = Gimp.Font.get_by_name("DejaVu Serif Bold").get_pango_font_description().to_string()
    for name, at, marks in [
        ("Colors", (10, 5), 'The <span foreground="#ff4040">red</span> &amp; '
         '<span foreground="#4080ff80">blue</span> &lt;moon&gt;'),
        ("Sizes", (10, 50), 'low <span size="40960">High</span>\n<span size="10240">small</span> x'),
        ("Fonts", (10, 160), 'A <span font="DejaVu Serif Bold">serif</span> <b>bold</b> '
         f'<span font="{serif}">B</span>'),
        ("Inside", (10, 200), '<span foreground="#00aa00">out <span size="30720">in</span></span>'),
        ("Lines", (10, 240), "an <u>underlined</u> word"),
        ("Raised", (200, 240), 'x<span rise="5000">2</span>'),
    ]:
        layer = Gimp.TextLayer.new(image, "x", font, 24.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        layer.set_markup(marks)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("marked.xcf"), None)


def save_lined():
    """Saves a picture of 400 by 300 pixels with texts that have lines under and through letters."""
    image = Gimp.Image.new(400, 300, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    for name, size, at, marks in [
        ("Some", 24.0, (10, 5), "Moon <u>and gypsy</u> sea"),
        ("Both", 40.0, (10, 40), "<s>Moon</s> <u><s>gypsy</s></u>"),
        ("All", 30.0, (10, 100), "<u>two\nlines go</u>"),
        ("Sizes", 30.0, (200, 100), '<u>ab <span size="14400" foreground="#ff0000">big</span></u>'),
        ("Span", 24.0, (10, 200), 'a <span underline="single" strikethrough="true">pair </span>of'),
        ("Through", 30.0, (150, 200), '<s>as <span size="9216">one</span></s>'),
        ("Apart", 30.0, (150, 250), '<s>as <span foreground="#ff0000"><u>one</u></span> go</s>'),
        ("Double", 24.0, (10, 240), '<span underline="double">double</span>'),
    ]:
        layer = Gimp.TextLayer.new(image, "x", font, size, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        layer.set_markup(marks)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("lined.xcf"), None)


def save_outlined():
    """Saves a picture of 420 by 320 pixels with texts that have a line along their letters."""
    image = Gimp.Image.new(420, 320, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    fill, only = Gimp.TextOutline.STROKE_FILL, Gimp.TextOutline.STROKE_ONLY
    side, join = Gimp.TextOutlineDirection, Gimp.JoinStyle
    for name, at, said, kind, where, width, corner, limit in [
        ("Outside", (10, 5), "AMx", fill, side.OUTER, 5.5, join.MITER, 2.0),
        ("Inside", (200, 5), "AMx", fill, side.INNER, 1.5, join.BEVEL, 2.0),
        ("Middle", (10, 100), "AMx\nil", only, side.CENTERED, 1.5, join.ROUND, 2.0),
        ("Hollow", (200, 100), "gyo", only, side.OUTER, 3.0, join.MITER, 10.0),
        ("Box", (200, 200), "l l", fill, side.OUTER, 2.0, join.ROUND, 2.0),
    ]:
        layer = Gimp.TextLayer.new(image, said, font, 60.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        if name == "Box":
            layer.resize(120, 90)
        layer.set_outline(kind)
        layer.set_outline_direction(where)
        layer.set_outline_width(width, Gimp.Unit.pixel())
        layer.set_outline_join_style(corner)
        layer.set_outline_miter_limit(limit)
        layer.set_outline_color(Gegl.Color.new("red"))
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("outlined.xcf"), None)


def save_raised():
    """Saves a picture of 500 by 420 pixels with texts of which some letters stand higher or lower
    than their line, or have more or less space between them."""
    image = Gimp.Image.new(500, 420, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    for name, at, apart, marks in [
        ("Above", (10, 5), 0.0, 'l<span rise="10240">l</span>l'),
        ("Below", (120, 5), 0.0, 'l<span rise="-10240">l</span>l\nl'),
        (
            "Lines", (230, 5), 0.0,
            '<u>l<span rise="20480">l</span></u><s><span rise="10240">l</span>l</s>',
        ),
        ("Space", (10, 150), 0.0, 'l<span letter_spacing="10240">ll</span>l'),
        ("Less", (180, 150), 10.0, 'l<span letter_spacing="0">ll</span>l'),
        ("Ends", (330, 150), 0.0, '<span letter_spacing="20480"><u>l</u></span>ll'),
        ("All", (10, 260), 0.0, '<span rise="5120" letter_spacing="5120">lll</span>'),
        ("Small", (330, 260), 0.0, "l<sup>l</sup>"),
    ]:
        layer = Gimp.TextLayer.new(image, "x", font, 60.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        layer.set_letter_spacing(apart)
        layer.set_markup(marks)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("raised.xcf"), None)


def save_indented():
    """Saves a picture of 640 by 700 pixels with texts whose first lines, or those after them, begin
    farther in."""
    image = Gimp.Image.new(640, 700, Gimp.ImageBaseType.RGB)
    font = Gimp.Font.get_by_name("DejaVu Sans Book")
    side = Gimp.TextJustification
    long, short = "ll ll ll ll\nll ll ll", "ll ll\nl"
    for name, at, words, indent, where, wide in [
        ("Left", (10, 5), short, 20.0, side.LEFT, 0),
        ("Right", (150, 5), short, 20.0, side.RIGHT, 0),
        ("Little", (290, 5), short, 2.0, side.RIGHT, 0),
        ("Center", (410, 5), short, 20.0, side.CENTER, 0),
        ("Out", (520, 5), short, -20.0, side.LEFT, 0),
        ("Box", (10, 150), long, 20.0, side.LEFT, 120),
        ("Hanging", (140, 150), long, -20.0, side.LEFT, 120),
        ("Box right", (270, 150), long, 20.0, side.RIGHT, 120),
        ("Box center", (400, 150), long, 20.0, side.CENTER, 100),
        ("Filled", (10, 430), long, 20.0, side.FILL, 120),
        ("Hanging filled", (140, 430), long, -20.0, side.FILL, 120),
        ("Breaks sooner", (270, 430), "ll ll ll", 20.0, side.LEFT, 100),
    ]:
        layer = Gimp.TextLayer.new(image, words, font, 60.0, Gimp.Unit.pixel())
        image.insert_layer(layer, None, 0)
        layer.set_offsets(*at)
        layer.set_name(name)
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        if wide > 0:
            layer.resize(wide, 270)
        layer.set_justification(where)
        layer.set_indent(indent)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("indented.xcf"), None)


def save_dashed():
    """Writes the texts of a file of ours anew, whose outlines have dashes, and saves them."""
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file_of("ours.xcf"))
    for layer in image.get_layers():
        if not layer.is_text_layer():
            image.remove_layer(layer)
            continue
        words = layer.get_text()
        layer.set_hint_style(Gimp.TextHintStyle.NONE)
        layer.set_text(words + " ")
        layer.set_text(words)
    Gimp.file_save(Gimp.RunMode.NONINTERACTIVE, image, file_of("dashed.xcf"), None)


def change():
    """Opens the file that one of the programs `texts*.byn` wrote, says what each text is and
    which filters it has, and writes each anew."""
    image = Gimp.file_load(Gimp.RunMode.NONINTERACTIVE, file_of("written.xcf"))
    for layer in image.get_layers():
        if not layer.is_text_layer():
            print("CHECK", layer.get_name(), "is no text", flush=True)
            continue
        size, unit = layer.get_font_size()
        words, before = layer.get_text(), layer.get_offsets()[1:]
        room = (layer.get_width(), layer.get_height())
        said = [words, layer.get_font().get_name(), round(size, 3), unit.get_name()]
        said += [layer.get_justification().value_nick, round(layer.get_line_spacing(), 3)]
        said += [round(layer.get_letter_spacing(), 3), round(layer.get_indent(), 3)]
        said += [[round(part, 4) for part in layer.get_color().get_rgba()]]
        marks = layer.get_markup()
        if marks:
            layer.set_markup("<markup>x</markup>")
            layer.set_markup(marks)
            said += [marks]
        else:
            layer.set_text(words + " ")
            layer.set_text(words)
        if layer.get_outline() != Gimp.TextOutline.NONE:
            width = layer.get_outline_width()
            said += [layer.get_outline().value_nick, layer.get_outline_direction().value_nick]
            said += [round(width[0], 3), layer.get_outline_join_style().value_nick]
            said += [round(layer.get_outline_miter_limit(), 3)]
            said += [[round(part, 4) for part in layer.get_outline_color().get_rgba()]]
        kept = "stays" if layer.get_offsets()[1:] == before else "moved"
        filters = [
            each.get_operation_name() + ("" if each.get_visible() else " off")
            for each in layer.get_filters()
        ]
        after = (layer.get_width(), layer.get_height())
        print("CHECK", layer.get_name(), said, kept, "at", before, filters, room, after, flush=True)


ACTIONS = {
    "save": save,
    "box": save_boxes,
    "filter": save_filtered,
    "mark": save_marked,
    "line": save_lined,
    "outline": save_outlined,
    "raise": save_raised,
    "indent": save_indented,
    "dash": save_dashed,
    "change": change,
}
ACTIONS[ACTION]()  # noqa: F821
