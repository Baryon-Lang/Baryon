"""Writes the physical-type table `crates/driver/library/astrobaryon_units_physical.byn` and the
check program `equivalencies.byn` from AstroPy 8.0.3 (roadmap 4.2.3.4).

Run from this folder with AstroPy 8.0.3 installed: `python3 record.py`. The inputs come from a
fixed seed, so both files come out the same each time.
"""

import warnings
from fractions import Fraction
from pathlib import Path

import numpy as np
import astropy
import astropy.units as u
from astropy.units import physical

warnings.simplefilter("ignore")
HERE = Path(__file__).resolve().parent
LIBRARY = HERE.parents[2] / "library"


def power(p):
    """A power as the library writes it: a whole number, or a fraction such as `1/2`."""
    p = Fraction(p).limit_denominator(1000)
    return str(p.numerator) if p.denominator == 1 else f"{p.numerator}/{p.denominator}"


def irreducible(unit):
    """A unit's scale in AstroPy's irreducible units and those units as the library writes
    them."""
    d = unit.decompose()
    parts = sorted((b.to_string(), p) for b, p in zip(d.bases, d.powers))
    return float(d.scale), " ".join(f"{n}:{power(p)}" for n, p in parts)


def number(x):
    """`x` as Baryon source text, with NaN and the infinities as `math`'s `nan` and `inf`."""
    x = float(x)
    if np.isnan(x):
        return "nan"
    if np.isinf(x):
        return "inf" if x > 0 else "-inf"
    return repr(x)


def write_physical():
    """The table of AstroPy's physical types by irreducible units."""
    rows = []
    for key, kind in physical._physical_unit_mapping.items():
        units = " ".join(f"{n}:{power(p)}" for n, p in sorted(key))
        rows.append((units, str(kind)))
    lines = [
        '"""AstroPy\'s physical types by irreducible units, for the messages of unit '
        + "equivalencies",
        "(roadmap 4.2.3.4): `physical_type(\"m:1\")` is `\"length\"`, as AstroPy's",
        "`unit.physical_type` names it.",
        "",
        "GENERATED FILE: do not edit it by hand. "
        + "`crates/driver/tests/fixtures/astrobaryon_equivalencies/`",
        f"`record.py` writes it from AstroPy {astropy.__version__}; change that script and run "
        + "it again.",
        "",
        "The compiler reads this file for `<std>/astrobaryon.units.byn`; a program cannot "
        + "import it.",
        "",
        "AstroPy is copyright (c) 2011-2026, Astropy Developers, under the BSD 3-clause "
        + "license; the full",
        "notice is in `THIRD-PARTY-NOTICES.md`.",
        '"""',
        "",
        "",
        "def _types() -> tuple[list[str], list[str]]:",
        '    """Each irreducible-unit text AstroPy names, and its name, in AstroPy\'s order."""',
        "    units: list[str] = []",
        "    names: list[str] = []",
    ]
    for units, kind in rows:
        lines.append(f'    units.append("{units}")')
        lines.append(f'    names.append("{kind}")')
    lines += [
        "    return (units, names)",
        "",
        "",
        "def _in_kelvin(units: str) -> str:",
        '    """`units` with `deg_C` as `K`, in the table\'s order: AstroPy names a unit\'s type '
        + "with",
        "    its degrees Celsius read as kelvins, `deg_C` a temperature and `J / deg_C` a heat",
        '    capacity. A unit that holds kelvins too has the two powers added."""',
        '    if units.find("deg_C:") < 0:',
        "        return units.copy()",
        "    words: list[str] = []",
        '    kelvin = ""',
        '    celsius = ""',
        '    for word in units.split(" "):',
        '        if word.startswith("deg_C:"):',
        "            celsius = word[6:]",
        '        elif word.startswith("K:"):',
        "            kelvin = word[2:]",
        "        else:",
        "            words.append(word.copy())",
        "    power = celsius.copy()",
        '    if kelvin != "":',
        "        try:",
        '            power = f"{int(kelvin) + int(celsius)}"',
        "        except ValueError:",
        "            return units.copy()",
        '    if power == "0":',
        '        return " ".join(words)',
        "    ordered: list[str] = []",
        "    placed = False",
        "    for word in words:",
        '        if not placed and word > "K":',
        '            ordered.append("K:" + power)',
        "            placed = True",
        "        ordered.append(word.copy())",
        "    if not placed:",
        '        ordered.append("K:" + power)',
        '    return " ".join(ordered)',
        "",
        "",
        "def physical_type(units: str) -> str:",
        '    """AstroPy\'s physical type of a unit whose irreducible units are `units`, or `""`',
        '    where AstroPy has none and calls it `"unknown"`."""',
        "    known, names = _types()",
        "    wanted = _in_kelvin(units)",
        "    for i in range(len(known)):",
        "        if known[i] == wanted:",
        "            return names[i].copy()",
        '    return ""',
        "",
    ]
    for line in lines:
        assert len(line) <= 100, line
    (LIBRARY / "astrobaryon_units_physical.byn").write_text("\n".join(lines))


