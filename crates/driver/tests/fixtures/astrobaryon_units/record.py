"""Write AstroBaryon's table of units and the program that checks it against AstroPy
(roadmap 4.2.3.1).

Usage, with AstroPy 8.0.3 installed, from this directory:

    python3 record.py

It writes six files:

- `crates/driver/library/astrobaryon.units.byn`, the module `astrobaryon.units`: every unit
  that `astropy.units` names, as a `def_unit` line whose scale is AstroPy's own decomposition
  into its irreducible units, then every other name AstroPy gives a unit as an alias of it;
- `table.byn`, a program that prints `1.5` of every unit and the same quantity in AstroPy's
  irreducible units;
- `table.expected`, what the same lines print in AstroPy;
- `crates/driver/library/astrobaryon_units_names.byn`, every name AstroPy's unit registry reads
  in a unit's text, grouped under the name AstroPy writes the unit by, for units held as text
  (roadmap 4.2.15.1, card 204), and what each unit is in AstroPy's irreducible units (roadmap
  1.9.2054);
- `crates/driver/library/astrobaryon.units.imperial.byn`, `astropy.units.imperial`'s units
  (roadmap 3.35.3), with the program that checks it and what that prints in AstroPy,
  `imperial.byn` and `imperial.expected`.

Units Baryon's compile-time units cannot hold yet are left out and listed in the module's
docstring. The dimensionless ones are held (roadmap 4.2.3.3): `dimensionless_unscaled` as a
unit divided by itself, which cancels to the plain number, and `percent` as a number times it.
The logarithmic units are held as AstroPy's plain units (roadmap 4.2.3.2, card 179): `dex`,
`dB = 0.1 dex`, and `mag = -0.4 dex` with its prefixed forms; AstroPy's magnitudes of a
physical unit, `ABmag` and `STmag`, follow the table as `mag(AB)` and `mag(ST)` (decision 0119).
"""

import keyword
import pathlib
import random
import textwrap
from fractions import Fraction

import astropy
import astropy.units as u
from astropy.units import imperial
from astropy.units.core import CompositeUnit, IrreducibleUnit, PrefixUnit, UnitBase
from astropy.units.core import binary_prefixes, si_prefixes
from astropy.units.format.fits import FITS
from astropy.units.function.core import FunctionUnitBase

HERE = pathlib.Path(__file__).resolve().parent
LIBRARY = HERE.parents[2] / "library" / "astrobaryon.units.byn"
IMPERIAL = HERE.parents[2] / "library" / "astrobaryon.units.imperial.byn"
NAMES = HERE.parents[2] / "library" / "astrobaryon_units_names.byn"


FITS_PREFIXES = "Y Z E P T G M k h da d c m u n p f a z y".split()
"""The prefixes of the FITS standard, which lacks those named in 2022."""


def named_units():
    """(name, unit) for every unit `astropy.units` names, in AstroPy's order."""
    for name, unit in vars(u).items():
        if name.startswith("_") or not isinstance(unit, UnitBase):
            continue
        if isinstance(unit, FunctionUnitBase):
            continue
        yield name, unit


NUMBER = "dimensionless_unscaled"
"""The name of AstroPy's plain-number unit, which the other dimensionless units are written by."""


def dimensionless(unit):
    """Whether `unit` decomposes to a number alone, as `percent` does."""
    return not unit.decompose().bases


def held(unit):
    """Whether Baryon's compile-time units can hold `unit`: an irreducible unit, a
    dimensionless one with a positive scale, or one whose decomposition has a scale other than
    zero and at least one irreducible unit. The magnitudes, `mag = -0.4 dex`, have a negative
    scale, which Baryon's units hold since card 179."""
    if isinstance(unit, IrreducibleUnit):
        return True
    if dimensionless(unit):
        return unit.decompose().scale > 0
    if isinstance(unit, CompositeUnit):
        return False
    decomposed = unit.decompose()
    return decomposed.scale != 0 and bool(decomposed.bases)


