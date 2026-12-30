"""Writes the reference page that names every unit of `astrobaryon.units` (roadmap 4.2.19.19).

Usage, with AstroPy 8.0.3 installed, from this directory, after `record.py`:

    python3 page.py

It writes `docs/reference/astrobaryon-units-names.md`: a row for each unit that is no prefixed
form of another, with its names and what it is in AstroPy's irreducible units, and beside each
name the prefixes it takes. It stops if a name of the module is neither in a row nor a prefix
and a name that takes it, so the page names every unit or is not written.
"""

import math
import pathlib
import re

import astropy.units as u
from astropy.units.core import PrefixUnit, binary_prefixes, si_prefixes
from astropy.units.function.core import FunctionUnitBase

HERE = pathlib.Path(__file__).resolve().parent
LIBRARY = HERE.parents[2] / "library" / "astrobaryon.units.byn"
PAGE = HERE.parents[4] / "docs" / "reference" / "astrobaryon-units-names.md"

KINDS = {
    "symbols": [symbol for symbols, _, _ in si_prefixes for symbol in symbols if symbol != "µ"],
    "words": [word for _, words, _ in si_prefixes for word in words],
    "binary symbols": [symbol for symbols, _, _ in binary_prefixes for symbol in symbols],
    "binary words": [word for _, words, _ in binary_prefixes for word in words],
}
"""The prefixes by kind. AstroPy also spells micro with U+00B5, which Baryon and Python both read
as the Greek letter."""


def taken(name, names):
    """The prefixes that make another name of the module from `name`, by the unit they give."""
    unit = getattr(u, name)
    found = []
    for prefixes in (si_prefixes, binary_prefixes):
        for symbols, words, factor in prefixes:
            for prefix in symbols + words:
                whole = getattr(u, prefix + name, None) if prefix + name in names else None
                if not isinstance(whole, PrefixUnit) or whole.physical_type != unit.physical_type:
                    continue
                if abs(whole.to(unit) / float(factor) - 1) < 1e-12:
                    found.append(prefix)
    return found


def described(found):
    """The prefixes `found` in words: the kinds taken whole, `symbols but da`, or the few."""
    parts = []
    for kind, prefixes in KINDS.items():
        held = [prefix for prefix in prefixes if prefix in found]
        lacking = [prefix for prefix in prefixes if prefix not in found]
        if held and len(lacking) > 3:
            parts.append(", ".join(f"`{prefix}`" for prefix in held))
        elif held and lacking:
            parts.append(f"{kind} but " + ", ".join(f"`{prefix}`" for prefix in lacking))
        elif held:
            parts.append(kind)
    return "; ".join(parts)


def value(unit):
    """What `unit` is in the irreducible units, as AstroPy prints it."""
    whole = unit.decompose()
    text = str(whole).strip()
    return "irreducible" if whole == unit and text == unit.to_string() else f"`{text or 1}`"


PLAIN = {"energy density": "pressure", "data quantity": "data"}
"""A plainer heading than AstroPy's first name for a kind."""


def rows_of(names):
    """The rows of the tables by the kind of thing a unit measures, and how many units there are.
    A kind with one unit goes to the last table."""
    groups = {}
    for name in names:
        unit = getattr(u, name)
        if not isinstance(unit, PrefixUnit):
            groups.setdefault(id(unit), []).append(name)
    covered = set()
    kinds = {}
    for group in groups.values():
        cells = []
        for name in group:
            found = taken(name, set(names))
            covered.update([name], (prefix + name for prefix in found))
            text = described(found)
            cells.append(f"`{name}`" + (f" ({text})" if text else ""))
        unit = getattr(u, group[0])
        kind = str(unit.physical_type).split("/")[0]
        kind = PLAIN.get(kind, kind).capitalize()
        kinds.setdefault(kind, []).append(f"| {', '.join(cells)} | {value(unit)} |")
    missing = sorted(set(names) - covered)
    assert not missing, missing
    rest = kinds.pop("Unknown") + [row for rows in kinds.values() if len(rows) == 1 for row in rows]
    tables = {kind: kinds[kind] for kind in sorted(kinds) if len(kinds[kind]) > 1}
    tables["Counts, detectors and the rest"] = rest
    return tables, len(groups)


def prefix_rows():
    """A row for each prefix: its symbols, its words and its factor."""
    rows = []
    for prefixes in (si_prefixes, binary_prefixes):
        for symbols, words, factor in prefixes:
            shown = [f"`{symbol}`" for symbol in symbols if symbol != "\u00b5"]
            spelled = ", ".join(f"`{word}`" for word in words)
            size = f"{float(factor):g}"
            if prefixes is binary_prefixes:
                size = f"2^{round(math.log2(factor))}"
            rows.append(f"| {', '.join(shown)} | {spelled} | {size} |")
    return "\n".join(rows)


def main():
    """Writes the page."""
    names = re.findall(r"^([^\W\d]\w*): Final = ", LIBRARY.read_text(), re.M)
    logarithms = [name for name in names if isinstance(getattr(u, name), FunctionUnitBase)]
    classes = [name for name in names if isinstance(getattr(u, name), type)]
    names = [name for name in names if name not in logarithms + classes]
    tables, units = rows_of(names)
    text = HEAD.format(names=len(names) + len(logarithms) + len(classes), units=units, prefixes=prefix_rows())
    for title, rows in tables.items():
        text += f"\n## {title}\n\n| Names | In irreducible units |\n| --- | --- |\n"
        text += "\n".join(rows) + "\n"
    text += "\n## Magnitudes with their reference\n\n"
    text += "| Name | Unit | Its reference |\n| --- | --- | --- |\n"
    for name in logarithms:
        unit = getattr(u, name)
        text += f"| `{name}` | `{unit}` | {value(unit.physical_unit)} |\n"
    for name in classes:
        plain = getattr(u, name)().function_unit
        text += f"| `{name}` | `{plain}`, as `u.{name}(u.Jy)` | none until it is given one |\n"
    PAGE.write_text(text)


HEAD = """# The names of AstroPy's units

Every name of [`astrobaryon.units`](astrobaryon-units.md), {names} in all, is on this page: as
itself, or as a prefix written before a name that takes one. `u.pc` is in a row below, and so is
`u.Mpc`, since `pc` takes symbols and `M` is one.

Beside a name in parentheses are the prefixes it takes:

- **symbols**: `k`, `M`, `m` and the other symbols of the first table, as in `u.kpc`.
- **words**: `kilo`, `mega`, `milli` and the other words, as in `u.kiloparsec`.
- **binary symbols** and **binary words**: `Ki` or `kibi` and the rest of the second table, as in
  `u.KiB`.
- A name with none takes none: there is no `u.ksolMass`. "Symbols but `c`" means that the one name
  is something else or missing, as `cm`, a unit with a row of its own.

A quantity prints with the first name of its row, with the prefix's symbol where it has one. The
right column is what the unit is in AstroPy's irreducible units, shown to six digits; conversions
use every digit.

This page is written by
[`page.py`](../../crates/driver/tests/fixtures/astrobaryon_units/page.py) from the module and
AstroPy 8.0.3, for the {units} units that are not another one with a prefix, and the magnitudes
that have a name with their reference.

## Prefixes

| Symbols | Words | Factor |
| --- | --- | --- |
{prefixes}
"""

if __name__ == "__main__":
    main()
