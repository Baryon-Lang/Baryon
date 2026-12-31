"""Writes `texts.psd`: layers with a text, each named for what is special about it. `say.byn` opens
it. No program saved it: it is put together here in the form that text layers have in files that
Photoshop saved, whose settings carry their own names.

    python3 record_texts.py

It needs nothing but Python 3.
"""

import struct
from pathlib import Path

import record_drawn
from record_drawn import block, choice, double, layer, number, tree, wide

# The normal sheets, with what the runs leave out.
PLAIN = {
    "FontSize": 12.0,
    "AutoLeading": True,
    "Tracking": 0,
    "HorizontalScale": 1.0,
    "VerticalScale": 1.0,
    "FontCaps": 0,
    "Underline": False,
    "FillFlag": True,
    "FillColor": {"Type": 1, "Values": [1.0, 0.0, 0.0, 0.0]},
}
LINES = {"Justification": 0, "FirstLineIndent": 0.0, "AutoLeading": 1.2}


def written(value: object) -> bytes:
    """A value in the form of the settings of a text."""
    if isinstance(value, dict):
        return (
            b"<< "
            + b"".join(b"/%s %s\n" % (k.encode(), written(v)) for k, v in value.items())
            + b">>"
        )
    if isinstance(value, list):
        return b"[ " + b"".join(written(item) + b" " for item in value) + b"]"
    if isinstance(value, bool):
        return b"true" if value else b"false"
    if isinstance(value, str):
        data = b"\xfe\xff" + value.encode("utf-16-be")
        for sign in [b"\\", b"(", b")"]:
            data = data.replace(sign, b"\\" + sign)
        return b"(" + data + b")"
    return (
        str(value).lstrip("0").encode()
        if isinstance(value, float) and 0 < value < 1
        else str(value).encode()
    )


def engine(
    text: str, runs: list[tuple[int, dict]], lines: dict | list[dict], shape: dict
) -> bytes:
    """The settings of `text`, whose `runs` say for how many letters each look goes. `lines` is for
    all paragraphs, or has one for each."""
    length = len(text.encode("utf-16-be")) // 2 + 1
    ends = [0] + [i + 1 for i, sign in enumerate(text) if sign == "\r"] + [length]
    paragraphs = [after - before for before, after in zip(ends, ends[1:])]
    each = lines if isinstance(lines, list) else [lines] * len(paragraphs)
    return b"\n\n" + written(
        {
            "EngineDict": {
                "Editor": {"Text": text + "\r"},
                "ParagraphRun": {
                    "RunArray": [{"ParagraphSheet": {"Properties": line}} for line in each],
                    "RunLengthArray": paragraphs,
                },
                "StyleRun": {
                    "RunArray": [{"StyleSheet": {"StyleSheetData": look}} for _, look in runs],
                    "RunLengthArray": [count for count, _ in runs],
                },
                "Rendered": {
                    "Shapes": {
                        "Children": [
                            {"ShapeType": shape["ShapeType"], "Cookie": {"Photoshop": shape}},
                        ]
                    }
                },
            },
            "ResourceDict": {
                "FontSet": [{"Name": "No-Such-Font"}, {"Name": "Another(Font)"}],
                "StyleSheetSet": [{"StyleSheetData": PLAIN}],
                "TheNormalStyleSheet": 0,
                "ParagraphSheetSet": [{"Properties": LINES}],
                "TheNormalParagraphSheet": 0,
            },
        }
    )


def text_layer(
    name: str,
    settings: bytes,
    matrix: tuple = (1.0, 0.0, 0.0, 1.0, 20.0, 40.0),
    way: str = "Hrzn",
    bend: str = "warpNone",
) -> tuple[bytes, bytes]:
    """The record and the pixels of a layer of 8 by 8 pixels, 10 to the right and down."""
    said = tree(
        "TxLr",
        [
            ("Txt ", b"TEXT" + wide("not read")),
            ("Ornt", choice("Ornt", way)),
            ("TextIndex", b"long" + number(4, 0)),
            ("EngineData", b"tdta" + number(4, len(settings)) + settings),
        ],
    )
    warp = tree("warp", [("warpStyle", choice("warpStyle", bend)), ("warpValue", double(0.0))])
    data = number(2, 1) + struct.pack(">6d", *matrix) + number(2, 50) + number(4, 16) + said
    data += number(2, 1) + number(4, 16) + warp + number(4, 0, 0, 0, 0)
    return layer(block("TySh", data) + block("luni", wide(name)), 8, at=10)