def expression(unit, base_names, prefix=""):
    """`unit`'s decomposition, as Baryon writes it: `0.001 * kg / s ** 2`. `prefix` goes
    before each irreducible unit's name, `u.` in a program that imports the module as `u`."""
    decomposed = unit.decompose()
    over = [] if decomposed.bases else [prefix + NUMBER]
    under = []
    for base, power in zip(decomposed.bases, decomposed.powers):
        name = prefix + base_names[base.to_string()]
        size = abs(power)
        written = name
        if size != 1:
            whole = float(size).is_integer()
            written = f"{name} ** {int(size) if whole else float(size)!r}"
        (over if power > 0 else under).append(written)
    return over, under, float(decomposed.scale)


def joined(over, under):
    """The unit expression with `over` multiplied and `under` divided."""
    text = " * ".join(over) if over else ""
    for part in under:
        text = f"{text} / {part}" if text else f"{part} ** -1"
    return text


def main():
    primary = {}
    order = []
    aliases = []
    left_out = []
    for name, unit in named_units():
        if not held(unit) or keyword.iskeyword(name):
            left_out.append(name)
        elif id(unit) in primary:
            aliases.append((name, primary[id(unit)][0]))
        else:
            primary[id(unit)] = (name, unit)
            order.append(id(unit))
    base_names = {}
    bases = []
    defined = []
    for key in order:
        name, unit = primary[key]
        if isinstance(unit, IrreducibleUnit):
            base_names[unit.to_string()] = name
            bases.append(f'{name}: Final = def_unit("{unit.to_string()}")')
    metre = base_names["m"]
    defined.append(f"{NUMBER}: Final = {metre} / {metre}")
    for key in order:
        name, unit = primary[key]
        if isinstance(unit, IrreducibleUnit) or name == NUMBER:
            continue
        over, under, scale = expression(unit, base_names)
        body = " * ".join([repr(scale)] + over)
        for part in under:
            body += f" / {part}"
        defined.append(f'{name}: Final = def_unit("{unit.to_string()}", {body})')
    alias_lines = [f"{alias}: Final = {target}" for alias, target in aliases]
    write_library(bases, defined, alias_lines, left_out)
    write_check(primary, order, aliases, base_names)
    write_names()
    write_imperial(base_names)


def logarithm_lines():
    """AstroPy's classes of logarithmic units, whose call `MagUnit(AB)` is `mag(AB)`, and the
    magnitudes it names with their reference, `ABmag: Final = mag(AB)`."""
    classes = [
        f"{name}: Final = {getattr(u, name)().function_unit}"
        for name in ("MagUnit", "DexUnit", "DecibelUnit", "LogUnit")
    ]
    return classes + [
        f"{name}: Final = {unit}"
        for name, unit in vars(u).items()
        if isinstance(unit, FunctionUnitBase)
    ]