REST_HZ = 1.420405751768e9
REST_AA = 6562.8
REST_EV = 13.6
WAV_AA = 5500.0
WAV_HZ = 1.4e9
NU_GHZ = 1.4
BEAM_SR = 2.5e-8

# Each equivalency the program builds, as AstroPy's call and the program's, in the program's
# order.
EQUIVALENCIES = [
    (u.spectral(), "spectral()"),
    (u.parallax(), "parallax()"),
    (u.temperature(), "temperature()"),
    (u.temperature_energy(), "temperature_energy()"),
    (u.mass_energy(), "mass_energy()"),
    (u.dimensionless_angles(), "dimensionless_angles()"),
    (u.doppler_radio(REST_HZ * u.Hz), f"doppler_radio_hz({REST_HZ} * u.Hz)"),
    (u.doppler_radio(REST_AA * u.AA), f"doppler_radio_aa({REST_AA} * u.AA)"),
    (u.doppler_radio(REST_EV * u.eV), f"doppler_radio_ev({REST_EV} * u.eV)"),
    (u.doppler_optical(REST_HZ * u.Hz), f"doppler_optical_hz({REST_HZ} * u.Hz)"),
    (u.doppler_optical(REST_AA * u.AA), f"doppler_optical_aa({REST_AA} * u.AA)"),
    (u.doppler_optical(REST_EV * u.eV), f"doppler_optical_ev({REST_EV} * u.eV)"),
    (u.doppler_relativistic(REST_HZ * u.Hz), f"doppler_relativistic_hz({REST_HZ} * u.Hz)"),
    (u.doppler_relativistic(REST_AA * u.AA), f"doppler_relativistic_aa({REST_AA} * u.AA)"),
    (u.doppler_relativistic(REST_EV * u.eV), f"doppler_relativistic_ev({REST_EV} * u.eV)"),
    (u.spectral_density(WAV_AA * u.AA), f"spectral_density_aa({WAV_AA} * u.AA)"),
    (u.spectral_density(WAV_HZ * u.Hz), f"spectral_density_hz({WAV_HZ} * u.Hz)"),
    (u.brightness_temperature(NU_GHZ * u.GHz), f"brightness_temperature_one({NU_GHZ} * u.GHz)"),
    (
        u.brightness_temperature(NU_GHZ * u.GHz, BEAM_SR * u.sr),
        f"brightness_temperature_beam({NU_GHZ} * u.GHz, {BEAM_SR} * u.sr)",
    ),
    (u.spectral() + u.parallax(), "spectral() + parallax()"),
]

LENGTHS = [u.m, u.nm, u.um, u.AA, u.cm, u.km]
FREQUENCIES = [u.Hz, u.kHz, u.MHz, u.GHz, u.THz]
ENERGIES = [u.J, u.erg, u.eV, u.keV, u.MeV]
WAVE_NUMBERS = [u.m**-1, u.cm**-1, u.rad / u.m, u.rad / u.cm]
SPEEDS = [u.km / u.s, u.m / u.s]
FLUX_LA = [u.erg / u.s / u.cm**2 / u.AA, u.W / u.m**2 / u.um]
FLUX_NU = [u.Jy, u.mJy, u.W / u.m**2 / u.Hz]
NU_FLUX = [u.erg / u.s / u.cm**2, u.W / u.m**2]
PHOT_LA = [u.ph / u.s / u.cm**2 / u.AA]
PHOT_NU = [u.ph / u.s / u.cm**2 / u.Hz]
LUM = [u.erg / u.s / u.AA, u.W / u.Hz, u.erg / u.s, u.ph / u.s / u.AA, u.ph / u.s / u.Hz]
SURFACE = [u.erg / u.s / u.cm**2 / u.AA / u.sr, u.MJy / u.sr, u.erg / u.s / u.cm**2 / u.sr]
SPECTRAL = LENGTHS + FREQUENCIES + ENERGIES + WAVE_NUMBERS


