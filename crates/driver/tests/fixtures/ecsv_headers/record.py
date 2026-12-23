"""Records how AstroPy 8.0.3 and PyYAML 6.0.5 write, read and refuse ECSV tables' headers.

Run it in this folder: `python3 -W ignore record.py`. It writes `cases.txt`, the documents;
`expected.txt`, what `headers.byn` must print for them; and `kinds.txt`, scalars without quotes each
with the type YAML gives it.

A document in `cases.txt` starts after a line `=====w`, when AstroPy wrote it and `yaml_writer` must
write it again byte for byte, or `=====r`, when it is only read: a real table's header with anchors,
or a header damaged on purpose. `expected.txt` has a line for each: the tree PyYAML reads, or
`ERROR` where it refuses the document; then, for a `w`, the document's lines after a `|`. Its last
lines are the header the program builds itself.
"""

import io
import random
from collections import OrderedDict

import numpy as np
import yaml
from astropy import units as u
from astropy.coordinates import EarthLocation, SkyCoord
from astropy.table import Column, QTable
from astropy.table.meta import get_yaml_from_header
from astropy.time import Time

RANDOM = random.Random(20261223)

# Texts that need quotes, escapes or neither.
TEXTS = [
    "ra", "deg", "km / s", "1", "yes", "null", "a: b", "x, y", "[a]", "{b}", "#c", "it's",
    '"q"', "", "  lead", "trail ", "two\nlines", "a\n\nb\n", "é", "5 µm", "%", "@x", "-", "- a",
    "?", "? q", "a?", ":", "a:", "::", "~", "1.5", "2020-01-01", "=", "<<", "---", "--- a", "...",
    "\t", "tab\there", "back\\slash", "!x", "&a", "*b", "|", ">", "`t", "0x1F", "1:20", "a #b",
    "a#b", "\x85", "\u2028", "😀", "a \nb", "a\n b", "end\n", "\x7f", "\ufeff",
]

# What damage puts into a document.
SCRAPS = list(" \n:,[]{}#&*!'\"%@`-?ab1\\\t") + [
    "\n  ", "\n    ", "- ", "? ", ": ", "  ", '"a: b"', "''", "&x ", "*x", "!!omap ", " # c",
    "\n\n", "\n---\n", "{", "}",
]


def letters(size):
    """A word of `size` letters."""
    return "".join(RANDOM.choice("abcdefgh") for _ in range(size))


def text():
    """A text: one of `TEXTS`, a few words, or enough to break a line."""
    chance = RANDOM.random()
    if chance < 0.45:
        return RANDOM.choice(TEXTS)
    if chance < 0.5:
        return letters(RANDOM.randint(100, 150))
    count = RANDOM.randint(20, 50) if chance < 0.62 else RANDOM.randint(1, 5)
    words = [
        RANDOM.choice(TEXTS) if RANDOM.random() < 0.25 else letters(RANDOM.randint(1, 11))
        for _ in range(count)
    ]
    return " ".join(words)


def value(depth):
    """A value of a table's notes, `depth` collections deep."""
    chance = RANDOM.random()
    if depth > 3 or chance < 0.55:
        if RANDOM.random() < 0.6:
            return text()
        number = RANDOM.random() * 10.0 ** RANDOM.randint(-20, 20)
        whole = RANDOM.randint(-999, 10**9)
        return RANDOM.choice([None, True, False, whole, number, float("nan"), float("-inf"), 1e22])
    count = RANDOM.choice([0, 1, 1, 2, 3, 12]) if depth < 3 else RANDOM.randint(0, 3)
    if chance < 0.7:
        return [value(depth + 1) for _ in range(count)]
    kind = OrderedDict if RANDOM.random() < 0.4 else dict
    return kind((text(), value(depth + 1)) for _ in range(count))


def header():
    """The lines AstroPy writes for a random table's header."""
    columns = []
    for _ in range(RANDOM.randint(0, 3)):
        kind = RANDOM.choice(["f8", "i4", "U3", "?"])
        column = Column(np.zeros(1, dtype=kind), name=text() or "n")
        if RANDOM.random() < 0.5:
            column.unit = "km / s"
        if RANDOM.random() < 0.5:
            column.description = text()
        if kind == "f8" and RANDOM.random() < 0.6:
            column.format = RANDOM.choice(["%5.2f", "{:.3f}", ".2f"])
        columns.append(column)
    given = {"cols": columns}
    if RANDOM.random() < 0.8:
        given["meta"] = OrderedDict((text(), value(0)) for _ in range(RANDOM.randint(1, 4)))
    return "\n".join(get_yaml_from_header(given))


def real_tables():
    """The headers of tables with units, times, positions, a place and missing values."""
    table = QTable({"name": ["a", "b"], "d": [1.5, 2.5] * u.pc})
    table["t"] = Time(["2025-01-01", "2025-01-02"], location=EarthLocation(1, 2, 3, unit="m"))
    table["c"] = SkyCoord([1, 2] * u.deg, [3, 4] * u.deg, distance=[1, 2] * u.kpc)
    table["m"] = np.ma.array([1, 2], mask=[0, 1])
    table["v"] = np.zeros((2, 3))
    table["d"].info.description = "Distance"
    table.meta["origin"] = "a survey"
    for chosen in [["name", "d"], ["t"], ["c"], ["name", "d", "t", "c", "m", "v"]]:
        page = io.StringIO()
        table[chosen].write(page, format="ascii.ecsv")
        lines = [line[2:] for line in page.getvalue().split("\n") if line.startswith("# ")]
        yield "\n".join(lines[1:])