def write_library(bases, defined, alias_lines, left_out):
    """Writes `astrobaryon.units.byn`."""
    shown = textwrap.fill(
        "Left out, since a compile-time unit cannot hold them yet: "
        + ", ".join(f"`{name}`" for name in left_out) + ".",
        width=96,
    )
    if not left_out:
        shown = (
            "The magnitudes, `mag = -0.4 dex` and its prefixed forms, are AstroPy's plain units\n"
            "(roadmap 4.2.3.2, card 179). Called with a unit, `mag(AB)`, they are counted from it\n"
            "(decision 0119), as `ABmag` and `STmag` at the end are."
        )
    header = f'''"""The `astrobaryon.units` module: AstroPy's units, with AstroPy's names
(roadmap 4.2.3.1).

`from astrobaryon import units as u` gives `u.km`, `u.Mpc`, `u.solMass`, `u.Jy` and every other
unit `astropy.units` names, for the compile-time quantities of decision 0078: `5.0 * u.km / u.s`
and `Quantity[u.Mpc]`. Each unit is defined by AstroPy's own decomposition into its irreducible
units, so a conversion's factor is AstroPy's, and each prints with AstroPy's name.

`q.to(u.Hz, equivalencies=u.spectral())` converts between units of different kinds through
AstroPy's equivalencies, which this module names too (record 0094).

GENERATED FILE: do not edit it by hand. `crates/driver/tests/fixtures/astrobaryon_units/record.py`
writes it from AstroPy {astropy.__version__}; change that script and run it again. The table is
one file, exempt from the 500-line rule (the chief designer, 2026-12-13): the language has no
`from m import *` to re-export a table split across files.

{shown}

AstroPy is copyright (c) 2011-2026, Astropy Developers, under the BSD 3-clause license; the full
notice is in `THIRD-PARTY-NOTICES.md`.
"""

# Whether quantities agree within a tolerance (roadmap 4.2.18.13).
from astrobaryon_units_close import allclose as allclose
from astrobaryon_units_close import isclose as isclose

# AstroPy's unit equivalencies (roadmap 4.2.3.4, record 0094), for
# `q.to(unit, equivalencies=u.spectral())`.
from astrobaryon_units_equivalencies import Equivalencies as Equivalencies
from astrobaryon_units_equivalencies import UnitConversionError as UnitConversionError
from astrobaryon_units_equivalency_kinds import dimensionless_angles as dimensionless_angles
from astrobaryon_units_equivalency_kinds import mass_energy as mass_energy
from astrobaryon_units_equivalency_kinds import parallax as parallax
from astrobaryon_units_equivalency_kinds import spectral as spectral
from astrobaryon_units_equivalency_kinds import temperature as temperature
from astrobaryon_units_equivalency_kinds import temperature_energy as temperature_energy
from astrobaryon_units_equivalency_names import brightness_temperature as brightness_temperature
from astrobaryon_units_equivalency_names import doppler_optical as doppler_optical
from astrobaryon_units_equivalency_names import doppler_radio as doppler_radio
from astrobaryon_units_equivalency_names import doppler_relativistic as doppler_relativistic
from astrobaryon_units_equivalency_names import spectral_density as spectral_density
from astrobaryon_units_equivalency_scales import beam_angular_area as beam_angular_area
from astrobaryon_units_equivalency_scales import doppler_redshift as doppler_redshift
from astrobaryon_units_equivalency_scales import logarithmic as logarithmic
from astrobaryon_units_equivalency_scales import magnetic_flux_field as magnetic_flux_field
from astrobaryon_units_equivalency_scales import molar_mass_amu as molar_mass_amu
from astrobaryon_units_equivalency_scales import pixel_scale as pixel_scale
from astrobaryon_units_equivalency_scales import plate_scale as plate_scale
from astrobaryon_units_equivalency_scales import (
    thermodynamic_temperature as thermodynamic_temperature,
)
from astrobaryon_units_equivalency_scales import zero_point_flux as zero_point_flux

# AstroPy's irreducible units: every other unit is a number times a product of their powers.
'''
    text = header + "\n".join(bases)
    text += "\n\n# Every other unit AstroPy defines, by its decomposition into the units above.\n"
    text += "\n".join(defined)
    text += "\n\n# AstroPy's other names for the units above.\n"
    text += "\n".join(alias_lines) + "\n"
    text += "\n# AstroPy's classes of logarithms, `MagUnit(AB)`, and its magnitudes with the flux they\n"
    text += "# are counted from (roadmap 4.2.3.5).\n"
    text += "\n".join(logarithm_lines()) + "\n"
    LIBRARY.write_text(text)


def write_check(primary, order, aliases, base_names):
    """Writes `table.byn` and `table.expected`: `1.5` of every unit by every name, and the
    same quantity in AstroPy's irreducible units."""
    lines = []
    expected = []
    names = [primary[key][0] for key in order] + [alias for alias, _ in aliases]
    for name in names:
        unit = getattr(u, name)
        if isinstance(unit, IrreducibleUnit):
            over, under = [f"u.{base_names[unit.to_string()]}"], []
        else:
            over, under, _ = expression(unit, base_names, "u.")
        target = joined(over, under)
        lines.append(f"    print(1.5 * u.{name}, (1.5 * u.{name}).to_value({target}))")
        quantity = 1.5 * unit
        decomposed = unit.decompose()
        irreducible = u.Unit(decomposed / decomposed.scale)
        expected.append(f"{quantity} {float(quantity.to_value(irreducible))}")
    lines.append("    pairs()")
    pair_lines, pair_expected = pairs(primary, order)
    expected.extend(pair_expected)
    program = '''"""Every unit of `astrobaryon.units` against AstroPy (roadmap 4.2.3.1): `1.5` of
the unit, as printed, and the same quantity in AstroPy's irreducible units. Written by
`record.py`; what AstroPy prints is in `table.expected`.
"""

from astrobaryon import units as u


def main():
'''
    pair_program = '\n\ndef pairs():\n    """Conversions between two units of one kind."""\n'
    pair_program += "\n".join(pair_lines) + "\n"
    (HERE / "table.byn").write_text(program + "\n".join(lines) + "\n" + pair_program)
    (HERE / "table.expected").write_text("\n".join(expected) + "\n")


