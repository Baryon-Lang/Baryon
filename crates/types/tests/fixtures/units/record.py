"""Record AstroPy's unit decompositions as the reference values for `types::unit`.

Run with AstroPy 8.0.3 and NumPy installed; it writes `astropy_units.txt` beside itself.
The seed is fixed, so a rerun with the same AstroPy writes the same file.
"""

import random
from fractions import Fraction
from pathlib import Path

import astropy
import astropy.units as u
from astropy.units import CompositeUnit

IRREDUCIBLE = set(
    "A DN K Sun adu beam bin bit cd chan ct deg_C dex electron kg m mgy mol ph pix rad s vox"
    .split()
)
POWERS = [2, 3, -1, -2, Fraction(1, 2), Fraction(-3, 2), Fraction(1, 3)]


def dimension(decomposed):
    """Base units and powers as `m:2 s:-1`, sorted by symbol; `-` for a plain number."""
    parts = []
    for base, power in sorted(zip(decomposed.bases, decomposed.powers), key=lambda p: p[0].name):
        power = Fraction(power).limit_denominator(1000)
        parts.append(f"{base.name}:{power}")
    return " ".join(parts) or "-"


def shown(decomposed):
    """AstroPy's text for the dimension alone, scale one: `m2 kg / s2`; `-` for a number."""
    text = str(CompositeUnit(1, decomposed.bases, decomposed.powers))
    return text if decomposed.bases else "-"


def usable(unit):
    """A unit that reduces to irreducible units with a real, positive scale."""
    try:
        decomposed = unit.decompose()
    except Exception:
        return None
    if not isinstance(decomposed.scale, float | int) or decomposed.scale <= 0:
        return None
    if any(base.name not in IRREDUCIBLE for base in decomposed.bases):
        return None
    return decomposed


def main():
    random.seed(78)
    units = {}
    for unit in u.get_current_unit_registry().all_units:
        decomposed = usable(unit)
        if decomposed is not None and " " not in unit.name and "/" not in unit.name:
            units[unit.name] = (unit, decomposed)
    names = sorted(units)
    lines = [f"# AstroPy {astropy.__version__}: scale and dimension of every named unit,"]
    lines.append("# then products, quotients, powers and conversion factors.")
    for name in names:
        decomposed = units[name][1]
        lines.append(f"unit {name} {float(decomposed.scale)!r} {dimension(decomposed)}")
    for operation in ("mul", "div"):
        for _ in range(400):
            left, right = random.sample(names, 2)
            result = usable(
                units[left][0] * units[right][0]
                if operation == "mul"
                else units[left][0] / units[right][0]
            )
            if result is None:
                continue
            lines.append(
                f"{operation} {left} {right} {float(result.scale)!r} {dimension(result)}"
                f" | {shown(result)}"
            )
    for _ in range(400):
        name = random.choice(names)
        power = Fraction(random.choice(POWERS))
        result = usable(units[name][0] ** power)
        if result is None:
            continue
        lines.append(
            f"pow {name} {power} {float(result.scale)!r} {dimension(result)} | {shown(result)}"
        )
    by_kind = {}
    for name in names:
        by_kind.setdefault(dimension(units[name][1]), []).append(name)
    kinds = [group for group in by_kind.values() if len(group) > 1]
    for _ in range(600):
        left, right = random.sample(random.choice(kinds), 2)
        factor = units[left][0].to(units[right][0])
        lines.append(f"to {left} {right} {float(factor)!r}")
    Path(__file__).with_name("astropy_units.txt").write_text("\n".join(lines) + "\n")


main()
