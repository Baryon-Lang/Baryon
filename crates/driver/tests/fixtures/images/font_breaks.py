"""Writes the table of `crates/driver/library/images_fonts_breakclasses.byn`, which says how each
character behaves where a line may break, and `font_breaks.txt`, the examples its test checks.

Both come from files of the Unicode Character Database 18.0.0 that the Unicode Consortium's ICU
carries, under `icu4c/source` in https://github.com/unicode-org/icu:

    python3 font_breaks.py data/unidata/ppucd.txt test/testdata/LineBreakTest.txt
"""

import re
import sys
from pathlib import Path

HERE = Path(__file__).parent
TABLE = HERE.parents[2] / "library" / "images_fonts_breakclasses.byn"

# What laying out text calls a script it cannot draw, as `_needs_shaping` has it.
LEFT_OUT = [
    (0x590, 0x109F), (0x1100, 0x11FF), (0x1700, 0x18AF), (0x1900, 0x1CFF), (0x202A, 0x202E),
    (0x2066, 0x2069), (0xA800, 0xA82F), (0xA840, 0xA97F), (0xA980, 0xAADF), (0xAAE0, 0xAAFF),
    (0xABC0, 0xABFF), (0xD7B0, 0xD7FF), (0xFB1D, 0xFDFF), (0xFE70, 0xFEFE), (0x10800, 0x11FFF),
    (0x16100, 0x1613F), (0x1E800, 0x1EFFF),
]

# The first rule of the algorithm, and classes that the rest treat alike in the scripts drawn.
SAME = {"AI": "AL", "SG": "AL", "XX": "AL", "CJ": "NS", "H2": "ID", "H3": "ID",
        "CR": "BK", "LF": "BK", "NL": "BK"}

# How many of the examples with more than three characters the test keeps.
KEPT = 200


def drawn(code: int) -> bool:
    """Whether text with the character `code` can be drawn."""
    return not any(first <= code <= last for first, last in LEFT_OUT)


def properties(path: str) -> list[dict[str, str]]:
    """The properties of every character, as the lines of ICU's `ppucd.txt` build them up."""
    found: list[dict[str, str]] = [{}] * 0x110000
    default: dict[str, str] = {}
    block: tuple[int, int, dict[str, str]] = (1, 0, {})
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        kind, *fields = line.split(";")
        if kind not in ("defaults", "block", "unassigned", "cp"):
            continue
        first, _, last = fields[0].partition("..")
        start, end = int(first, 16), int(last or first, 16)
        given = {}
        for field in fields[1:]:
            name, _, value = field.partition("=")
            given[name.removeprefix("-")] = value or ("no" if name.startswith("-") else "yes")
        if kind == "defaults":
            default = given
            found = [default] * 0x110000
            continue
        inside = kind == "cp" and block[0] <= start <= block[1]
        own = (block[2] if inside else default) | given
        if kind == "block":
            block = (start, end, own)
        found[start:end + 1] = [own] * (end + 1 - start)
    return found


def class_of(own: dict[str, str]) -> str:
    """The text that stands for the class with these properties in the table."""
    name = SAME.get(own["lb"], own["lb"])
    if name == "QU" and own["gc"] in ("Pi", "Pf"):
        name += "_" + own["gc"].upper()
    text = name
    if own["ea"] in ("F", "W", "H"):
        text += " + EAST"
    if own.get("ExtPict") == "yes" and own["gc"] == "Cn":
        text += " + UNASSIGNED_PICTURE"
    return text


def write_table(characters: list[dict[str, str]]) -> None:
    """Puts the ranges into the library's file, in place of those there."""
    text = TABLE.read_text(encoding="utf-8")
    constants = re.findall(r"^(\w+): Final = (\d+)", text, re.M)
    numbers = {name: int(number) for name, number in constants}
    entries, before = [], ""
    for code, own in enumerate(characters):
        name = class_of(own) if drawn(code) else before
        if name != before:
            entries.append(code * 128 + sum(numbers[part] for part in name.split(" + ")))
            before = name
    lines, line = [], ""
    for entry in entries:
        if len(line) + len(f" {entry},") > 92:
            lines.append(line)
            line = ""
        line += f" {entry}," if line else f"{entry},"
    lines.append(line)
    table = "".join(f"        {line}\n" for line in lines)
    head, _, rest = text.partition("    return [\n")
    _, _, tail = rest.partition("    ]\n")
    TABLE.write_text(f"{head}    return [\n{table}    ]\n{tail}", encoding="utf-8")
    print(len(entries), "ranges")


def write_examples(path: str) -> None:
    """Keeps the longest examples that can be drawn, one a line, with `|` where a line may break."""
    kept = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        parts = line.partition("#")[0].split()[1:-1]
        codes = [int(part, 16) for part in parts[::2]]
        parts[::2] = map(str, codes)
        if len(codes) < 4 or 10 in codes or 13 in codes or not all(map(drawn, codes)):
            continue
        kept.append(" ".join("|" if part == "÷" else part for part in parts if part != "×"))
    kept.sort(key=lambda example: -len(example.split()))
    (HERE / "font_breaks.txt").write_text("\n".join(kept[:KEPT]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    write_table(properties(sys.argv[1]))
    write_examples(sys.argv[2])