def write_imperial(base_names):
    """Writes `astrobaryon.units.imperial.byn` from `astropy.units.imperial`, each unit by its
    decomposition as `write_library` writes one, and `imperial.byn` with `imperial.expected`, which
    check it as `write_check` checks the main table."""
    names = [(name, unit) for name, unit in vars(imperial).items() if isinstance(unit, UnitBase)]
    primary = {}
    defined = []
    aliases = []
    lines = []
    expected = []
    used = set()
    for name, unit in names:
        if id(unit) in primary:
            aliases.append(f"{name}: Final = {primary[id(unit)]}")
        elif isinstance(unit, IrreducibleUnit):
            primary[id(unit)] = name
            defined.append(f'{name}: Final = def_unit("{unit.to_string()}")')
        else:
            primary[id(unit)] = name
            over, under, scale = expression(unit, base_names)
            used.update(base_names[base.to_string()] for base in unit.decompose().bases)
            body = " * ".join([repr(scale)] + over) + "".join(f" / {part}" for part in under)
            defined.append(f'{name}: Final = def_unit("{unit.to_string()}", {body})')
        if isinstance(unit, IrreducibleUnit):
            target = f"u.imperial.{primary[id(unit)]}"
        else:
            target = joined(*expression(unit, base_names, "u.")[:2])
        shown = f"1.5 * u.imperial.{name}"
        lines.append(f"    print({shown}, ({shown}).to_value({target}))")
        decomposed = unit.decompose()
        irreducible = u.Unit(decomposed / decomposed.scale)
        expected.append(f"{1.5 * unit} {float((1.5 * unit).to_value(irreducible))}")
    imports = "\n".join(f"from astrobaryon.units import {name} as {name}" for name in sorted(used))
    IMPERIAL.write_text(f'''"""The `astrobaryon.units.imperial` module: AstroPy's imperial and US customary units, with
AstroPy's names (roadmap 3.35.3).

`from astrobaryon.units import imperial` gives `imperial.mile`, `imperial.lb`, `imperial.gallon` and
the others, and `u.imperial.mile` names one through `from astrobaryon import units as u`. AstroPy
keeps them out of `astropy.units` too, since names such as `st` and `cup` are easily mistaken.

GENERATED FILE: do not edit it by hand. `crates/driver/tests/fixtures/astrobaryon_units/record.py`
writes it from AstroPy {astropy.__version__}; change that script and run it again.

AstroPy is copyright (c) 2011-2026, Astropy Developers, under the BSD 3-clause license; the full
notice is in `THIRD-PARTY-NOTICES.md`.
"""

{imports}

# Every unit, by its decomposition into AstroPy's irreducible units.
''' + "\n".join(defined) + "\n\n# AstroPy's other names for the units above.\n" + "\n".join(aliases) + "\n")
    (HERE / "imperial.byn").write_text('''"""Every unit of `astrobaryon.units.imperial` against AstroPy (roadmap 3.35.3): `1.5` of the unit,
as printed, and the same quantity in AstroPy's irreducible units. Written by `record.py`; what
AstroPy prints is in `imperial.expected`.
"""

from astrobaryon import units as u


def main():
''' + "\n".join(lines) + "\n")
    (HERE / "imperial.expected").write_text("\n".join(expected) + "\n")