def main() -> None:
    """Writes the file."""
    point = {"ShapeType": 0}
    box = {"ShapeType": 1, "BoxBounds": [0.0, 0.0, 100.5, 40.0]}
    look = {"Font": 0, "FontSize": 20.0}
    red = {"Type": 1, "Values": [1.0, 1.0, 0.50196, 0.0]}
    wide_look = look | {"Tracking": 50, "AutoLeading": False, "Leading": 30.0, "FillColor": red}
    plain = engine("Moon", [(5, look)], {}, point)
    nothing = {"Font": 0}
    boxed = engine("Moon", [(5, look)], {}, box)
    lined = engine("Moon", [(5, wide_look)], {}, point)
    layers = [
        text_layer("at a point", plain),
        text_layer(
            "in the middle", engine("Moon\rand sea", [(13, wide_look)], {"Justification": 2}, point)
        ),
        text_layer(
            "in a box",
            engine("A \\ (b)\x03c", [(10, look | {"Font": 1})], {"Justification": 3}, box),
        ),
        text_layer(
            "twice as large",
            engine("Moon\rsea", [(9, wide_look)], {}, box),
            (2.0, 0.0, 0.0, 2.0, -5.0, 40.0),
        ),
        text_layer("in capitals", engine("Stra\u00dfe", [(7, look | {"FontCaps": 2})], {}, point)),
        text_layer(
            "a sign of two numbers", engine("\U0001d11e a", [(4, look), (1, wide_look)], {}, point)
        ),
        text_layer("usual settings", engine("Moon", [(5, nothing)], {}, point)),
        text_layer("two sizes", engine("Moon", [(2, look), (3, nothing)], {}, point)),
        text_layer(
            "of many looks",
            engine(
                "One red\rBig straws",
                [
                    (4, look),
                    (3, look | {"FillColor": red}),
                    (1, nothing),
                    (3, look | {"FontSize": 40.0, "Font": 1}),
                    (1, look),
                    (7, look | {"FontCaps": 2, "FillColor": red}),
                ],
                {},
                point,
            ),
        ),
        text_layer("blanks of another size", engine("Moon ", [(4, look), (2, nothing)], {}, point)),
        text_layer(
            "letters less apart",
            engine("Moon", [(2, look), (3, look | {"Tracking": 90})], {}, point),
        ),
        text_layer(
            "one of small capitals",
            engine("Moon", [(2, look), (3, look | {"FontCaps": 1})], {}, point),
        ),
        text_layer("small capitals", engine("Moon", [(5, look | {"FontCaps": 1})], {}, point)),
        text_layer("underlined", engine("Moon", [(5, look | {"Underline": True})], {}, point)),
        text_layer(
            "a line through some",
            engine("Moon", [(2, look), (3, look | {"Strikethrough": True})], {}, point),
        ),
        text_layer("an indent", engine("Moon", [(5, look)], {"FirstLineIndent": 5.0}, point)),
        text_layer("justified to the end", engine("Moon", [(5, look)], {"Justification": 6}, box)),
        text_layer("along a path", engine("Moon", [(5, look)], {}, {"ShapeType": 2})),
        text_layer("no such font", engine("Moon", [(5, look | {"Font": 7})], {}, point)),
        text_layer(
            "ink",
            engine(
                "Moon", [(5, look | {"FillColor": {"Type": 2, "Values": [1.0] * 5}})], {}, point
            ),
        ),
        text_layer("nothing", engine("", [(1, look)], {}, point)),
        text_layer("turned", plain, (0.0, 1.0, -1.0, 0.0, 20.0, 40.0)),
        text_layer("stretched", plain, (1.0, 0.0, 0.0, 1.5, 20.0, 40.0)),
        text_layer("far away", plain, (1.0, 0.0, 0.0, 1.0, float("nan"), 40.0)),
        text_layer("downwards", plain, way="Vrtc"),
        text_layer("bent", plain, bend="warpArc"),
        text_layer("cut off", plain[:-100]),
        text_layer("too deep", b"[" * 5000),
        text_layer("not a number", plain.replace(b"/FontSize 20.0", b"/FontSize 2x.0")),
        text_layer("size of nothing", engine("Moon", [(5, look | {"FontSize": 0.0})], {}, point)),
        text_layer("a box without end", boxed.replace(b"100.5", b"1e300")),
        text_layer("a box of no number", boxed.replace(b"100.5", b"nan")),
        text_layer("a box too far away", boxed.replace(b"[ 0.0 0.0", b"[ -1e999 0.0")),
        text_layer("a colour of no number", plain.replace(b"[ 1.0 0.0", b"[ 1.0 nan")),
        text_layer("lines far apart", lined.replace(b"/Leading 30.0", b"/Leading 1e300")),
        text_layer("letters far apart", lined.replace(b"/Tracking 50", b"/Tracking 1e300")),
        text_layer("raised", engine("Moon", [(5, look | {"BaselineShift": 4.0})], {}, point)),
        text_layer(
            "raised in part",
            engine("Moon", [(2, look), (3, look | {"BaselineShift": 4.0})], {}, point),
        ),
        text_layer(
            "raised without end",
            engine("Moon", [(5, look | {"BaselineShift": 4.0})], {}, point).replace(
                b"/BaselineShift 4.0", b"/BaselineShift 1e300"
            ),
        ),
        text_layer(
            "blank lines",
            engine(
                "\rMoon\r",
                [(7, look)],
                [{"Justification": 1}, {"Justification": 2}, {"Justification": 6}],
                box,
            ),
        ),
        text_layer(
            "large blanks at the end",
            engine(
                "Moon  \rsea",
                [(4, wide_look), (2, wide_look | {"FontSize": 40.0}), (5, wide_look)],
                {},
                box,
            ),
        ),
        text_layer(
            "lines on two sides",
            engine("Moon\rsea", [(9, look)], [{"Justification": 1}, {}], box),
        ),
        text_layer("size without end", plain.replace(b"/FontSize 20.0", b"/FontSize 1e999")),
    ]
    record_drawn.FOLDER = Path(__file__).parent
    record_drawn.write("texts", layers, 60)


if __name__ == "__main__":
    main()
