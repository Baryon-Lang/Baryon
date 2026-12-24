"""Writes `text_boxes.txt`: what `text_boxes.byn` prints, made by Pillow 13.0.0 with the same calls.

The boxes come from `ImageDraw.textbbox`, which takes text of several lines, and which Pillow's
`ImageDraw.text` agrees with. Run it from this directory with Pillow installed.
"""

from PIL import Image, ImageDraw, ImageFont

draw = ImageDraw.Draw(Image.new("L", (9, 9)))
font = ImageFont.truetype("baryon-test.ttf", 40, layout_engine=ImageFont.Layout.BASIC)
lines = []


def boxed(text, **settings):
    """The box around `text` at the corner of a picture."""
    return tuple(int(edge) for edge in draw.textbbox((0, 0), text, font=font, **settings))


for text in ["Viol", "il\nViol\nl", "V", " ", ""]:
    for across in "lmr":
        for down in "amsdtb":
            if "\n" in text and down in "tb":
                continue
            for align in ["left", "center", "right"]:
                for stroke in [0, 3]:
                    box = boxed(text, stroke_width=stroke, anchor=across + down, align=align)
                    shown = text.replace("\n", "|")
                    lines.append(f"{shown!r} {across}{down} {align} {stroke} {box}")
for text in ["Viol", "il\nViol\nl"]:
    for spacing in [0, 7, -5]:
        lines.append(f"{spacing} {boxed(text, spacing=spacing)}")
with open("text_boxes.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(lines) + "\n")