def small():
    """The header `headers.byn` builds from nodes, and the tag of its notes."""
    column = Column(np.zeros(1), name="ra", unit="deg")
    notes = OrderedDict([("epoch", 2016.0), ("release", "3")])
    lines = get_yaml_from_header({"cols": [column], "meta": notes})
    return "".join(f"{line}\n" for line in lines) + "!!omap -1\n"


def damaged(document):
    """`document` with up to four characters or pieces put in, taken out or replaced."""
    for _ in range(RANDOM.randint(1, 4)):
        at = RANDOM.randrange(len(document) + 1)
        chance = RANDOM.random()
        scrap = RANDOM.choice(SCRAPS) if chance < 0.6 else ""
        gone = RANDOM.randint(1, 3) if chance > 0.4 else 0
        document = document[:at] + scrap + document[at + gone:]
    return document


def tree(document):
    """The tree PyYAML reads, as `headers.byn` prints one.

    Raises `yaml.YAMLError` where PyYAML's `compose` refuses the document, and for what the reader
    documents that it does not read: block scalars, and a collection or an alias as a key.
    """
    events = iter(list(yaml.parse(document + "\n", Loader=yaml.SafeLoader)))
    named = {}

    def node(event):
        """The node that starts with `event`."""
        if isinstance(event, yaml.AliasEvent):
            if event.anchor not in named:
                raise yaml.YAMLError("an alias without its anchor")
            return named[event.anchor]
        if event.anchor in named:
            raise yaml.YAMLError("an anchor twice")
        shown = (event.tag or "").replace("tag:yaml.org,2002:", "!!")
        if isinstance(event, yaml.ScalarEvent):
            if event.style in ("|", ">"):
                raise yaml.YAMLError("a block scalar")
            shown += "p" if event.style is None and not shown else "q"
            shown += event.value.replace("\n", "<br>")
        else:
            pairs = isinstance(event, yaml.MappingStartEvent)
            shown += "2(" if pairs else "1("
            key = pairs
            while not isinstance(inner := next(events), yaml.CollectionEndEvent):
                if key and not isinstance(inner, yaml.ScalarEvent):
                    raise yaml.YAMLError("a key that is no scalar")
                shown += node(inner) + ","
                key = pairs and not key
            shown += ")"
        if event.anchor:
            named[event.anchor] = shown
        return shown

    next(events)
    if isinstance(next(events), yaml.StreamEndEvent):
        return "p"
    root = node(next(events))
    next(events)
    if not isinstance(next(events), yaml.StreamEndEvent):
        raise yaml.YAMLError("a second document")
    return root


def kinds():
    """The texts of `kinds.txt`: number and word shapes, whole and damaged."""
    words = [
        "yes", "No", "ON", "oFF", ".nan", "+.nan", "-.inf", "+.Inf", ".iNF", "~", "Null", "nUll",
        "<<", "=", "0", "-0", "08", "07", "0b1", "0b12", "0xfF_", "-0x1", "1_000", "_1", "1.",
        "1.e5", "1.0e+5", "1.0E-07", ".5", "-.5", "+.5", "._5", ".", "-", "1:20", "1:60",
        "1:59:00", "0:30", "1:20.5", "0:30.", "2001-12-14", "2001-1-4", "2001-1-4 1:02:03",
        "2001-12-14t21:59:43.10-05:00", "2001-12-14 21:59:43.10 -5", "2001-12-14 21:59:43Z",
        "2001-12-14 2:59", "1e5", "12e03", "-1.5e+300", "é",
    ]
    for word in list(words):
        for _ in range(8):
            at = RANDOM.randrange(len(word) + 1)
            words.append(word[:at] + RANDOM.choice("0123456789.-+:eExb_ TZ") + word[at + 1:])
    resolve = yaml.SafeLoader("").resolve
    for word in words:
        yield word + "\t" + resolve(yaml.ScalarNode, word, (True, False)).split(":")[-1]


def main():
    """Writes the three files."""
    written = [document for document in (header() for _ in range(400)) if len(document) < 2500]
    documents = [("w", document) for document in written[:120]]
    documents += [("r", document) for document in real_tables()]
    short = [document for document in written if len(document) < 500]
    documents += [("r", damaged(RANDOM.choice(short))) for _ in range(300)]
    cases = ""
    expected = ""
    for mode, document in documents:
        cases += f"====={mode}\n{document}\n"
        try:
            expected += tree(document) + "\n"
        except yaml.YAMLError:
            expected += "ERROR\n"
        if mode == "w":
            expected += "".join(f"|{line}\n" for line in document.split("\n"))
    expected += small()
    for name, content in [
        ("cases.txt", cases), ("expected.txt", expected), ("kinds.txt", "\n".join(kinds()) + "\n"),
    ]:
        with open(name, "w", encoding="utf-8", newline="\n") as file:
            file.write(content)


if __name__ == "__main__":
    main()