def wrapped(entries):
    """`entries`, each starting `| `, joined into lines of at most 97 characters that each end
    with `|`."""
    lines = []
    line = ""
    for entry in entries:
        if line and len(line) + len(entry) + 1 > 96:
            lines.append(line + "|")
            line = ""
        line += entry
    lines.append(line + "|")
    return "\n".join(lines)


def sizes():
    """The entries of `unit_sizes` and of `unit_prefixes`: what each unit of the registry is in
    AstroPy's irreducible units, and what each prefix multiplies by. A prefixed unit is left to
    the reader, who tries one letter as its prefix and then two; one that way gives another
    size, or none, has an entry of its own."""
    prefixes = {}
    for symbols, _, factor in si_prefixes + binary_prefixes:
        for symbol in symbols:
            prefixes[symbol] = float(factor)
    units = {unit.to_string(): unit for unit in u.get_current_unit_registry().registry.values()}
    entries = {}
    for name, unit in sorted(units.items()):
        whole = unit.decompose()
        powers = " ".join(
            f"{base.name} {Fraction(power)}" for base, power in zip(whole.bases, whole.powers)
        )
        entries[name] = (whole.scale, powers)
    kept = {name for name, unit in units.items() if not isinstance(unit, PrefixUnit)}
    for name in sorted(set(units) - kept):
        read = None
        for length in (1, 2):
            if read is None and name[:length] in prefixes and name[length:] in kept:
                scale, powers = entries[name[length:]]
                read = (prefixes[name[:length]] * scale, powers)
        if read != entries[name]:
            entries[name] = (entries[name][0], entries[name][1] + "!")
    written = []
    for name in sorted(units):
        scale, powers = entries[name]
        if name in kept or powers.endswith("!"):
            written.append(f"| {name} {scale!r} {powers.rstrip('!')}".rstrip())
    return wrapped(written), wrapped(f"| {name} {prefixes[name]!r}" for name in prefixes)


def fits_units():
    """The entries of `unit_fits_names` and of `unit_fits_sizes`: how a FITS file writes each unit it
    has, and what each other unit is in those. A prefixed unit is left to the reader, who takes a
    unit marked `+` with one of FITS's prefixes as a unit FITS has, and any other prefix as its
    number; a unit whose name does not say it that way has an entry of its own."""
    known = FITS._units
    units = {unit.to_string(): unit for unit in u.get_current_unit_registry().registry.values()}
    whole = {name for name, unit in units.items() if not isinstance(unit, PrefixUnit)}
    values = {
        symbol: float(factor)
        for symbols, _, factor in si_prefixes + binary_prefixes
        for symbol in symbols
    }
    names, prefixed, others = {}, set(), {}

    def in_fits(unit):
        made = FITS._decompose_to_known_units(unit)
        return made.scale, [(b.to_string(), Fraction(q)) for b, q in zip(made.bases, made.powers)]

    for name in whole:
        written = units[name]._get_format_name("fits")
        if written in known:
            names[name] = written
            if "k" + written in known:
                prefixed.add(name)
            continue
        try:
            others[name] = in_fits(units[name])
        except ValueError:
            continue  # FITS cannot write it at all, as `electron`
    for name in sorted(set(units) - whole):
        splits = [
            (name[:length], name[length:])
            for length in (1, 2)
            if name[:length] in values and name[length:] in whole
        ]
        held = any(base in prefixed and prefix in FITS_PREFIXES for prefix, base in splits)
        written = units[name]._get_format_name("fits")
        assert held == (written in known) and (written == name or not held), name
        if held:
            continue
        try:
            scale, parts = in_fits(units[name])
        except ValueError:
            assert all(base not in names and base not in others for _, base in splits), name
            continue
        for prefix, base in splits:
            if base in names or base in others:
                size, expected = others.get(base, (1.0, [(base, Fraction(1))]))
                assert abs(values[prefix] * size / scale - 1) < 1e-14 and parts == expected, name
                break
        else:
            others[name] = (scale, parts)
    marked = (f"| {name} {names[name]}{' +' * (name in prefixed)}" for name in sorted(names))
    sized = (
        f"| {name} {scale!r} " + " ".join(f"{base} {power}" for base, power in parts)
        for name, (scale, parts) in sorted(others.items())
    )
    return wrapped(marked), wrapped(entry.rstrip() for entry in sized)


