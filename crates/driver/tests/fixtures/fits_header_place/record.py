"""Records what AstroPy 8.0.3 makes of random edits of a header (roadmap 4.2.19.10): `ops.txt`,
an edit a line, and `edits.txt`, the result or error of each, the header's keywords after it, and
the whole header after every tenth. `edits.byn` makes the same edits. Run: `python record.py`.

An edit's fields are parted by `|`: its name, then `set` and `oset` (of the second header) take a
keyword, a kind of value (`n` for none), the value, and the comment, `before` and `after`, `~` for
None. A second header is copied before `extend` takes it: AstroPy shares its cards otherwise.
Lower-case commentary keywords are left out: AstroPy treats them as ordinary ones in part of `set`.
"""

import random
import warnings
from pathlib import Path

from astropy.io import fits

HERE = Path(__file__).resolve().parent
KEYS = [
    "A", "B", "CRVAL1", "CRVAL2", "CRPIX1", "OBJECT", "NAXIS", "NAXIS1", "SIMPLE", "XTENSION",
    "BITPIX", "COMMENT", "HISTORY", "", "ESO DET DIT", "ESO INS", "D-E", "EXTEND", "TFORM1",
    "TFIELDS",
]
COMMENTARY = ("COMMENT", "HISTORY", "")
PATTERNS = [
    "CR*", "*1", "C?VAL?", "NAX...", "*", "ES*D*", "E...", "?", "...", "Z*", "crv*", "N?XIS*",
]
NAMES = (
    ["set"] * 5 + ["oset"] * 4 + ["pop", "popd", "del", "deli", "wild", "wdel", "ext", "ext"]
    + ["hist", "clear", "blank"]
)


class Edits:
    """Two headers and the random edits made of them."""

    def __init__(self, seed: int) -> None:
        """No edits yet."""
        self.random = random.Random(seed)
        self.header = fits.Header()
        self.other = fits.Header()

    def keyword(self) -> str:
        """A keyword, now and then in lower case."""
        key = self.random.choice(KEYS)
        lower = self.random.random() < 0.15 and key not in COMMENTARY
        return key.lower() if lower else key

    def value(self, key: str) -> tuple[str, object, str]:
        """A value for `key`: its kind, itself and its text."""
        if key.upper() in ("NAXIS", "TFIELDS"):
            number = self.random.choice([0, 1, 2])
            return "i", number, str(number)
        if key in COMMENTARY:
            text = self.random.choice(["note one", "long text " * 12, "note two", "a"])
            return "s", text, text
        kind = self.random.choice("sifbn")
        if kind == "s":
            text = self.random.choice(["x", "M31 it's", "", "word " * 20, "abc  "])
            return kind, text, text
        if kind == "i":
            number = self.random.randrange(-99, 999)
            return kind, number, str(number)
        if kind == "f":
            number = self.random.choice([1.5, -2e30, 0.1, 3.0])
            return kind, number, str(number)
        if kind == "b":
            truth = self.random.random() < 0.5
            return kind, truth, "T" if truth else "F"
        return kind, None, ""

    def set(self, name: str) -> tuple[str, object]:
        """A `header.set` of one of the headers."""
        key = self.keyword()
        kind, value, text = self.value(key)
        chances = [(0.4, lambda: self.random.choice(["units", "", "note"]))]
        chances += [(0.25, self.keyword)] * 2
        rest = [make() if self.random.random() < chance else None for chance, make in chances]
        line = "|".join([name, key, kind, text] + ["~" if x is None else x for x in rest])
        target = self.header if name == "set" else self.other
        return line, lambda: target.set(key, value, *rest) or ""

    def pop(self, name: str) -> tuple[str, object]:
        """A `header.pop` of a string, or of an `int` with a default; `wrong` for another type."""
        key = self.random.choice([key for key in KEYS if key not in COMMENTARY])
        kind = str if name == "pop" else int

        def take() -> str:
            if key in self.header and type(self.header[key]) is not kind:
                return "wrong"
            return str(self.header.pop(key) if name == "pop" else self.header.pop(key, 7))

        return f"{name}|{key}", take

    def edit(self) -> tuple[str, object]:
        """The next edit: its line and what makes it."""
        name = self.random.choice(NAMES)
        header = self.header
        if name in ("set", "oset"):
            return self.set(name)
        if name in ("pop", "popd"):
            return self.pop(name)
        if name == "del":
            key = self.keyword()
            return f"del|{key}", lambda: header.__delitem__(key) or ""
        if name == "deli":
            index = self.random.randrange(-6, 25)
            return f"deli|{index}", lambda: header.__delitem__(index) or ""
        if name == "wdel":
            key = self.random.choice([key for key in PATTERNS if key != "*"])
            return f"del|{key}", lambda: header.__delitem__(key) or ""
        if name == "wild":
            key = self.random.choice(PATTERNS)
            return f"wild|{key}", lambda: ",".join(header[key].keys())
        if name == "ext":
            chances = (0.6, 0.4, 0.4, 0.3, 0.7, 0.2, 0.2)
            flags = [self.random.random() < chance for chance in chances]
            text = "".join("T" if flag else "F" for flag in flags)
            return f"ext|{text}", lambda: header.extend(self.other.copy(), *flags) or ""
        if name == "hist":
            return name, lambda: ",".join(header["HISTORY"]) if "HISTORY" in header else ""
        if name == "clear":
            return name, lambda: self.other.clear() or ""
        return name, lambda: header.add_blank() or ""


def main() -> None:
    """Records 600 edits, on fresh headers every 60."""
    warnings.simplefilter("ignore")
    edits = Edits(11)
    lines, results = [], []
    for count in range(600):
        if count % 60 == 0:
            edits.header, edits.other = fits.Header(), fits.Header()
            lines.append("new")
        line, make = edits.edit()
        lines.append(line)
        try:
            result = make()
        except (KeyError, IndexError, ValueError) as error:
            result = f"{type(error).__name__} {error.args[0]}"
        results.append(f"{line} -> {result}")
        results.append(",".join(edits.header))
        if count % 10 == 9:
            text = edits.header.tostring(sep="\n", endcard=False, padding=False)
            results += [card.rstrip() for card in text.split("\n")]
    (HERE / "ops.txt").write_text("\n".join(lines) + "\n")
    (HERE / "edits.txt").write_text("\n".join(results) + "\n")


main()