def groups():
    """Each equivalency's index with the units it is tried between."""
    yield 0, SPECTRAL, SPECTRAL
    yield 1, [u.arcsec, u.mas, u.deg, u.rad], [u.pc, u.kpc, u.lyr, u.m]
    yield 2, [u.K, u.deg_C], [u.K, u.deg_C]
    yield 3, [u.K], [u.eV, u.keV, u.J, u.K]
    yield 4, [u.kg, u.g, u.solMass, u.kg / u.m**2, u.kg / u.m**3, u.g / u.s], [
        u.J, u.erg, u.eV, u.J / u.m**2, u.J / u.m**3, u.erg / u.s,
    ]
    yield 5, [u.rad, u.deg, u.arcsec, u.rad / u.s, u.deg / u.s, u.sr], [
        u.dimensionless_unscaled, u.one / u.s, u.Hz, u.rad,
    ]
    for index in range(6, 15):
        yield index, LENGTHS + FREQUENCIES + ENERGIES, SPEEDS
        yield index, SPEEDS, LENGTHS + FREQUENCIES + ENERGIES
    for index in (15, 16):
        every = FLUX_LA + FLUX_NU + NU_FLUX + PHOT_LA + PHOT_NU + LUM + SURFACE
        yield index, every, every
    yield 17, [u.Jy / u.sr, u.MJy / u.sr], [u.K, u.mK]
    yield 17, [u.K, u.mK], [u.Jy / u.sr, u.MJy / u.sr]
    yield 18, [u.Jy, u.mJy, u.Jy / u.beam], [u.K, u.mK]
    yield 18, [u.K], [u.Jy, u.mJy, u.Jy / u.beam]
    yield 19, [u.nm, u.GHz, u.mas], [u.eV, u.pc, u.um]


def write_program():
    """The check program: every case's call and AstroPy's answer."""
    rng = np.random.default_rng(20261220)
    units = []
    cases = []
    messages = []

    def unit_index(unit):
        for i, known in enumerate(units):
            if known == unit and known.to_string() == unit.to_string():
                return i
        units.append(unit)
        return len(units) - 1

    for index, sources, targets in groups():
        equivalency = EQUIVALENCIES[index][0]
        for source in sources:
            for target in targets:
                for _ in range(2):
                    value = float(10.0 ** rng.uniform(-3.0, 3.0))
                    if index == 1 and rng.uniform() < 0.25:
                        value = -value
                    if index in range(6, 15) and target in SPEEDS:
                        value = 1.0 / value if source in LENGTHS else value
                    try:
                        answer = (value * source).to_value(target, equivalencies=equivalency)
                    except u.UnitConversionError as error:
                        messages.append((index, unit_index(source), unit_index(target), value,
                                         str(error)))
                        break
                    cases.append((index, unit_index(source), unit_index(target), value, answer))
    return units, cases, messages


HEADER = '''"""Checks the unit equivalencies of roadmap 4.2.3.4 against AstroPy {version}: {cases}
conversions through every equivalency between units of every kind it joins, each to the
bit, and AstroPy's message for {messages} pairs of units no pair joins. Written by `record.py`;
do not edit it by hand. Prints `done`, or each conversion that differs and how many."""

from astrobaryon import units as u
from astrobaryon_units_equivalencies import Equivalencies, UnitConversionError, converted
from astrobaryon_units_equivalency_kinds import (
    brightness_temperature_beam, brightness_temperature_one, dimensionless_angles,
    doppler_optical_aa, doppler_optical_ev, doppler_optical_hz, doppler_radio_aa,
    doppler_radio_ev, doppler_radio_hz, doppler_relativistic_aa, doppler_relativistic_ev,
    doppler_relativistic_hz, mass_energy, parallax, spectral, spectral_density_aa,
    spectral_density_hz, temperature, temperature_energy,
)
from math import fabs, inf, isnan, nan

SAME_LIBM: Final = 1
"""1 where the system's maths library is glibc's, as where the values were recorded; the test
sets it to 0 on other systems."""

SLACK: Final = 1e-14
"""How far a value may sit from AstroPy's under another maths library: this share of its size,
the bound the chief designer approved for the platform's last-bit differences (2026-12-13)."""


class Units(Struct):
    """The units the conversions use, by number: each one's scale in irreducible units, those
    units and its name."""

    scales: list[f64]
    irreducible: list[str]
    names: list[str]


def units() -> Units:
    """Every unit of the conversions, in the numbering they use."""
    table = Units([], [], [])
'''