def write_names():
    """Writes `astrobaryon_units_names.byn`: every name AstroPy's unit registry reads in a
    unit's text, after the name AstroPy writes the unit by, for reading units held as text
    (roadmap 4.2.15.1, card 204)."""
    groups = {}
    for unit in u.get_current_unit_registry().registry.values():
        groups[unit.to_string()] = unit.names  # in AstroPy's order, for `find_equivalent_units`
    table = wrapped(
        "| " + " ".join([written] + [name for name in groups[written] if name != written])
        for written in sorted(groups)
    )
    decomposed, prefixes = sizes()
    fits_names, fits_sizes = fits_units()
    text = f'''"""AstroPy's unit names for units held as text (roadmap 4.2.15.1, card 204).

`astrobaryon_units_text.byn` reads a unit's text, such as `erg/s/cm2` or a FITS file's `BUNIT`,
with this table; a program cannot import this file.

GENERATED FILE: do not edit it by hand. `crates/driver/tests/fixtures/astrobaryon_units/record.py`
writes it from AstroPy {astropy.__version__}'s unit registry; change that script and run it again.

AstroPy is copyright (c) 2011-2026, Astropy Developers, under the BSD 3-clause license; the full
notice is in `THIRD-PARTY-NOTICES.md`.
"""


def unit_names() -> str:
    """Every name AstroPy reads in a unit's text, in groups: `| erg` and then each other name of
    the same unit, the group's first name being the one AstroPy writes it by, as `| ct count`.
    Each name has a space before it and a space or `|` after it, so a name is found by looking
    for it between those, and the name it is written by is the first of its group. One group
    is never split across lines, and each line starts and ends with `|`."""
    return """
{table}
"""


def unit_sizes() -> str:
    """What each unit is in AstroPy's irreducible units, as `unit.decompose()` gives it: the name
    AstroPy writes it by, its number, then each irreducible unit and its power, `| N 1.0 kg 1 m 1
    s -2`. A prefixed unit, such as `kN`, is there only when it is not what the prefix, one
    letter if that fits and else two, gives from `unit_prefixes`."""
    return """
{decomposed}
"""


def unit_prefixes() -> str:
    """Each prefix of a unit's name and what it multiplies by, `| k 1000.0`."""
    return """
{prefixes}
"""


def unit_fits_names() -> str:
    """The units that a FITS file has, by the name AstroPy writes them by, then the name FITS does,
    `| ct count`, and `+` for one that FITS takes with a prefix (roadmap 4.2.6.7)."""
    return """
{fits_names}
"""


def unit_fits_sizes() -> str:
    """What each unit that a FITS file does not have is in those it has: a number, then each unit
    and its power, `| bar 100000.0 Pa 1`. A unit in neither table, as `electron`, FITS cannot
    write; a prefixed unit is what its prefix and the unit without it give."""
    return """
{fits_sizes}
"""
'''
    NAMES.write_text(text)


def pairs(primary, order, count=1000):
    """Lines that convert `1.5` of a random unit to another of its kind, `count` of them from a
    fixed seed, and what AstroPy prints for each."""
    draw = random.Random(4231)
    kinds = {}
    for key in order:
        name, unit = primary[key]
        decomposed = unit.decompose()
        kind = tuple(zip([b.to_string() for b in decomposed.bases], decomposed.powers))
        kinds.setdefault(kind, []).append(name)
    shared = [names for names in kinds.values() if len(names) > 1]
    lines = []
    expected = []
    for _ in range(count):
        names = draw.choice(shared)
        first, second = draw.sample(names, 2)
        value = draw.choice([1.5, 0.1, 3.0e7, 2.5e-9, 42.0])
        lines.append(f"    print(({value!r} * u.{first}).to_value(u.{second}))")
        expected.append(repr(float((value * getattr(u, first)).to_value(getattr(u, second)))))
    return lines, expected


main()