def emit(units, cases, messages):
    """The program's text."""
    out = [HEADER.format(version=astropy.__version__, cases=f"{len(cases):,}",
                         messages=len(messages))]
    for unit in units:
        scale, text = irreducible(unit)
        out.append(f"    table.scales.append({number(scale)})")
        out.append(f'    table.irreducible.append("{text}")')
        out.append(f'    table.names.append("{unit.to_string()}")')
    out.append("    return table")
    out.append("")
    out.append("")
    out.append("def equivalencies() -> list[Equivalencies]:")
    out.append('    """Each equivalency the conversions use, by number."""')
    out.append("    made: list[Equivalencies] = []")
    for _, call in EQUIVALENCIES:
        out.append(f"    made.append({call})")
    out.append("    return made")
    out.append('''

def check(
    made: list[Equivalencies], table: Units, e: int, i: int, j: int, value: f64, answer: f64,
) -> int:
    """1 if `value` in unit `i` converts to unit `j` through equivalency `e` to other than
    `answer`, or raises, else 0. Under another maths library, within `SLACK` of `answer`
    counts as `answer`."""
    got = 0.0
    try:
        got = converted(
            value, table.scales[i], table.irreducible[i], table.names[i], table.scales[j],
            table.irreducible[j], table.names[j], made[e],
        )
    except UnitConversionError as error:
        print(e, i, j, error.message)
        return 1
    if got == answer or (isnan(got) and isnan(answer)):
        return 0
    if SAME_LIBM == 0 and fabs(got - answer) <= SLACK * fabs(answer):
        return 0
    print(e, i, j, value, got, answer)
    return 1


def refused(
    made: list[Equivalencies], table: Units, e: int, i: int, j: int, value: f64, message: str,
) -> int:
    """1 if `value` in unit `i` converts to unit `j` through equivalency `e`, or raises another
    message than `message`, else 0."""
    try:
        got = converted(
            value, table.scales[i], table.irreducible[i], table.names[i], table.scales[j],
            table.irreducible[j], table.names[j], made[e],
        )
        print(e, i, j, got)
        return 1
    except UnitConversionError as error:
        if error.message == message:
            return 0
        print(error.message)
        return 1
''')
    chunk = 400
    for start in range(0, len(cases), chunk):
        part = start // chunk
        out.append("")
        out.append(f"def cases_{part}(made: list[Equivalencies], table: Units) -> int:")
        out.append(f'    """Conversions {start + 1} to {min(start + chunk, len(cases))}."""')
        out.append("    wrong = 0")
        for e, i, j, value, answer in cases[start:start + chunk]:
            line = f"    wrong += check(made, table, {e}, {i}, {j}, {number(value)}, {number(answer)})"
            if len(line) > 100:
                out.append(f"    wrong += check(")
                out.append(f"        made, table, {e}, {i}, {j}, {number(value)}, {number(answer)},")
                out.append("    )")
            else:
                out.append(line)
        out.append("    return wrong")
        out.append("")
    out.append("")
    out.append("def messages(made: list[Equivalencies], table: Units) -> int:")
    out.append('    """The pairs of units no pair joins."""')
    out.append("    wrong = 0")
    for e, i, j, value, message in messages:
        out.append(f"    wrong += refused(")
        out.append(f"        made, table, {e}, {i}, {j}, {number(value)},")
        text = message.replace('"', '\\"')
        pieces = []
        while len(text) > 84:
            cut = text.rfind(" ", 0, 84)
            pieces.append(text[:cut])
            text = text[cut:]
        pieces.append(text)
        out.append(f'        "{pieces[0]}"')
        for piece in pieces[1:]:
            out.append(f'        + "{piece}"')
        out[-1] += ","
        out.append("    )")
    out.append("    return wrong")
    out.append("")
    out.append("")
    out.append("def main():")
    out.append('    """Runs every check and prints `done` or how many differ."""')
    out.append("    made = equivalencies()")
    out.append("    table = units()")
    out.append("    wrong = messages(made, table)")
    for part in range((len(cases) + chunk - 1) // chunk):
        out.append(f"    wrong += cases_{part}(made, table)")
    out.append("    if wrong > 0:")
    out.append("        print(wrong)")
    out.append("    else:")
    out.append('        print("done")')
    out.append("")
    text = "\n".join(out)
    for line in text.splitlines():
        assert len(line) <= 100, line
    return text


if __name__ == "__main__":
    write_physical()
    found_units, found_cases, found_messages = write_program()
    # One message per pair of irreducible units is enough to check the text.
    seen = set()
    kept = []
    for entry in found_messages:
        key = (irreducible(found_units[entry[1]])[1], irreducible(found_units[entry[2]])[1])
        if key not in seen:
            seen.add(key)
            kept.append(entry)
    (HERE / "equivalencies.byn").write_text(emit(found_units, found_cases, kept))
